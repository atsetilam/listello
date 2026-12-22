# listello

**Widgets that make the MacBook Pro Touch Bar useful, on Linux.**

A Dock with your apps and their windows, your folders, volume and brightness, battery, Wi-Fi, a
clock. Choose the widgets you want and put them in the order you like. F1–F12 haven't gone
anywhere: hold Fn.

Built on [tiny-dfr](https://github.com/AsahiLinux/tiny-dfr) and inspired by
[Pock](https://github.com/pock/pock).

![The whole Touch Bar: an app starts from the Dock, another shows its windows, Fn brings up F1 to F12, and an app is closed from its icon](docs/demo/strip.gif)

A *listello* (*lee-STEL-loh*) is a thin decorative strip: in tiling, the narrow border course.

## What it does

<table>
<tr>
<td width="50%">

**Your apps, one tap away**

Your favourite apps and everything else that is open. Tap one to switch to it. If it isn't
running, its icon bounces until the window shows up.

</td>
<td width="50%">

<img src="docs/demo/launch.gif" alt="Tapping an app in the Dock: its icon bounces until the window opens, then a dot appears under it">

</td>
</tr>
<tr>
<td width="50%">

**See the window before you pick it**

Tap an app with several windows and they line up along the strip, each with a live picture of
what is in it. Yes, video plays in there.

</td>
<td width="50%">

<img src="docs/demo/windows.gif" alt="An app's windows side by side on the Touch Bar, one of them playing a video">

</td>
</tr>
<tr>
<td width="50%">

**Close things without the mouse**

Rest a finger on an app. It wiggles, and out come close, minimise, maximise, and a pin to keep
it in the Dock. Pock never had this one.

</td>
<td width="50%">

<img src="docs/demo/hold.gif" alt="Holding an app's icon brings out coloured buttons; tapping the red one closes the app">

</td>
</tr>
<tr>
<td width="50%">

**Folders, and an honest bin**

Screenshots, Downloads, or any folder you like. The bin looks full when it is full.

</td>
<td width="50%">

<img src="docs/demo/folders.gif" alt="Tapping Downloads opens the file manager; later the bin fills up">

</td>
</tr>
<tr>
<td width="50%">

**A control centre**

Lock the screen, light up the keyboard, change brightness and volume. Hold a button and it
keeps going.

</td>
<td width="50%">

<img src="docs/demo/controls.gif" alt="Tapping the brightness, volume and mute buttons">

</td>
</tr>
<tr>
<td width="50%">

**Function keys when you need them**

Hold Fn for F1–F12. Let go and your widgets are back.

</td>
<td width="50%">

<img src="docs/demo/fn.gif" alt="Holding the Fn key turns the strip into function keys">

</td>
</tr>
<tr>
<td width="50%">

**Make it yours**

It comes with a layout that works from the start, and you can change nearly all of it. Click a
widget to edit it, drag it to move it, add your own buttons and shortcuts. If you prefer text
files, there is one.

Missing something? Here is [what's on the list](https://github.com/atsetilam/listello/issues),
starting with [writing your own widgets](https://github.com/atsetilam/listello/issues/1).

</td>
<td width="50%">

<img src="docs/demo/settings.png" alt="The settings window: a picture of the strip on top, the chosen widget's options below">

</td>
</tr>
</table>

## Install

First, [will it work on your Mac?](#will-it-work-on-my-mac)

### 1. Ready-made packages

Download the file for your system from the
**[latest release](https://github.com/atsetilam/listello/releases/latest)** and, in the folder you
saved it in, run:

| System | Command |
|---|---|
| Arch Linux | `sudo pacman -U ./listello-*-x86_64.pkg.tar.zst` |
| Debian 13 | `sudo apt install ./listello_*_debian13_amd64.deb` |
| Ubuntu 26.04 | `sudo apt install ./listello_*_ubuntu26.04_amd64.deb` |
| Fedora 44 | `sudo dnf install ./listello-*.fc44.x86_64.rpm` |

On Debian 13 and Ubuntu 26.04 you can use the
[apt repository](docs/INSTALL.md#debian-13-and-ubuntu-2604-with-apt) instead: later versions then
arrive with your system updates.

Then **turn it on**, because installing it starts nothing:

```sh
sudo systemctl enable --now listello-core.socket
```

and open **listello** from the application menu. That's it: look down.

### 2. Tell your agent

If you have an AI coding agent on your Mac, paste this:

```text
Install listello, a Touch Bar widget manager, on this Mac.
Follow https://raw.githubusercontent.com/atsetilam/listello/main/docs/INSTALL.md

1. Check the Mac model (cat /sys/class/dmi/id/product_name), the distribution and its
   version, the processor architecture, and the desktop. Tell me if the guide says my
   combination is untested or unsupported.
2. Install the ready-made package for my system from the latest release. If there is none,
   explain my options before building anything.
3. Turn it on as described under "Turn it on".
4. Check that listello-core.socket is active, that listello-core and the user service
   listello-agent are running, and that their logs show no errors. Then ask me what I see
   on the Touch Bar.

Ask me before every command that needs sudo, and before removing any package.
```

### 3. Build it yourself

On Arch:

```sh
git clone https://github.com/atsetilam/listello && cd listello/packaging/arch && makepkg -si
```

Then turn it on as above. For Debian, Ubuntu, Fedora, NixOS and everything else, see the
**[install guide](docs/INSTALL.md)**.

## Will it work on my Mac?

| | |
|---|---|
| **16-inch 2019 (MacBookPro16,1)**, Arch Linux, KDE Plasma 6 on Wayland | **Yes.** It is the one I use, and the only one tested. |
| **Other T2 Macs** with a Touch Bar | They should work. On models without a physical Esc key, listello adds one on the left. [Tell me how it goes](https://github.com/atsetilam/listello/issues/11). |
| **Apple Silicon** under Asahi Linux | An untested preview. Nobody has tried it on a real machine: [be the first](https://github.com/atsetilam/listello/issues/10). |
| **Debian, Ubuntu, Fedora** | The packages install cleanly, but have never met a real Touch Bar. |
| **GNOME, Sway, Hyprland, X11** | The Dock stays empty, because [it needs KDE Plasma](https://github.com/atsetilam/listello/issues/8). Everything else should work. |

On a T2 Mac, stopping listello gives the Touch Bar back to the Mac's own keys, so trying it costs
you nothing.

## How it is put together

| Part | What it does |
|---|---|
| `listello-core` | Draws the strip and reads your touches. A system service with as few privileges as possible. |
| `listello-agent` | Runs as you, in your desktop session: knows your windows, icons, battery and Wi-Fi, and does what the buttons ask. |
| `listello-settings` | The settings window and the optional tray icon, in English and Italian. |

The part that touches the hardware can't see your desktop, and the part that sees your desktop
can't touch the hardware. The reasoning behind this and everything else is in
[docs/DESIGN.md](docs/DESIGN.md).

## Inspired by Pock

What listello draws is **[Pock](https://github.com/pock/pock)**'s idea, by
**[Pierluigi Galdi](https://github.com/pigigaldi)**: the macOS app that turned the Touch Bar
from a curiosity into the most useful strip on the laptop. I am probably one of the very few
people who loved the Touch Bar, and that is entirely Pock's doing. Apple should have shipped Pock
as standard.

Then Apple announced the end of macOS on Intel Macs. The only way to keep my 2019 16-inch
MacBook Pro alive was to move to Linux, and [t2linux](https://wiki.t2linux.org/) makes it run
beautifully. But on Linux the Touch Bar goes back to a fixed row of keys, and I would not have
lasted a minute without Pock.

So this is Pock's behaviour, rewritten from scratch in Rust for Linux. It contains none of Pock's
code and has no connection to the Pock project. [Coming from Pock?](docs/FROM-POCK.md) Here is
what changes.

**If Pock made your Touch Bar worth having, [throw some money at its
author](https://www.paypal.com/paypalme/pigigaldi).**

## Built on tiny-dfr

listello is a fork of **[tiny-dfr](https://github.com/AsahiLinux/tiny-dfr)**, by
**The Asahi Linux Contributors**, and would not exist without it.

tiny-dfr solved the genuinely hard part: opening the Touch Bar's display and drawing on it, reading
touches, driving the backlights, giving up the privileges it doesn't need, and doing all that on
both T2 Intel Macs and Apple Silicon. listello keeps that work and builds its widgets on top.
Files that come from tiny-dfr say so at the top, and its git history is preserved here.

tiny-dfr's maintainers have asked that AI agents not take part in their repository, and
listello respects that by staying out of it entirely: it sends nothing back, and **bugs in
listello belong here, not there** (see [CONTRIBUTING](CONTRIBUTING.md)). If all you want is a
reliable function row, tiny-dfr is smaller, simpler and packaged in most distributions. It may be
exactly what you need. [Coming from tiny-dfr?](docs/FROM-TINY-DFR.md) Here is what changes.

## Licence

listello is under the MIT licence, like Pock and tiny-dfr. Some icons are under Apache-2.0. Both
upstream notices ship unmodified: [`LICENSE`](LICENSE) (MIT) and
[`LICENSE.material`](LICENSE.material) (Apache-2.0).

* tiny-dfr is copyright The Asahi Linux Contributors. Its history is merged into this repository,
  so `git log` and `git blame` credit its authors for their work.
* tiny-dfr embeds Google's
  [material-design-icons](https://github.com/google/material-design-icons), under
  [Apache License Version 2.0](LICENSE.material). Some are derivatives, with edits made by
  [kekrby](https://github.com/kekrby). They are kept here unchanged.
* Other icons are from [Lucide](https://lucide.dev), under the licence in
  [`share/listello/LICENSE.lucide`](share/listello/LICENSE.lucide).
* Text on the strip is set in [Inter](https://rsms.me/inter/), by Rasmus Andersson, installed as a
  dependency. A copy ships with the tests (`crates/listello-ui/tests/fonts/`), under the SIL Open
  Font License included next to it.
* The app icons in the pictures on this page are from KDE's
  [Breeze](https://invent.kde.org/frameworks/breeze-icons), under the LGPL. The windows, files and
  pictures in them are made up.

## Disclaimer

listello was written almost entirely by AI. I decided what to build and how it should behave, and
tested it by poking my own Touch Bar until it did. If you find an elegant piece of code in here,
I had nothing to do with it. If you find a terrible one, same.

It comes with no warranty of any kind (see [LICENSE](LICENSE)). If it makes you cry with joy or
with pain, or your MacBook explodes, that is not on me. If it explodes with F1–F12 still showing,
though, I'd call that a pass.
