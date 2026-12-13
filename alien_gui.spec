Name:           alien_gui
Version:        2.0.0
Release:        0
Summary:        Graphical Linux package converter
License:        GPL-3.0-or-later
URL:            https://linuxdesktoptools.rf.gd
Source0:        %{name}-%{version}.tar.gz
Source1:        vendor.tar.zst

BuildRequires:  cargo
BuildRequires:  rust
BuildRequires:  gcc-c++
BuildRequires:  pkgconfig
BuildRequires:  pkgconfig(fontconfig)
BuildRequires:  pkgconfig(freetype2)
BuildRequires:  pkgconfig(wayland-client)
BuildRequires:  pkgconfig(xkbcommon)
BuildRequires:  appstream-glib
BuildRequires:  desktop-file-utils
BuildRequires:  hicolor-icon-theme
BuildRequires:  zstd
Requires:       alien
Requires:       fakeroot
Requires:       rpm
Requires:       rpm-build
Requires:       dpkg
Requires:       tar
Requires:       gzip
Requires:       cpio
Requires:       make
Requires:       xdg-utils
Recommends:     debhelper

%description
Alien GUI is a Rust and Slint graphical frontend for Alien.
Convert packages between RPM, DEB and TGZ formats, inspect package
information and review conversion history.

%prep
%autosetup -a 1
mkdir -p .cargo
cat > .cargo/config.toml <<'EOF'
[source.crates-io]
replace-with = "vendored-sources"
[source.vendored-sources]
directory = "vendor"
EOF

%build
cargo build --release --locked --offline

%install
install -Dpm0755 target/release/alien-gui %{buildroot}%{_bindir}/alien-gui
install -Dpm0644 alien-gui.desktop %{buildroot}%{_datadir}/applications/alien-gui.desktop
install -Dpm0644 alien_gui.metainfo.xml %{buildroot}%{_datadir}/metainfo/alien_gui.metainfo.xml
install -Dpm0644 alien_gui.png %{buildroot}%{_datadir}/icons/hicolor/512x512/apps/alien_gui.png
desktop-file-validate %{buildroot}%{_datadir}/applications/alien-gui.desktop
appstream-util validate-relax --nonet %{buildroot}%{_datadir}/metainfo/alien_gui.metainfo.xml

%files
%license LICENSE
%doc README.md
%{_bindir}/alien-gui
%{_datadir}/applications/alien-gui.desktop
%{_datadir}/metainfo/alien_gui.metainfo.xml
%{_datadir}/icons/hicolor/512x512/apps/alien_gui.png

%changelog
