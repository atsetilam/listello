# Installing listello

listello is built and tested on **Arch Linux with KDE Plasma (Wayland)** on a MacBookPro16,1
(T2), using the [t2linux](https://wiki.t2linux.org/) kernel. That is the only combination
checked on real hardware. Other T2 Macs share the same panel code as
[tiny-dfr](https://github.com/AsahiLinux/tiny-dfr) and should work. The ARM64 build targets
Apple Silicon under Asahi Linux and has yet to be tried on a real machine.

Coming from tiny-dfr? Read [FROM-TINY-DFR.md](FROM-TINY-DFR.md). Coming from Pock on macOS?
Read [FROM-POCK.md](FROM-POCK.md).

## What you need first

- A kernel that drives the Touch Bar: on a T2 Mac that is `linux-t2` (the `appletbdrm` and
  `hid-appletb-bl` drivers). If the Touch Bar shows the function row under tiny-dfr, the
  kernel side is fine.
- KDE Plasma 6 on Wayland, for the Dock. Other desktops are not supported yet: the Dock stays
  empty there, and everything else should work. For a plain function row instead, see
  [Configure](#configure).

## Install

Installation leaves starting listello at login up to each user. On Apple Silicon,
udev starts the renderer when it detects the Touch Bar, since the panel has no firmware
fallback. Every route below ends at [Turn it on](#turn-it-on).

### Debian 13 and Ubuntu 26.04 with apt

listello has an [apt repository](https://atsetilam.github.io/listello-apt/) for these two releases,
x86_64 only. Later versions then arrive with your system updates.

```sh
sudo wget -O /etc/apt/keyrings/listello.gpg https://atsetilam.github.io/listello-apt/listello.gpg
. /etc/os-release
echo "deb [arch=amd64 signed-by=/etc/apt/keyrings/listello.gpg] https://atsetilam.github.io/listello-apt $VERSION_CODENAME main" | sudo tee /etc/apt/sources.list.d/listello.list
sudo apt update
sudo apt install listello
```

The signing key's fingerprint is `35A9 E718 C3CE AF5B 2AAA  6C0E B463 9B74 5F99 A0AF`. The packages
install cleanly in fresh containers of both systems, but have not been tried on a real Touch Bar.

### Ready-made packages

The [latest release](https://github.com/atsetilam/listello/releases/latest) has x86_64 packages
for four systems. Download the one for yours and install it from the directory it is in:

| System | Command |
|---|---|
| Arch Linux | `sudo pacman -U ./listello-*-x86_64.pkg.tar.zst` |
| Debian 13 | `sudo apt install ./listello_*_debian13_amd64.deb` |
| Ubuntu 26.04 | `sudo apt install ./listello_*_ubuntu26.04_amd64.deb` |
| Fedora 44 | `sudo dnf install ./listello-*.fc44.x86_64.rpm` |

These files are not signed. The Debian and Ubuntu packages are not interchangeable. All four
install cleanly in a fresh container of their system, but only the Arch package has run on a
real Touch Bar. They replace `tiny-dfr`.

The sections below build the same packages from a checkout.

### Arch Linux

```sh
git clone https://github.com/atsetilam/listello
cd listello/packaging/arch
makepkg -si
```

The package replaces `tiny-dfr` (pacman will offer to remove it).

`makepkg` builds under `src/` in that directory and puts the package next to it; to keep
the build off a small disk, set `BUILDDIR` and `PKGDEST` to somewhere with room (the build
needs a few GB). `packaging/arch/docker.sh` builds it inside a fresh Arch container instead.

### Debian 13 and Ubuntu 26.04

Build the `.deb` for the release you will install it on. Start from a checkout.

```sh
git clone https://github.com/atsetilam/listello
cd listello
```

**With Docker**, set `IMAGE=ubuntu:26.04` to target Ubuntu 26.04. Omit `IMAGE` for
Debian 13 (the default is `debian:trixie`). Use separate output directories if you
build both packages, as their filenames are identical.

```sh
IMAGE=ubuntu:26.04 BUILDDIR=$HOME/listello-build PKGDEST=$HOME/listello-deb \
  packaging/debian/docker.sh
```

**On Debian 13 without Docker**, install the build dependencies and build locally.

```sh
sudo apt install build-essential debhelper dpkg-dev fakeroot rustup clang libclang-dev \
  pkgconf qt6-base-dev qt6-declarative-dev libcairo2-dev libdbus-1-dev libfontconfig-dev \
  libfreetype-dev libinput-dev libpipewire-0.3-dev librsvg2-dev libudev-dev
rustup default stable
BUILDDIR=$HOME/listello-build PKGDEST=$HOME/listello-deb packaging/debian/build.sh
```

Both routes use `rustup` for Rust 1.92 or newer and need network access to download
the toolchain and crates. Install the resulting package on the target system with `apt`.

```sh
sudo apt install $HOME/listello-deb/listello_*.deb
```

The package replaces `tiny-dfr` and pulls in the Qt and Kirigami modules the settings
window uses.

### Fedora: the `.rpm`

The `.rpm` is built from a checkout. Fedora 44 is the release it is built on. Other
Fedora releases with Qt 6.8 or newer should work, but have not been tried.

```sh
git clone https://github.com/atsetilam/listello
cd listello
sudo dnf install rpm-build make gcc-c++ cargo rust clang clang-devel \
  pkgconf-pkg-config qt6-qtbase-devel qt6-qtdeclarative-devel cairo-devel dbus-devel \
  fontconfig-devel freetype-devel libinput-devel pipewire-devel librsvg2-devel \
  systemd-devel systemd-rpm-macros
BUILDDIR=$HOME/listello-build PKGDEST=$HOME/listello-rpm packaging/fedora/build.sh
sudo dnf install $HOME/listello-rpm/listello-*.rpm
```

Fedora's own `cargo` is new enough (the build needs Rust 1.92 or newer). The build downloads
the crates it needs, so it wants the network. The package replaces `tiny-dfr` and pulls in
the Qt and Kirigami modules the settings window uses.

On a machine that is not Fedora, `packaging/fedora/docker.sh` does the same inside a Fedora
container (it needs Docker, and takes the same `BUILDDIR` and `PKGDEST`).

### ARM64 packages for Apple Silicon

Debian `arm64` and Fedora `aarch64` are **untested preview targets**.
A release that has them marks the files `preview-untested`.

### NixOS

The flake targets `x86_64-linux` and `aarch64-linux`. With flakes enabled, run
`nix build` at the root of the checkout and look under `result/` for the package.
Building alone leaves the systemd units and udev rules outside your system configuration.
NixOS has not been tested on a Touch Bar.

To install, disable tiny-dfr and add listello as an input to your system flake,
for example `inputs.listello.url = "git+file:///absolute/path/to/listello";`. Bind
`listello` in `outputs` and add this module to the `modules` list in `nixosSystem`:

```nix
({ pkgs, ... }:
  let package = listello.packages.${pkgs.stdenv.hostPlatform.system}.default;
  in {
    environment.systemPackages = [ package ];
    systemd.packages = [ package ];
    services.udev.packages = [ package ];
    fonts.packages = [ pkgs.inter ];
  })
```

The packaged layouts and icons live in `result/share/listello/` after a build.
Use that directory in place of `/usr/share/listello/` in [Configure](#configure).
To uninstall, remove the module and input and rebuild your system.

### From source, on any distribution

You need Rust (1.92 or newer), a C++ compiler, clang, `pkg-config`, and the development files
for Qt 6 (Base and Declarative), cairo, D-Bus, fontconfig, freetype, libinput, PipeWire,
librsvg and libudev. At run time the settings window needs the Kirigami and
`qqc2-desktop-style` QML modules and the Inter font.

```sh
git clone https://github.com/atsetilam/listello
cd listello
make
sudo make install
```

`make install` copies the programs, the icons, the systemd units and the udev rules into
`/usr` (the units name `/usr/bin`, so listello is meant to live there). `DESTDIR=` puts
everything under another root instead, for building your own package. Remove tiny-dfr first:
the two must not both be installed.

After installing from source, tell udev and systemd about the new files:

```sh
sudo systemctl daemon-reload
sudo udevadm control --reload
```

## Turn it on

The system side is one socket, which the administrator enables once. On NixOS,
add `systemd.sockets.listello-core.wantedBy = [ "sockets.target" ];` to the module
above and apply the configuration with `sudo nixos-rebuild switch`. On other systems:

```sh
sudo systemctl enable --now listello-core.socket
```

Then each user opens **listello** from the application menu. That starts listello on the
Touch Bar and opens the settings window. The first time, it asks whether to start listello
every time you log in (**Yes, every time** or **Only now**); the choice can be changed later
with *Start at login* in the *General* tab.

On a T2 Mac the renderer runs only while somebody is running listello. *Stop listello*, in the
window or from the tray icon, stops it and gives the Touch Bar back to the keys the Mac draws
itself.

### Two things that are easy to get wrong

- **Enable the socket while `listello-core.service` is stopped.** A socket will not start while
  its service is running. To restart both:
  `sudo systemctl stop listello-core; sudo systemctl start listello-core.socket`.
- **The agent must be the installed one.** KDE only shows a program the list of open windows
  if a desktop file names its executable. That is `/usr/bin/listello-agent` or, on NixOS,
  the agent in the Nix store. Running the agent from a build directory shows an empty Dock.

## Configure

listello starts with a ready-made layout: a Dock with the file manager pinned, folders, a control
centre, battery and clock, with F1–F12 while you hold Fn. All of it can be changed in the settings
window, which saves your own layout in `~/.config/listello/config.toml`. To pin an app, open it,
hold its icon on the Touch Bar and tap the pin.

When an app has several windows, tapping it shows a live picture of each (KDE Plasma only). They
are captured only while that row is open and never leave your computer. To turn them off, set
`window_previews = "off"` under `[strip]`.

To change the layout for every user of the machine, copy the default and edit the copy; listello
reloads it when it changes:

```sh
sudo mkdir -p /etc/listello
sudo cp /usr/share/listello/config.toml /etc/listello/config.toml
```

`/usr/share/listello/config.example-function-keys.toml` is a plain row of function keys and a clock,
with media keys under Fn, for desktops without the Dock. To use it:

```sh
mkdir -p ~/.config/listello
cp /usr/share/listello/config.example-function-keys.toml ~/.config/listello/config.toml
```

Icon names are the files in `/usr/share/listello/` with dashes
instead of underscores (`trash-full` is `trash_full.svg`).

## Going back

```sh
sudo systemctl disable --now listello-core.socket
sudo pacman -R listello        # or: sudo apt remove listello
sudo pacman -S tiny-dfr        # or: sudo apt install tiny-dfr
```

Installed from source with `make install`? Delete the files it put under `/usr` by hand;
`make install DESTDIR=/some/empty/dir` shows the full list.
