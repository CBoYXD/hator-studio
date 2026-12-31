# HTM640 feature coverage

The comparison uses the HTM640 entry on the
[HATOR download page](https://hator.com/pages/software-download), the
[HTM640 manual](https://downloads.hator.com/wp-content/uploads/instructions/hator-mice-manual/HATOR_Pulsar_3_Pro_wireless_HTM640_manual.pdf)
and the device-specific controls and data formats in [SyncHUB Web 3.2.14](https://hator.io/).
It covers the 2.4 GHz receiver for this model. Other SyncHUB versions and other
mice may expose different options.

| Area | SyncHUB reference for this mouse | Hator Studio |
| --- | --- | --- |
| Sensitivity | Select, enable and color DPI stages | Six on revision 40/4. 50–12,000 DPI, steps of 50 through 10,000 and 100 above. Colors drive the wheel indicator. |
| Polling | 125, 250, 500 and 1000 Hz | Same four rates, with the configured report interval in the overview. |
| Tracking | Debounce, lift-off, Motion Sync, angle snapping, ripple control | 0–20 ms debounce. Lift-off of 0.7, 1 or 2 mm on revision 40/4. Independent switches for all three filters. |
| Power | Sleep, sensor power mode, peak performance and long range | Sleep after 30 s, 1, 5 or 10 min, or never. Low power and high performance modes. Peak timers from 30 s to 15 min. Wireless boost. |
| Lighting | Wheel mode, stage color and tail RGB controls | Static or breathing wheel, five tail effects, ten brightness levels, speed, blackout while moving and a live preview. Either light can be turned off. |
| Buttons | Mouse, scrolling, keyboard, media, DPI, rate, lighting, rapid clicks | Six configurable positions, shortcuts of up to five keys, media actions, hold-to-lock DPI, bursts, auto click and restoring one assignment. |
| Macros | Repetition, keyboard and mouse events with delays | Up to 70 events, 1–255 repetitions, 16-bit delays, relative X/Y movement, press/release validation, event ordering and total duration. |
| Profiles | Device settings and profile management | Edit the active hardware configuration and keep named local copies. Share Hator Studio JSON. The vendor's profile file format is separate. |
| Device | Battery, firmware and connection status | Battery percentage, voltage, charging state, firmware, USB product ID and HID interface. |
| Maintenance | Vendor maintenance and recovery functions | Use HATOR tools for firmware, pairing and a factory reset. Hator Studio verifies settings and keeps local backups. |

## Extra tools in Hator Studio

- Compare a draft with the last read in the GUI, compare two files offline or
  compare a saved setup with the mouse from a terminal.
- Audit a change with `--dry-run` and script settings with the same validation
  as the desktop app. Read battery, DPI and polling rate as JSON.
- Preserve the first read, the previous configuration and an interrupted-write
  journal. Verify changed records and then reread the active profile.
- Use a temporary demo without opening a HID device. Import or export a single
  macro separately from the rest of a profile.
- Test five pointer buttons and vertical scrolling in a focused window.
  Counts represent OS events. A single physical wheel step can produce more
  than one event.
- Show battery and DPI on the desktop through an optional GNOME extension,
  Linux StatusNotifier or the Windows notification area.

## Evidence and limits

On Linux, the tested receiver reported `379a:3904`, model 40/4 and firmware
3.12. Physical checks included reversible changes to sensitivity, polling,
sensor settings, lights, power, shortcuts, media and a short macro. A final read
matched the original configuration. See [protocol notes](../PROTOCOL.md) for
the exact scope. The preview illustrates the selected colors and animation.

The 40/14 layout allows eight stages, a different wheel speed range and 1 or 2 mm
lift-off. It is based on protocol information alone. No test claims are made for
that revision, a mouse connected to Windows, Bluetooth or the cable. Recording
and encoding a relative movement has automated coverage. The physical cursor
movement was not measured. Reported Hz and DPI are configuration values.
