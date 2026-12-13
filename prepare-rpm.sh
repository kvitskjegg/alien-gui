#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
root="$PWD"
version=2.0.0
name="alien_gui-$version"
out="${1:-$root/dist}"
mkdir -p "$out"
out="$(realpath "$out")"
for cmd in cargo tar zstd; do command -v "$cmd" >/dev/null || { echo "Missing: $cmd" >&2; exit 1; }; done
if [[ ! -f Cargo.lock ]]; then cargo generate-lockfile; fi
# Refresh the root package version while retaining existing dependency pins.
cargo build --release
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
cargo vendor --locked "$work/vendor" > "$work/vendor-config.toml"
mkdir "$work/$name"
cp -a Cargo.toml Cargo.lock build.rs src ui alien-gui.desktop alien_gui.metainfo.xml alien_gui.png LICENSE README.md "$work/$name/"
tar -C "$work" -czf "$out/$name.tar.gz" "$name"
tar -C "$work" --zstd -cf "$out/vendor.tar.zst" vendor
cp alien_gui.spec "$out/alien_gui.spec"
printf '\nRPM sources ready in %s\n' "$out"
