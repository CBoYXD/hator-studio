#!/usr/bin/env bash
# Package the CLI and windowed application from one locked source tree.
set -euo pipefail
cd "$(dirname "$0")/.."
# shellcheck source=scripts/build-paths.sh
source scripts/build-paths.sh
platform="${1:?Use linux or windows}"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)"
case "$platform" in
    linux) suffix=tar.gz; exe= ;;
    windows) suffix=zip; exe=.exe ;;
    *) echo "Only linux and windows are supported" >&2; exit 2 ;;
esac
target_args=()
build="${CARGO_TARGET_DIR:-target}"
if [[ -n "${HATOR_BUILD_TARGET:-}" ]]; then
    target_args=(--target "$HATOR_BUILD_TARGET")
    build="$build/$HATOR_BUILD_TARGET"
fi
name="hator-studio-$platform-x86_64"
mkdir -p dist
tmp="$(mktemp -d dist/.stage.XXXXXXXX)"
trap 'rm -rf -- "$tmp"' EXIT
stage="$tmp/$name"
mkdir -p "$stage/assets"
cp -R LICENSE NOTICE.md README.md CHANGELOG.md CONTRIBUTING.md SECURITY.md PROTOCOL.md licenses examples docs "$stage/"
cp assets/hator-studio.svg assets/hator-studio.png "$stage/assets/"
cargo build --release --locked "${target_args[@]}"
cp "$build/release/hator$exe" "$stage/"
if [[ "$platform" == windows ]]; then
    cargo build --release --locked "${target_args[@]}" --features windows-gui
    cp "$build/release/hator.exe" "$stage/Hator Studio.exe"
    if command -v bsdtar >/dev/null; then
        bsdtar -a -cf "$tmp/$name.zip" -C "$tmp" "$name"
    else
        # Windows ships the libarchive implementation as tar.exe.
        (cd "$tmp" && /c/Windows/System32/tar.exe -a -cf "$name.zip" "$name")
    fi
else
    cp -R install.sh install-access.sh 70-hator-studio.rules gnome "$stage/"
    chmod 755 "$stage/install.sh" "$stage/install-access.sh" "$stage/hator"
    tar --owner=0 --group=0 --numeric-owner -czf "$tmp/$name.tar.gz" -C "$tmp" "$name"
fi
mv "$tmp/$name.$suffix" "dist/$name.$suffix"
printf 'Packaged Hator Studio %s in dist/%s.%s\n' "$version" "$name" "$suffix"
