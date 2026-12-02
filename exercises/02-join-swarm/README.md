# 2 · Join the Swarm

Slide 16

| | |
|---|---|
| **Goal** | Your board appears in the Swarm |
| **You add** | Nothing in the code: Wi-Fi and a name on the flash command |
| **Done when** | Your name shows in `myrmic network` on the projector |

## Code

```sh
WIFI_SSID=MyrmicNest WIFI_PASS=nest-failover-dance-cake \
    myrmic flash --name <your-name> --monitor
```

## Steps

1. Run the command with **your own** name.
2. Watch the log until the board joins.

## Why

- The Wi-Fi details and your name are built into the firmware.
- Because `setup` returns (exercise 1), Myrmic can join Wi-Fi and the Swarm.

## Stuck?

Check the Wi-Fi spelling, and that there is no loop directly in `setup`.

---

← [01-hello](../01-hello/README.md) · [All exercises](../README.md) · [03-status-led](../03-status-led/README.md) →
