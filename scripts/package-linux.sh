#!/bin/sh
# Build the Linux x86_64 portable and installer tarballs.
# Ungoogled Chromium is downloaded on first launch, not bundled.
set -eu
root=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
cd "$root"

version=$(sed -n 's/^version = "\([0-9][0-9.]*\)"/\1/p' Cargo.toml | head -n 1)
if [ -z "$version" ]; then
  echo "Cargo.toml has no version" >&2
  exit 1
fi

cargo test --workspace
cargo build --release -p doogle-pro --bin DooglePro --bin DoogleProSetup

dist="$root/dist"
rm -rf "$dist/linux-portable" "$dist/linux-installer"
mkdir -p "$dist/linux-portable/DooglePro/assets/icons" "$dist/linux-installer/DooglePro"

copy_common() {
  dest=$1
  cp target/release/DooglePro "$dest/DooglePro"
  cp target/release/DoogleProSetup "$dest/DoogleProSetup"
  cp README.md LICENSE "$dest/"
  mkdir -p "$dest/assets/icons"
  cp assets/doogle.svg "$dest/assets/doogle.svg"
  cp assets/icons/* "$dest/assets/icons/"
  chmod 755 "$dest/DooglePro" "$dest/DoogleProSetup"
}

copy_common "$dist/linux-portable/DooglePro"
: > "$dist/linux-portable/DooglePro/portable"

copy_common "$dist/linux-installer/DooglePro"
cp scripts/install-linux.sh "$dist/linux-installer/DooglePro/install.sh"
chmod 755 "$dist/linux-installer/DooglePro/install.sh"

portable="$dist/DooglePro-Portable-${version}-linux-x86_64.tar.gz"
installer="$dist/DooglePro-Installer-${version}-linux-x86_64.tar.gz"
tar -C "$dist/linux-portable" -czf "$portable" DooglePro
tar -C "$dist/linux-installer" -czf "$installer" DooglePro

(
  cd "$dist"
  sha256sum "DooglePro-Portable-${version}-linux-x86_64.tar.gz" \
    "DooglePro-Installer-${version}-linux-x86_64.tar.gz" > SHA256SUMS-linux.txt
)
echo "Wrote $portable"
echo "Wrote $installer"
