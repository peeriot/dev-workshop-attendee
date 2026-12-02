#![no_std]
#![no_main]

mod status_led;
mod tank;

use esp_firmware::embassy_executor as exec;
use esp_firmware::embassy_time::{Duration, Instant, Timer};
use esp_firmware::esp_hal::gpio::{Input, InputConfig, Pull};
use esp_firmware::esp_hal::peripherals::Peripherals;
use esp_firmware::{Board, Cell, Network, Sri};
use tank::{Action, Command};

const DEBOUNCE: Duration = Duration::from_millis(20);

// The tank you drive. Same name as a teammate = the same tank.
const TANK: &str = "your-team";

#[exec::task(embassy_executor = exec)]
async fn button_handler(mut button: Input<'static>, mut cell: Cell) {
    let router = Sri::from_target("router").unwrap();

    loop {
        button.wait_for_low().await;
        Timer::after(DEBOUNCE).await;
        if button.is_high() {
            continue;
        }

        let now = Instant::now();
        esp_firmware::log::info!("[button] fire @ {}", now.as_millis());

        let fire = Command { action: Action::Fire, name: TANK };
        let mut tx = cell.open().await;
        let _ = tx.send(router, "tank", &fire).await;
        if let Err(err) = tx.commit().await {
            esp_firmware::log::warn!("tank command failed: {err:?}");
        }

        button.wait_for_high().await;
        Timer::after(DEBOUNCE).await;
    }
}

#[esp_firmware::main]
async fn setup(_board: &mut Board, net: Network, peripherals: Peripherals, spawner: exec::Spawner) {
    status_led::StatusLed::new(peripherals.LEDC, peripherals.GPIO7, 16).spawn(spawner);

    // Become a Cell. Use YOUR OWN name.
    let cell = match net.register("your-name", &[]) {
        Ok(cell) => cell,
        Err(err) => {
            esp_firmware::log::error!("unable to register cell: {err:?}");
            return;
        }
    };

    let button = Input::new(peripherals.GPIO9, InputConfig::default().with_pull(Pull::Up));
    spawner.spawn(button_handler(button, cell).unwrap());
}
