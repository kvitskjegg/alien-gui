# Alien GUI

![Alien GUI](alien_gui.png)

**Linux package conversion made simple.**

Alien GUI is a modern graphical interface for Alien, built with Rust and Slint. It provides a simple and intuitive way to convert packages between Linux package formats.

Part of the **Linux Desktop Tools** project.

## Download and installation

**[Download Alien GUI for openSUSE](https://software.opensuse.org/download.html?project=home%3Abjarte_k&package=alien_gui)**

Packages are built through the openSUSE Build Service for:

| Distribution | Architecture |
|---|---|
| openSUSE Tumbleweed | x86_64, i586 |
| openSUSE Slowroll | x86_64, i586 |
| openSUSE Leap 16.0 | x86_64, aarch64 |
| openSUSE Leap 16.1 | x86_64, aarch64 |

If you already have the Linux Desktop Tools repository enabled:

```bash
sudo zypper in alien_gui
```

### Ubuntu

Alien GUI is also available as a native DEB package for Ubuntu.

**[Download Alien GUI for Ubuntu (64-bit)](https://github.com/kvitskjegg/alien-gui/releases/download/v2.0.1/alien-gui_2.0.0_amd64.deb)**

Install the downloaded package:

```bash
sudo apt install ./alien-gui_2.0.0_amd64.deb
```

- Built and tested on Ubuntu 26.04.1 LTS.
- Native desktop integration.
- Dependencies handled automatically by APT.
- No Rust or Cargo installation required.

Other Debian-based distributions have not yet been tested.

## Features

- Convert between RPM, DEB and TGZ packages.
- Automatic source package format detection.
- Live conversion output and clear status messages.
- Package information viewer.
- Persistent conversion history.
- Automatic dependency checks.
- Four built-in color themes: Green, Purple, Light and Black.
- Native file and directory selection.
- Configurable conversion defaults.

## Screenshots

![Package converter](screenshots/convert.png)

![Conversion history](screenshots/history.png)

## Build from source

Install Rust, Cargo and the required system dependencies.

```bash
git clone https://github.com/kvitskjegg/alien-gui.git
cd alien-gui
cargo build --release
```

Run the application:

```bash
./target/release/alien-gui
```

Alien GUI requires Alien, Fakeroot and the appropriate package-building tools for the selected conversion format.

## Version 2.0

Version 2.0 is a complete rewrite of the original Bash/Qarma application using Rust and Slint.

It retains the original application icon and RPM package name, allowing existing openSUSE users to upgrade directly.

## Links

- [Linux Desktop Tools](https://linuxdesktoptools.rf.gd)
- [openSUSE Build Service](https://build.opensuse.org/package/show/home:bjarte_k/alien_gui)
- [Download packages](https://download.opensuse.org/repositories/home:/bjarte_k/)

## License

GPL-3.0-or-later

Developed by Bjarte Kaldestad.

# Alien GUI 2.0.0

Linux package conversion made simple.

A Rust/Slint graphical frontend for Alien, supporting RPM, DEB and TGZ conversion, package information and conversion history. Converted packages are not guaranteed to be installable on other distributions.

## Build and run

Copy the tested RC1 Cargo.lock into this directory if available, then run `cargo run`. Existing settings and history are retained.

## RPM and OBS

The RPM and OBS package name remains `alien_gui`; the executable and desktop ID are `alien-gui`. The original icon is retained.

Run `./prepare-rpm.sh` to build and vendor dependencies. It produces `dist/alien_gui-2.0.0.tar.gz`, `dist/vendor.tar.zst` and `dist/alien_gui.spec`. Initial dependency downloads require network access; RPM builds offline.

Copy both archives into your RPM SOURCES directory and run `rpmbuild -ba dist/alien_gui.spec`. Install and test the resulting RPM before submitting the three files to OBS.

The final source is derived from the locally tested RC1. This final revision has not been compiled or RPM-built in the generation environment.
