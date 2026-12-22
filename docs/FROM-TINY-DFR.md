# Coming from tiny-dfr

listello is built on tiny-dfr. The default layout shows a Dock, folders, controls,
battery and a clock, and F1–F12 while you hold Fn. For tiny-dfr's plain row of keys, with media
keys under Fn, copy `/usr/share/listello/config.example-function-keys.toml` to
`~/.config/listello/config.toml`.
The package replaces tiny-dfr. See [INSTALL.md](INSTALL.md) for installation steps.

What listello adds is a Dock, a battery, wifi, folders and a control centre, and a config
that lists widgets instead of a fixed row of buttons.

## Your old config

tiny-dfr read `/etc/tiny-dfr/config.toml`. listello reads `/etc/listello/config.toml` and does
**not** read the old file. The format is different, so a copy will be refused with an error
in the log.

| tiny-dfr | listello |
|---|---|
| `PrimaryLayerKeys = [...]` and `MediaLayerKeys = [...]` | `[[widget]]` entries (the strip you see) and `[[fn_widget]]` entries (the strip shown while Fn is held). For tiny-dfr's default `MediaLayerDefault = true`, put the media keys under `[[widget]]` and F1–F12 under `[[fn_widget]]`. For `false`, swap them. |
| `{ Text = "F1", Action = "F1" }` | `kind = "button"`, `label = "F1"`, `keys = ["F1"]` |
| `Action = ["LeftCtrl", "LeftAlt", "F1"]` | `keys = ["LeftCtrl", "LeftAlt", "F1"]` |
| `Icon = "volume_up"` | `icon = "volume-up"` (dashes) |
| `{ Time = "24hr" }` | `kind = "clock"`, `format = "%H:%M"` |
| `{ Battery = "both" }` | `kind = "battery"` (needs the agent) |
| `Stretch = 2` | `flex = 2.0`; or `width = 120.0` for a fixed size in pixels |
| an empty `{ Stretch = 3 }` spacer | no direct equivalent; `[strip] gap` sets the space between all widgets |
| `AdaptiveBrightness`, `ActiveBrightness` | `[core]` table, same names in lower case |

Key names are the same ones tiny-dfr used (`"F5"`, `"VolumeUp"`, `"BrightnessDown"`).

As in tiny-dfr, panels at least 2170 pixels wide get **Esc** on the left. To put it
elsewhere, add a button with `keys = ["Esc"]` on that layer. The normal strip and the Fn
layer are checked separately. Automatic Esc has not been tried on a real 13- or 15-inch model.

### Not carried over yet

`ShowButtonOutlines`, `FontTemplate` and `DoublePressSwitchLayers` have no equivalent today. The
Touch Bar keeps working without them.

`EnablePixelShift` is now `pixel_shift = true` under `[general]`, or "Burn-in protection" in the
settings window. It is off by default, as in tiny-dfr. The picture moves by a pixel a minute, up to 8
to each side.

## Things that behave differently

- **Two services.** `listello-core` is the old daemon's job (panel, touch, keys,
  brightness) and runs without a desktop. `listello-agent` runs in your session and supplies
  windows, icons, battery and wifi. When you stop listello on a T2 Mac,
  the Mac draws its own keys. On Apple Silicon the renderer stays up with the machine's layout.
- **Your config is checked strictly.** An unknown key or a misspelt widget is an error, not
  something silently ignored. A bad edit is reported and the previous layout stays on screen.

## Going back

See the last section of [INSTALL.md](INSTALL.md). Your old `/etc/tiny-dfr/config.toml` is
untouched by listello.
