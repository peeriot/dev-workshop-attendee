#![no_std]
#![no_main]

mod status_led;

use esp_firmware::Board;
use esp_firmware::embassy_executor as exec;
use esp_firmware::embassy_time::{Duration, Timer};
use esp_firmware::esp_hal::peripherals::Peripherals;

#[exec::task(embassy_executor = exec)]
async fn hello() {
    loop {
        esp_firmware::log::info!("hello");
        Timer::after(Duration::from_millis(500)).await;
    }
}

#[esp_firmware::main]
async fn setup(_board: &mut Board, peripherals: Peripherals, spawner: exec::Spawner) {
    // Status LED on G7, dimmed to 16/1024, in its own task
    status_led::StatusLed::new(peripherals.LEDC, peripherals.GPIO7, 16).spawn(spawner);

    spawner.spawn(hello().unwrap());
}
