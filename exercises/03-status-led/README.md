# 3 · Status LED

Slides 17–18

| | |
|---|---|
| **Goal** | The LED shows how far your board is in the Swarm |
| **You add** | `status_led.rs`, the Board and Peripherals in `setup`, one line |
| **Done when** | The LED goes off → fast flash → slow flash → solid |

## Code

```rust
mod status_led;

use esp_firmware::Board;
use esp_firmware::esp_hal::peripherals::Peripherals;

#[esp_firmware::main]
async fn setup(_board: &mut Board, peripherals: Peripherals, spawner: exec::Spawner) {
    status_led::StatusLed::new(peripherals.LEDC, peripherals.GPIO7, 16).spawn(spawner);
    spawner.spawn(hello().unwrap());
}
```

## Steps

1. Copy `src/status_led.rs` from this folder into your `src/`.
2. Add `mod status_led;`, the two new parameters and the `StatusLed` line.
3. Flash with Wi-Fi and your name (as in exercise 2).

## Why

- `status_led.rs` dims the LED with PWM and blinks it to show the Swarm status.
- **Keep `_board: &mut Board`**: without it next to `peripherals`, Myrmic doesn't start Wi-Fi.

## Stuck?

Use `src/main.rs` from this folder.

---

← [02-join-swarm](../02-join-swarm/README.md) · [All exercises](../README.md) · [04-button](../04-button/README.md) →
