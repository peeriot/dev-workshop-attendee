# 1 · Hello

Slides 13–15

| | |
|---|---|
| **Goal** | Code runs on the chip |
| **You add** | A task that logs "hello" every 500 ms |
| **Done when** | "hello" every half second in the log |

## Code

```rust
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
```

## Steps

1. Type the code into `src/main.rs`.
2. Run `myrmic flash --monitor`. The first build takes a few minutes.

## Why

- The loop runs in a **task**, so `setup` returns.
- Myrmic starts Wi-Fi and the Swarm only after `setup` returns.

## What the macros generate

Curious what `#[esp_firmware::main]` and `#[exec::task]` turn your code into? [`main.expanded.rs`](main.expanded.rs) is this file after the macros run, with short comments. You don't need it for the exercise.

## Stuck?

Use `src/main.rs` from this folder.

---

[All exercises](../README.md) · [02-join-swarm](../02-join-swarm/README.md) →
