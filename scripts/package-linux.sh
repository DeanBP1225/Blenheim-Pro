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
cargo build --release -p blenheim-pro --bin BlenheimPro --bin BlenheimProSetup

dist="$root/dist"
rm -rf "$dist/linux-portable" "$dist/linux-installer" "$dist/linux-compat"
mkdir -p "$dist/linux-portable/BlenheimPro/assets/icons" "$dist/linux-installer/BlenheimPro" "$dist/linux-compat/DooglePro"

copy_common() {
  dest=$1
  cp target/release/BlenheimPro "$dest/BlenheimPro"
  cp target/release/BlenheimProSetup "$dest/BlenheimProSetup"
  cp README.md LICENSE "$dest/"
  mkdir -p "$dest/assets/icons"
  cp assets/blenheim.svg "$dest/assets/blenheim.svg"
  cp assets/icons/* "$dest/assets/icons/"
  chmod 755 "$dest/BlenheimPro" "$dest/BlenheimProSetup"
}

copy_common "$dist/linux-portable/BlenheimPro"
: > "$dist/linux-portable/BlenheimPro/portable"

copy_common "$dist/linux-installer/BlenheimPro"
cp scripts/install-linux.sh "$dist/linux-installer/BlenheimPro/install.sh"
chmod 755 "$dist/linux-installer/BlenheimPro/install.sh"

# Compatibility tarball for Doogle Pro 1.0.7/1.0.8 in-app updaters, which look
# for DooglePro-Installer-*-linux-x86_64.tar.gz and DoogleProSetup.
copy_common "$dist/linux-compat/DooglePro"
cp target/release/BlenheimPro "$dist/linux-compat/DooglePro/DooglePro"
cp target/release/BlenheimProSetup "$dist/linux-compat/DooglePro/DoogleProSetup"
cp scripts/install-linux.sh "$dist/linux-compat/DooglePro/install.sh"
chmod 755 "$dist/linux-compat/DooglePro/DooglePro" "$dist/linux-compat/DooglePro/DoogleProSetup" "$dist/linux-compat/DooglePro/install.sh"

portable="$dist/BlenheimPro-${version}-Linux-Portable.tar.gz"
installer="$dist/BlenheimPro-${version}-Linux-Installer.tar.gz"
compat="$dist/DooglePro-Installer-${version}-linux-x86_64.tar.gz"
tar -C "$dist/linux-portable" -czf "$portable" BlenheimPro
tar -C "$dist/linux-installer" -czf "$installer" BlenheimPro
tar -C "$dist/linux-compat" -czf "$compat" DooglePro

(
  cd "$dist"
  sha256sum "BlenheimPro-${version}-Linux-Portable.tar.gz" \
    "BlenheimPro-${version}-Linux-Installer.tar.gz" \
    "DooglePro-Installer-${version}-linux-x86_64.tar.gz" > SHA256SUMS-linux.txt
)
echo "Wrote $portable"
echo "Wrote $installer"
echo "Wrote $compat"
