# Exercises

One firmware, built in six steps. At the end, your board's button fires your tank on the big screen.

| Folder | Slides | Goal |
|---|---|---|
| [`01-hello`](01-hello/README.md) | 13–15 | Code runs on the chip |
| [`02-join-swarm`](02-join-swarm/README.md) | 16 | Your board joins the Swarm |
| [`03-status-led`](03-status-led/README.md) | 17–18 | The LED shows the Swarm status |
| [`04-button`](04-button/README.md) | 19–20 | One press = one log line |
| [`05-send-command`](05-send-command/README.md) | 21 | Each press sends a Command |
| [`06-tanks`](06-tanks/README.md) | 22 | Each press fires your tank |

Each folder is a complete project with the solution for that step. Stuck? Copy its `src/`, or `cd` into it and `myrmic flash`.

## Start your own project

```sh
myrmic new my-firmware -f
cd my-firmware
cargo update -p esp-hal --precise 2d554a6b3bfff7b73d76ba97db158ff280f01876
```

The `cargo update` line pins esp-hal to the version Myrmic 0.7.1 was tested with. Without it the build fails. (The projects in this folder already have it.)

## Wi-Fi

```sh
WIFI_SSID=MyrmicNest WIFI_PASS=nest-failover-dance-cake \
    myrmic flash --name <your-name> --monitor
```
