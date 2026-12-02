# 6 · Tanks

Slide 22

| | |
|---|---|
| **Goal** | Press your board's button, your tank fires on the big screen |
| **You add** | `tank.rs`, serde, and a real tank command |
| **Done when** | Your tank fires in the arena |

## Code

```rust
mod tank;
use tank::{Action, Command};

const TANK: &str = "your-team";   // same name as a teammate = same tank

// in the button task, on each press:
let fire = Command { action: Action::Fire, name: TANK };
let mut tx = cell.open().await;
let _ = tx.send(router, "tank", &fire).await;
let _ = tx.commit().await;
```

In `Cargo.toml`, under `[dependencies]`:

```toml
serde = { version = "1", default-features = false, features = ["derive"] }
```

## Steps

1. Copy `src/tank.rs` from this folder into your `src/`.
2. Add the serde line to `Cargo.toml`.
3. Build the `Command`, and use `send` instead of `send_command`.
4. Pick a team name, flash, play.

## Why

- The same tank name = the same tank: team up.
- More than ~3 shots per second overheats the tank.
- Other actions are in `tank.rs`: `Forward`, `TurnTank`, `Shield`…

## Stuck?

Use `src/main.rs` from this folder.

---

← [05-send-command](../05-send-command/README.md) · [All exercises](../README.md)
