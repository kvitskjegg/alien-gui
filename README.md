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
