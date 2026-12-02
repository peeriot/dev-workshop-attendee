# 5 · Send a Command

Slide 21

| | |
|---|---|
| **Goal** | Each press sends a Command to the router (the arena's Cell) |
| **You add** | Register your board as a Cell, then open → send → commit on each press |
| **Done when** | No error in the log after each press |

## Code

```rust
extern crate alloc;
use esp_firmware::{Cell, Network, Sri};

// setup also takes `net: Network`:
let cell = match net.register("your-name", &[]) {
    Ok(cell) => cell,
    Err(err) => { esp_firmware::log::error!("unable to register cell: {err:?}"); return; }
};
spawner.spawn(button_handler(button, cell).unwrap());

// in the button task, on each press:
let mut tx = cell.open().await;
let _ = tx.send_command(router, "tank", [0xde, 0xad, 0xbe, 0xef].to_vec()).await;
let _ = tx.commit().await;
```

## Steps

1. Add `net: Network` to `setup`.
2. `register` with **your own name**.
3. Give the Cell to the button task, and add open / send / commit on each press.

## Why

- The same name gives the same address: use yours.
- Nothing leaves the board until `commit`.

## Stuck?

Use `src/main.rs` from this folder.

---

← [04-button](../04-button/README.md) · [All exercises](../README.md) · [06-tanks](../06-tanks/README.md) →
