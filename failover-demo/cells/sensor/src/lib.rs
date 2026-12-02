#![no_std]
mod protocol;

use core::time::Duration;
use myrmic_sdk::ble::{self, DiscoveredDevice, ScanHandle};
use myrmic_sdk::{Callback, DiscoveryFilter, InMemory, Metadata, Outlet, ScanMode, String, Tap};
use protocol::Measurement;
use rustlab_messages::{Heartbeat, Reading};

const RUUVI_ADDRESS: &str = "D2:75:5C:CC:A9:3B";

struct State {
    led: Option<Outlet>,
    scan: Option<ScanHandle>,
    led_until: Option<Duration>,
    counter: u32,
    node: Option<String>,
    board_number: Option<u8>,
    incarnation: u64,
    latest: Option<(Measurement, Duration)>,
}

static STATE: InMemory<State> = InMemory::new(State {
    led: None,
    scan: None,
    led_until: None,
    counter: 0,
    node: None,
    board_number: None,
    incarnation: 0,
    latest: None,
});

#[myrmic_sdk::init]
fn init(_md: Metadata) -> myrmic_sdk::Result {
    let led = Outlet::resolve("led")?.ok_or("this Node needs the demo led outlet")?;
    led.write_typed(&false)?;

    let node = myrmic_sdk::runtime_id()?;
    let board_number = match Tap::resolve("board_number")? {
        Some(tap) => tap
            .read_typed::<u8>()?
            .map(|(_, n)| n)
            .filter(|n| matches!(n, 1 | 2)),
        None => None, // The original C5 firmware does not need this tap.
    };
    let incarnation = myrmic_sdk::now()?.as_micros() as u64;

    STATE.with(|s| {
        s.led = Some(led);
        s.node = Some(node);
        s.board_number = board_number;
        s.incarnation = incarnation;
        s.led_until = None;
        s.counter = 0;
        s.latest = None;
    })?;

    let scan = ble::scan(
        Callback::of::<discovered>(),
        Some(DiscoveryFilter {
            company_id: Some(0x0499),
            service_uuid: None,
            local_name: None,
        }),
        ScanMode::Passive,
    )?;

    STATE.with(|s| s.scan = Some(scan))?;

    let _ = myrmic_sdk::interval(Callback::of::<heartbeat>(), Duration::from_secs(2)).build()?;
    let _ =
        myrmic_sdk::interval(Callback::of::<publish_reading>(), Duration::from_secs(1)).build()?;

    myrmic_sdk::info!("Sensor Cell started: scanning for RuuviTag")?;

    Ok(())
}

/// Flash after a heartbeat, without keeping the current handler waiting.
fn flash_led() -> myrmic_sdk::Result {
    let until = myrmic_sdk::uptime()? + Duration::from_millis(200);

    STATE.with(|s| {
        s.led.as_ref().ok_or("no LED")?.write_typed(&true)?;
        s.led_until = Some(until);
        myrmic_sdk::Result::Ok(())
    })??;

    let _ = myrmic_sdk::delay(Callback::of::<led_off>(), Duration::from_millis(200)).build()?;

    Ok(())
}

#[myrmic_sdk::cmd]
fn led_off(_md: Metadata) -> myrmic_sdk::Result {
    let now = myrmic_sdk::uptime()?;

    STATE.with(|s| {
        // An older timer must not cut short a flash from a newer publication.
        if s.led_until.is_some_and(|until| now < until) {
            return Ok(());
        }

        s.led.as_ref().ok_or("no LED")?.write_typed(&false)?;
        s.led_until = None;

        myrmic_sdk::Result::Ok(())
    })?
}

#[myrmic_sdk::cmd]
fn heartbeat(_md: Metadata) -> myrmic_sdk::Result {
    let event = STATE.with(|s| {
        s.counter += 1;
        Heartbeat {
            node: s.node.clone().unwrap_or_default(),
            incarnation: s.incarnation,
            counter: s.counter,
            board_number: s.board_number,
        }
    })?;

    myrmic_sdk::publish("sensor_heartbeat", &event)?;

    flash_led()
}

fn matches_address(address: ble::Address, expected: &str) -> bool {
    // Address::Display includes the address type; compare only the MAC.
    let [a, b, c, d, e, f] = address.octets();
    let mac = myrmic_sdk::format!("{a:02X}:{b:02X}:{c:02X}:{d:02X}:{e:02X}:{f:02X}");
    mac.eq_ignore_ascii_case(expected)
}

#[myrmic_sdk::cmd]
fn discovered(_md: Metadata, device: DiscoveredDevice) -> myrmic_sdk::Result {
    let Some(data) = device.advertisement.manufacturer_data else {
        return Ok(());
    };

    let Ok(measurement) = protocol::parse_measurement(&data.payload) else {
        return Ok(());
    };

    if !matches_address(device.address, RUUVI_ADDRESS) {
        return Ok(());
    }

    let now = myrmic_sdk::uptime()?;
    STATE.with(|s| s.latest = Some((measurement, now)))?;

    Ok(())
}

#[myrmic_sdk::cmd]
fn publish_reading(_md: Metadata) -> myrmic_sdk::Result {
    let now = myrmic_sdk::uptime()?;
    let event = STATE.with(|s| {
        let (m, seen) = s.latest?;
        // Do not keep publishing cached readings after the sensor goes quiet.
        if now.saturating_sub(seen) > Duration::from_secs(10) {
            return None;
        }

        Some(Reading {
            node: s.node.clone().unwrap_or_default(),
            incarnation: s.incarnation,
            counter: s.counter,
            sensor: String::from(RUUVI_ADDRESS),
            temperature_c: m.temperature_c,
            humidity_percent: m.humidity_percent,
            voltage_v: m.voltage_v,
        })
    })?;

    if let Some(event) = event {
        myrmic_sdk::publish("sensor_reading", &event)?;
    }

    Ok(())
}
