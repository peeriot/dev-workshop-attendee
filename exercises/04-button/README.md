# 4 · Button

Slides 19–20

| | |
|---|---|
| **Goal** | One press = one log line |
| **You add** | The button on G9, and a task that debounces it |
| **Done when** | One press gives exactly one line in the log |

## Code

```rust
use esp_firmware::embassy_time::Instant;
use esp_firmware::esp_hal::gpio::{Input, InputConfig, Pull};

const DEBOUNCE: Duration = Duration::from_millis(20);

#[exec::task(embassy_executor = exec)]
async fn button_handler(mut button: Input<'static>) {
    loop {
        button.wait_for_low().await;          // a press starts
        Timer::after(DEBOUNCE).await;         // let the bounce settle
        if button.is_high() { continue; }     // it was noise
        esp_firmware::log::info!("[button] clicked @ {}", Instant::now().as_millis());
        button.wait_for_high().await;         // wait for the release
        Timer::after(DEBOUNCE).await;
    }
}

// in setup:
let button = Input::new(peripherals.GPIO9, InputConfig::default().with_pull(Pull::Up));
spawner.spawn(button_handler(button).unwrap());
```

## Steps

1. Add the button and a log line (slide 19). Flash, press many times.
2. Add the debounce loop (slide 20). Flash again.
3. The `hello` task can go now.

## Why

- Pull-up: the pin is high at rest, **low when pressed**.
- The contacts bounce, so wait 20 ms and read again.
- The waits are async: the LED keeps running.

## Stuck?

Use `src/main.rs` from this folder.

---

← [03-status-led](../03-status-led/README.md) · [All exercises](../README.md) · [05-send-command](../05-send-command/README.md) →
