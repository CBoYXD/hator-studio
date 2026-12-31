# Backups and recovery

## How a write works

Hator Studio locks the device across its own processes. It checks the mouse
model, connection, firmware, active hardware slot and current settings against
the last full read. A changed mouse or a pending journal blocks a new write.

Before sending any new settings it saves the previous profile and a record of
the affected bytes. It writes only changed records, in an order that preserves
an available left click and a valid active DPI stage. It reads back each complete
record and finally decodes the profile again.

If a write fails, the app attempts to restore the saved values. A journal stays
on disk when automatic recovery cannot finish. A wireless interruption can
leave the mouse partially updated until the next successful recovery.

## Recover a disconnected mouse

1. Quit other mouse utilities. Reconnect the same HTM640 and the same receiver.
   Move the mouse to wake it.
2. Keep the original configuration directory intact. Open **Hator Studio** and
   choose **Recover**, or run `hator recover` once.
3. Refresh the device and check your settings. The app removes the journal only
   after verifying the restored profile.

If recovery detects an unexpected value, stop editing. Preserve a private copy
of your configuration directory. Check that the receiver, firmware and active
hardware profile match. See the [support guidelines](../SECURITY.md) before
sharing a report. Avoid editing or deleting `pending.json` to force a new write.

## Files

| Item | Purpose |
| --- | --- |
| `Original.json` | First full read for this local installation |
| `Previous.json` | State before the most recent write attempt |
| `profiles/*.json` | Named local setups |
| `pending.json` | Recovery journal for a write in progress |
| `.device.lock` | Coordinates device access across GUI, CLI and indicators |

Linux uses `$XDG_CONFIG_HOME/hator-studio`, falling back to
`~/.config/hator-studio`. On Windows it is `%LOCALAPPDATA%\hator-studio`.
The receiver provides no unique mouse serial. Use one physical mouse per
configuration directory. Keep backups private.

`Original` means the first configuration the app read. It can include earlier
customizations. Load it from **Profiles**, inspect the draft, then apply it if
appropriate. For a hardware factory reset use the manufacturer's instructions.
