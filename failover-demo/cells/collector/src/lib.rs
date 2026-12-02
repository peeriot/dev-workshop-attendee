#![no_std]

use myrmic_sdk::db::tree::Kv;
use myrmic_sdk::{InMemory, Metadata, gateway};
use rustlab_messages::{Heartbeat, History, Reading, SavedReading, Snapshot};

// A bounded demo history: the most recent 60 samples, about one minute at one per second.
// Postcard encoding keeps this below the SDK's 8 KiB KV read buffer.
const HISTORY: Kv<History> = Kv::new("ruuvitag-v1");
const MAX_SAMPLES: usize = 60;
static LIVE: InMemory<Option<(Heartbeat, u64)>> = InMemory::new(None);

fn now_ms() -> myrmic_sdk::Result<u64> {
    Ok(myrmic_sdk::now()?.as_millis() as u64)
}

#[myrmic_sdk::init]
fn init(md: Metadata) -> myrmic_sdk::Result {
    let assets = gateway::assets(md.id);
    assets.put(
        "/index.html",
        include_bytes!("../../../dashboard/index.html"),
    )?;
    assets.put("/app.js", include_bytes!("../../../dashboard/app.js"))?;
    assets.put("/style.css", include_bytes!("../../../dashboard/style.css"))?;
    assets.put(
        "/fonts/open-sans-regular.woff2",
        include_bytes!("../../../dashboard/fonts/open-sans-regular.woff2"),
    )?;
    assets.put(
        "/fonts/open-sans-bold.woff2",
        include_bytes!("../../../dashboard/fonts/open-sans-bold.woff2"),
    )?;
    assets.put("/fonts/OFL.txt", include_bytes!("../../../dashboard/fonts/OFL.txt"))?;
    gateway::mount("/rustlab")
        .api("/api")
        .ws("/ws")
        .index("/index.html")
        .bind()
        .map_err(<&'static str>::from)?;
    myrmic_sdk::info!("Dashboard: http://localhost:8080/rustlab/")?;
    Ok(())
}

#[myrmic_sdk::evt]
fn sensor_heartbeat(_md: Metadata, event: Heartbeat) -> myrmic_sdk::Result {
    let received_ms = now_ms()?;
    LIVE.with(|live| *live = Some((event, received_ms)))?;
    Ok(())
}

#[myrmic_sdk::evt]
fn sensor_reading(_md: Metadata, reading: Reading) -> myrmic_sdk::Result {
    let mut history = HISTORY.get("history")?.unwrap_or_default();
    if history.readings.len() >= MAX_SAMPLES {
        history.readings.remove(0);
    }
    history.readings.push(SavedReading {
        received_ms: now_ms()?,
        reading,
    });
    HISTORY.put("history", &history)
}

/// The browser sends this Command through the Gateway. Its session identity is
/// recorded as md.sender, so a normal asynchronous Command returns the result.
#[myrmic_sdk::cmd]
fn snapshot(md: Metadata) -> myrmic_sdk::Result {
    let live = LIVE.with(|live| live.clone())?;
    let history = HISTORY.get("history")?.unwrap_or_default();
    let reply = Snapshot {
        generated_ms: now_ms()?,
        heartbeat: live.as_ref().map(|(h, _)| h.clone()),
        heartbeat_received_ms: live.map(|(_, received)| received),
        history: history.readings,
    };
    myrmic_sdk::send(md.sender, "snapshot_result", &reply)
}
