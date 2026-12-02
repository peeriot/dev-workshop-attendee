#![no_std]
extern crate alloc;
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

/// One incarnation of the Sensor Cell; counters reset when it starts again.
#[derive(Clone, Serialize, Deserialize, myrmic_sdk::Message)]
pub struct Heartbeat {
    pub node: String,
    pub incarnation: u64,
    pub counter: u32,
    pub board_number: Option<u8>,
}

#[derive(Clone, Serialize, Deserialize, myrmic_sdk::Message)]
pub struct Reading {
    pub node: String,
    pub incarnation: u64,
    pub counter: u32,
    pub sensor: String,
    pub temperature_c: f32,
    pub humidity_percent: f32,
    pub voltage_v: f32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct SavedReading {
    /// Reception time on the Linux Collector, milliseconds since Unix epoch.
    pub received_ms: u64,
    pub reading: Reading,
}

#[derive(Default, Serialize, Deserialize)]
pub struct History {
    pub readings: Vec<SavedReading>,
}

#[derive(Serialize, Deserialize, myrmic_sdk::Message)]
pub struct Snapshot {
    pub generated_ms: u64,
    pub heartbeat: Option<Heartbeat>,
    pub heartbeat_received_ms: Option<u64>,
    pub history: Vec<SavedReading>,
}
