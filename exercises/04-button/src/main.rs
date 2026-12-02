#![no_std]
#![no_main]

mod status_led;

use esp_firmware::Board;
use esp_firmware::embassy_executor as exec;
use esp_firmware::embassy_time::{Duration, Instant, Timer};
use esp_firmware::esp_hal::gpio::{Input, InputConfig, Pull};
use esp_firmware::esp_hal::peripherals::Peripherals;

const DEBOUNCE: Duration = Duration::from_millis(20);

#[exec::task(embassy_executor = exec)]
async fn button_handler(mut button: Input<'static>) {
    loop {
        // wait for a press, let the bounce settle, check again
        button.wait_for_low().await;
        Timer::after(DEBOUNCE).await;
        if button.is_high() {
            continue;
        }

        let now = Instant::now();
        esp_firmware::log::info!("[button] clicked @ {}", now.as_millis());

        // wait for the release, let that bounce settle too
        button.wait_for_high().await;
        Timer::after(DEBOUNCE).await;
    }
}

#[esp_firmware::main]
async fn setup(_board: &mut Board, peripherals: Peripherals, spawner: exec::Spawner) {
    status_led::StatusLed::new(peripherals.LEDC, peripherals.GPIO7, 16).spawn(spawner);

    // Button on G9: pull-up, so pressed reads low
    let button = Input::new(peripherals.GPIO9, InputConfig::default().with_pull(Pull::Up));
    spawner.spawn(button_handler(button).unwrap());
}
