//! M5Stack NanoC6: RGB LED data GPIO20, power enable GPIO19 (high).
//! https://docs.m5stack.com/en/arduino/m5nanoc6/program
#![no_std]
#![no_main]

mod wifi;

use embassy_futures::select::{Either, select};
use esp_firmware::embassy_executor::Spawner;
use esp_firmware::embassy_time::{Duration, Timer};
use esp_firmware::esp_hal::Blocking;
use esp_firmware::esp_hal::gpio::{Flex, Level, OutputConfig};
use esp_firmware::esp_hal::peripherals::Peripherals;
use esp_firmware::esp_hal::rmt::{Channel, PulseCode, Rmt, Tx, TxChannelConfig, TxChannelCreator};
use esp_firmware::esp_hal::time::Rate;
use esp_firmware::{Board, Outlet, WifiCredentials, embassy_executor};

// WS2812B timings in 12.5 ns ticks at 80 MHz. A 300 us low interval latches
// the complete pixel. RMT handles timing independently of CPU scheduling.
const ZERO: PulseCode = PulseCode::new(Level::High, 32, Level::Low, 68);
const ONE: PulseCode = PulseCode::new(Level::High, 64, Level::Low, 36);
const RESET: PulseCode = PulseCode::new(Level::Low, 12_000, Level::Low, 12_000);

struct Led {
    channel: Option<Channel<'static, Blocking, Tx>>,
}

impl Led {
    fn show(&mut self, on: bool) {
        // WS2812B uses GRB order: fixed green when on, black when off.
        let bytes = [if on { 255u8 } else { 0 }, 0, 0];
        let mut frame = [PulseCode::end_marker(); 26];

        for (byte, codes) in bytes.into_iter().zip(frame.chunks_exact_mut(8)) {
            for (bit, code) in codes.iter_mut().enumerate() {
                *code = if byte & (0x80 >> bit) == 0 { ZERO } else { ONE };
            }
        }
        
        frame[24] = RESET;
        let channel = self.channel.take().unwrap();
        self.channel = Some(channel.transmit(&frame).unwrap().wait().unwrap());
    }
}

#[esp_firmware::main]
async fn setup(board: &mut Board, peripherals: Peripherals, spawner: Spawner) {
    assert!(
        board.set_wifi_credentials(WifiCredentials::new(wifi::SSID, wifi::PASSWORD)),
        "Wi-Fi peripheral unavailable"
    );

    board.config.node_lease_ttl = core::time::Duration::from_secs(15);
    board.config.node_lease_renewal_interval = core::time::Duration::from_secs(5);

    let outlet = board.outlet::<bool>("led").unwrap();
    // The flash command gives the boards their names. Expose just the board
    // number to the Sensor so the dashboard needs no hard-coded device IDs.
    let number = match option_env!("RUNTIME_NAME") {
        Some("nano-c6-1") => 1u8,
        Some("nano-c6-2") => 2u8,
        _ => 0u8,
    };

    board.tap::<u8>("board_number").unwrap().update(number);

    let power = board.take_pin(19).expect("RGB power GPIO19");
    let data = board
        .take_pin(20)
        .expect("RGB data GPIO20")
        .into_peripheral_output();
    let rmt = Rmt::new(peripherals.RMT, Rate::from_mhz(80)).unwrap();
    let channel = rmt
        .channel0
        .configure_tx(&TxChannelConfig::default().with_clk_divider(1))
        .unwrap()
        .with_pin(data);
    let led = Led {
        channel: Some(channel),
    };

    spawner.spawn(drive_led(led, power, outlet).unwrap());
}

#[embassy_executor::task(embassy_executor = esp_firmware::embassy_executor)]
async fn drive_led(mut led: Led, mut power: Flex<'static>, outlet: Outlet<bool>) {
    power.set_high();
    power.apply_output_config(&OutputConfig::default());
    power.set_output_enable(true);

    Timer::after(Duration::from_millis(10)).await;

    // Three boot flashes verify the LED independently of Cell placement.
    for _ in 0..3 {
        led.show(true);
        Timer::after(Duration::from_millis(150)).await;
        led.show(false);
        Timer::after(Duration::from_millis(150)).await;
    }

    esp_firmware::log::info!("[led] NanoC6 startup test complete (data GPIO20, power GPIO19)");

    loop {
        let on = match select(outlet.changed(), Timer::after(Duration::from_secs(2))).await {
            Either::First((_, on)) => on,
            Either::Second(()) => false,
        };
        // A stopped Cell must not leave the physical LED stuck on.
        led.show(on);
    }
}
