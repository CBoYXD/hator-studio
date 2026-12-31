#!/usr/bin/env bash
# Use only offline commands and an isolated directory on each native runner.
set -euo pipefail
cd "$(dirname "$0")/.."
platform="${1:?Use linux or windows}"
name="hator-studio-$platform-x86_64"
tmp="$(mktemp -d dist/.smoke.XXXXXXXX)"
trap 'rm -rf -- "$tmp"' EXIT
root="$tmp/$name"
mkdir -p "$tmp/home"
case "$platform" in
    linux)
        tar -xzf "dist/$name.tar.gz" -C "$tmp"
        export HOME="$PWD/$tmp/home"
        export XDG_DATA_HOME="$HOME/share" XDG_CONFIG_HOME="$HOME/config"
        "$root/install.sh"
        bin="$HOME/.local/bin/hator"
        desktop-file-validate "$XDG_DATA_HOME/applications/hator-studio.desktop"
        test -s "$XDG_DATA_HOME/icons/hicolor/scalable/apps/hator-studio.svg"
        test -s "$XDG_DATA_HOME/gnome-shell/extensions/hator-studio@cboyxd.github.io/extension.js"
        cmp LICENSE "$XDG_DATA_HOME/gnome-shell/extensions/hator-studio@cboyxd.github.io/LICENSE"
        diff -r licenses "$XDG_DATA_HOME/doc/hator-studio/licenses"
        test -x "$root/install-access.sh"
        test -s "$root/70-hator-studio.rules"
        ;;
    windows)
        /c/Windows/System32/tar.exe -xf "dist/$name.zip" -C "$tmp"
        export LOCALAPPDATA="$(cygpath -aw "$tmp/home")"
        test -s "$root/Hator Studio.exe"
        bin="$root/hator.exe"
        ;;
    *) exit 2 ;;
esac
expected="$(sed -n 's/^version = "\(.*\)"/Hator Studio \1/p' Cargo.toml)"
[[ "$("$bin" --version | tr -d '\r')" == "$expected" ]]
"$bin" --help
"$bin" actions | tr -d '\r' | grep -Fx 'Cycle DPI'
"$bin" macro check "$root/examples/select-and-copy.json"
"$bin" profile check "$root/examples/everyday.json"
"$bin" profile import Everyday "$root/examples/everyday.json"
"$bin" profiles | tr -d '\r' | grep -Fx 'Everyday'
"$bin" profile export Everyday "$tmp/roundtrip.json"
[[ "$("$bin" profile diff "$tmp/roundtrip.json" "$root/examples/everyday.json" | tr -d '\r')" == 'No changes' ]]
expect_error() {
    if "$bin" "$@" > "$tmp/invalid.log" 2>&1; then
        echo "Unexpected success of $*" >&2
        exit 1
    fi
}
expect_error macro check "$tmp/roundtrip.json"
expect_error profile check "$root/examples/select-and-copy.json"
expect_error profile import Original "$tmp/roundtrip.json"
expect_error profile import Everyday "$tmp/roundtrip.json"
expect_error profile export Everyday "$tmp/roundtrip.json"
cmp LICENSE "$root/LICENSE"
cmp NOTICE.md "$root/NOTICE.md"
diff -r licenses "$root/licenses"
cmp assets/hator-studio.png "$root/assets/hator-studio.png"
cmp assets/hator-studio.svg "$root/assets/hator-studio.svg"
test -s "$root/docs/overview.png"
printf 'Verified %s\n' "$name"
