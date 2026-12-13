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
