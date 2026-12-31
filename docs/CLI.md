# Command reference

Run `hator` to open the desktop app. The Linux archive contains one executable.
In Windows PowerShell substitute `.\hator.exe` for `hator` in the examples below.
Use `hator --help` to see the complete list.

## Inspect the mouse

```sh
hator status
hator status --json
hator show
hator actions
hator profiles
hator tray
```

`status` uses a short device read. `show` includes the complete active profile and
can contain sensitive bindings. `tray` runs until you choose **Quit indicator**.
`hator demo` opens an isolated sample session without accessing a real receiver.

## Plan and apply

Append `--dry-run` to any setting change to read the mouse, validate the
request and print the proposed profile without writing to the device. Remove
the flag to apply the change. Numbers for stages and buttons start at one.

```sh
hator stages 4 --dry-run
hator stage 2 --dry-run
hator dpi 1600 --dry-run
hator dpi 2 800 20CEA5 --dry-run
hator rate 1000 --dry-run
hator debounce 4 --dry-run
hator sleep 300 --dry-run
hator lod 0.7 --dry-run
hator sensor hp --dry-run
hator peak 120 --dry-run
hator sync on --dry-run
hator snap off --dry-run
hator ripple off --dry-run
hator boost on --dry-run
```

The sleep choices are `30`, `60`, `300`, `600` seconds and `never`.
Peak mode takes `off` or `30`, `60`, `120`, `300`, `600` or `900` seconds.
`sensor lp` selects low power and `sensor hp` selects high performance.

## Lighting

```sh
hator tail wave --dry-run
hator tail static F7EA48 --dry-run
hator tail breath 0088FF --dry-run
hator tail brightness 9 --dry-run
hator tail speed 3 --dry-run
hator dark on --dry-run
hator wheel static --dry-run
hator wheel brightness 8 --dry-run
hator wheel speed 2 --dry-run
```

The other tail modes are `off`, `spectrum` and `flares`. `dark` controls tail
blackout during movement. The wheel supports `off`, `static` and `breath`.
Use the DPI stage color for the wheel. Brightness runs from 1 to 10. Tail
speed runs from 0 to 9. The wheel supports 0–4 on revision 40/4.

## Buttons and macros

| Number | Position |
| --- | --- |
| 1 | Left |
| 2 | Right |
| 3 | Middle |
| 4 | Back |
| 5 | Forward |
| 6 | Underside DPI switch |

```sh
hator actions
hator bind 4 "Volume down" --dry-run
hator bind 4 key Ctrl+Shift+C --dry-run
hator bind 4 lock 400 --dry-run
hator bind 4 burst 2 --dry-run
hator macro check examples/select-and-copy.json
hator bind 4 macro examples/select-and-copy.json --dry-run
hator bind 4 restore --dry-run
```

Keep one left click assignment. For bursts use 1–3 or 0 for auto click.
Record a macro inside the focused Macros page, or add individual events.
Escape and focus loss stop recording. A key press must have a matching release.
Use `Mouse1` through `Mouse5` for mouse buttons. Relative movement uses signed
X and Y values from −128 through 127. Each delay follows its event and ranges
from 0 to 65,535 milliseconds. Macro names are limited to 30 UTF-8 bytes.

```json
{
  "name": "Move and return",
  "repeat": 1,
  "events": [
    { "dx": 20, "dy": -8, "delay_ms": 100 },
    { "dx": -20, "dy": 8, "delay_ms": 0 }
  ]
}
```

## Portable files

The following commands work offline. Imports create a named local profile.
Exports require a new `.json` file. Neither action applies settings.

```sh
hator profile check examples/everyday.json
hator profile import Everyday examples/everyday.json
hator profile export Everyday copy.json
hator profile diff examples/everyday.json copy.json
```

The next commands need the mouse. `save` reads its current profile and can
replace a user profile of the same name. `Original` and `Previous` are reserved.

```sh
hator save Desk
hator diff Everyday
hator load Everyday --dry-run
hator apply examples/everyday.json --dry-run
hator load Previous --dry-run
```

Files use the [example profile](../examples/everyday.json) structure. Profiles
and macros are validated independently. See [recovery](RECOVERY.md) before
using `hator recover`.
