#!/bin/sh
# Install for the active user. Does not enable any background process.
set -eu
cd "$(dirname "$0")"
if [ -f Cargo.toml ]; then
    cargo build --release --locked
    source_bin="${CARGO_TARGET_DIR:-target}/release/hator"
else
    source_bin=./hator
fi
test -x "$source_bin" || { echo "Missing Hator Studio executable" >&2; exit 1; }
bin="$HOME/.local/bin"
data="${XDG_DATA_HOME:-$HOME/.local/share}"
mkdir -p "$bin" "$data/applications"
tmp="$(mktemp "$bin/.hator.XXXXXX")"
trap 'if test -f "$tmp"; then unlink "$tmp"; fi' EXIT
install -m755 "$source_bin" "$tmp"
mv -fT "$tmp" "$bin/hator"
install -Dm644 assets/hator-studio.svg "$data/icons/hicolor/scalable/apps/hator-studio.svg"
install -Dm644 assets/hator-studio.png "$data/icons/hicolor/512x512/apps/hator-studio.png"
doc="$data/doc/hator-studio"
for file in LICENSE NOTICE.md PROTOCOL.md licenses/*.txt licenses/fonts/*.txt licenses/rust/*; do
  install -Dm644 "$file" "$doc/$file"
done
exe=$(printf '%s' "$bin/hator" | sed 's/\\/\\\\\\\\/g; s/["$`]/\\\\&/g; s/%/%%/g')
cat > "$data/applications/hator-studio.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Hator Studio
Comment=Unofficial configurator for the HTM640 mouse
Keywords=mouse;DPI;HTM640;RGB;
Icon=hator-studio
Exec="$exe"
Terminal=false
Categories=Settings;HardwareSettings;
StartupWMClass=hator-studio
DESKTOP
ext="$data/gnome-shell/extensions/hator-studio@cboyxd.github.io"
for file in metadata.json extension.js; do
  install -Dm644 "gnome/$file" "$ext/$file"
done
install -Dm644 LICENSE "$ext/LICENSE"
if command -v desktop-file-validate >/dev/null; then
  desktop-file-validate "$data/applications/hator-studio.desktop"
fi
if command -v update-desktop-database >/dev/null; then
  update-desktop-database "$data/applications"
fi
touch "$data/icons/hicolor"
printf 'Installed %s\n' "$bin/hator"
if ! test -r /etc/udev/rules.d/70-hator-studio.rules; then
    echo 'For receiver access, run ./install-access.sh once in a desktop session.'
fi
