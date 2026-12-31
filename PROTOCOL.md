# HTM640 wireless notes

The tested device is a Compx receiver with USB ID `379a:3904`, model bytes 40 and 4, mouse firmware 3.12. The 2.4 GHz configuration interface was USB interface 01, vendor usage page `FF02`, usage `02`, input/output report number 8. The OS keeps the pointing and keyboard interfaces. Do not use the wired Pulsar 3 protocol for this receiver.

## Format

Reports are 17 bytes including the report number. Bytes 0 and 1 are the report number and command. Byte 2 is zero for a request or successful answer. Bytes 3–4 are a big-endian offset and byte 5 is the payload length. Bytes 6–15 hold up to ten bytes. The unsigned 8-bit sum over the whole packet, including byte 16, is 0x55. The same rule applies separately to each checksummed setting.

| Decimal command | Use |
|---|---|
| 1 | Device identification |
| 3 | Radio online state |
| 4 | Battery percentage, charge flag, millivolts |
| 7, 8 | Write and read a record |
| 14, 18 | Active hardware profile and firmware version |
| 22, 23 | Set and get wireless boost |

Writes are limited to modelled settings. Sequence numbers are unavailable, so Hator Studio locks the device across its processes and checks the reply opcode, checksum and address. A matching acknowledgement alone does not count as successful storage. The firmware can acknowledge each fragment of a macro while still returning the old value. Send the whole record before checking it. After a write, compare the stored bytes and decode the full active profile again.

## Offsets in decimal

Each scalar has a single value byte and a checksum byte. A stage, color or binding uses three data bytes and one checksum.

| Offset | Data |
|---|---|
| 0, 2, 4 | Interval in ms, number of enabled DPI stages, zero-based stage |
| 10 | Lift-off distance. Code 3 corresponds to 0.7 mm on model 4 |
| 12 + 4i | X and Y counts and flags. Model 4 uses matching counts of DPI / 50 minus one, flags zero in the supported range |
| 44 + 4i | RGB color for each stage |
| 76, 78, 80, 82 | Wheel mode, brightness, speed, enabled |
| 96 + 4i | Left, right, middle, back, forward, underside DPI |
| 160–166, 167 | Tail mode, RGB, speed, brightness, checksum, then separate enable scalar |
| 169, 171, 173 | Debounce in ms, Motion Sync, sleep in ten-second units or 255 for never |
| 175, 177, 179 | Angle snapping, ripple control, motion blackout |
| 181, 183, 185 | Peak mode, peak timer, sensor power mode |
| 256 + 32i | Shortcut or media record |
| 768 + 384i | Macro record |

A shortcut consists of an event count, three bytes per event and a checksum. Send presses in order and releases in reverse order. A macro has a byte for UTF-8 name length, 30 name bytes padded with 0xff, an event count, up to 70 five-byte events, and a checksum that starts at the event count. Event values are little endian and post-event delays are big endian. Clearing an erased macro slot during rollback requires a valid empty record. The unused suffix is outside the decoded record.

## Evidence and limits

Settings were temporarily changed and read back on one receiver. Tests covered active stage, stage count, DPI, stage color, 500/1000 Hz, debounce, sleep, lift-off distance, sensor and peak modes, Motion Sync, angle snapping, ripple control, wireless boost, tail and wheel settings, a shortcut, a media binding and a two-event macro. A separate read verified that the original profile was restored. The test measured settings in memory. It did not measure real polling frequency, sensor displacement or every emitted input event. No factory reset, firmware command, Bluetooth test or cable test was performed.

## References

- [HATOR support and model list](https://hator.com/pages/software-download)
- [HATOR SyncHUB Web](https://hator.io/) version 3.2.14 supplied the device identifiers, setting formats and limits used for interoperability. No web client code or vendor binaries are bundled.
- [HTM640 manual](https://downloads.hator.com/wp-content/uploads/instructions/hator-mice-manual/HATOR_Pulsar_3_Pro_wireless_HTM640_manual.pdf) for the physical button layout.
- [pulsar-linux](https://github.com/cjvnjde/pulsar-linux) documents a different wired mouse, `379a:3910`.

## Portable macros and recovery

Key and button events keep their original JSON representation. A movement event
contains signed 8-bit fields `dx` and `dy` plus `delay_ms`. The on-device bytes
are `85 XX YY HH LL` in hexadecimal. A negative delta uses two's complement.
Automated round trips cover both extremes and mixed key/movement sequences.

A recovery journal describes the original profile, the desired profile, the
settings that might have changed, the product ID, firmware and hardware profile.
Recovery validates each destination against a newly derived change list, checks
the current bytes for conflicts, then decodes a simulated restore before sending
any write. The receiver does not expose a unique mouse serial. Matching product,
revision and firmware cannot distinguish two identical physical devices.
