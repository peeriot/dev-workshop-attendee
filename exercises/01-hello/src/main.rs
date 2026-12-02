#![no_std]
#![no_main]

use esp_firmware::embassy_executor as exec;
use esp_firmware::embassy_time::{Duration, Timer};

#[exec::task(embassy_executor = exec)]
async fn hello() {
    loop {
        esp_firmware::log::info!("hello");
        Timer::after(Duration::from_millis(500)).await;
    }
}

#[esp_firmware::main]
async fn setup(spawner: exec::Spawner) {
    spawner.spawn(hello().unwrap());
}
