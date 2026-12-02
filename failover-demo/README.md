# Failover demo

The demo from the talk. Two NanoC6 boards share one **Sensor** Cell: it reads a RuuviTag over Bluetooth, and the active board flashes green. A **Collector** Cell on the laptop keeps the readings and shows a dashboard. Unplug the active board: within 30–45 s the Sensor restarts on the other board, and the history is kept.

**You need:** Myrmic CLI 0.7.1, two NanoC6, a RuuviTag (Ruuvi A93B, `D2:75:5C:CC:A9:3B`), and one 2.4 GHz Wi-Fi for the laptop and both boards.

To use another RuuviTag, change `RUUVI_ADDRESS` in `cells/sensor/src/lib.rs`.

## 1. Wi-Fi

Already set to the workshop Wi-Fi (`MyrmicNest`) in `firmware/nano-c6/src/wifi.rs`. For another network, change it there before flashing.

## 2. Flash both boards

One board at a time. Pick it when the CLI asks for the port.

```sh
cd firmware/nano-c6
myrmic flash . --name nano-c6-1 --monitor     # first board
myrmic flash . --name nano-c6-2 --monitor     # second board
```

- Each board flashes green three times after it starts.
- Doesn't enter download mode? Hold its button while plugging it in.

## 3. Start the laptop Node

From this folder, in its own terminal:

```sh
myrmic runtime start runtime.yml --name rustlab-linux --tmp
```

## 4. Deploy

```sh
myrmic network --once     # rustlab-linux, nano-c6-1 and nano-c6-2 (tags esp32c6, ble)
myrmic deploy app.yml     # Collector on the laptop, Sensor on one board
myrmic cells --once       # rustlab-collector and rustlab-sensor
```

Already deployed? `myrmic delete rustlab --app` first.

## 5. Watch

- Dashboard: http://localhost:8080/rustlab/
- Events: `myrmic subscribe sensor_heartbeat sensor_reading`
- The active board flashes green every 2 s.

## 6. Unplug

1. Unplug the active board.
2. Wait 30–45 s.
3. The dashboard shows the other board, the counter restarts, the earlier readings are still there.
4. Plug the board back in and wait for it to join before trying again.

The firmware uses a 15 s Node lease, renewed every 5 s (the default is 60 s and 20 s): that's what makes the switch fast.

## Build error `UnknownIssuer`

If downloading NimBLE fails with this certificate error, run this after the failed build, then flash again:

```sh
cd firmware/nano-c6
curl -fL 'https://github.com/apache/mynewt-nimble/archive/refs/tags/nimble_1_9_0_tag.tar.gz' \
  -o /tmp/nimble_1_9_0_tag.tar.gz
for d in target/riscv32imac-unknown-none-elf/release/build/esp-nimble-host-*/out; do
  cp /tmp/nimble_1_9_0_tag.tar.gz "$d/"
done
```
