#!/usr/bin/env bash
# Refresh with cargo-about 0.9.3 and rust-docs for the release toolchain.
set -euo pipefail
cd "$(dirname "$0")/.."
tmp="$(mktemp)"
trap 'unlink "$tmp"' EXIT
docs="$(rustc --print sysroot)/share/doc/rust"
test -s "$docs/COPYRIGHT-library.html" && test -s "$docs/licenses/Apache-2.0.txt" || {
    echo 'Install rust-docs for the release toolchain first.' >&2
    exit 1
}
cargo-about generate --locked --fail scripts/licenses.hbs -o "$tmp"
sed -e 's/[[:space:]]*$//' "$tmp" | awk 'NF{z=0}{if(NF==0)z++;if(z<=1)print}' | sed '${/^[[:space:]]*$/d;}' > licenses/THIRD_PARTY.txt
mkdir -p licenses/rust
sed -e 's/[[:space:]]*$//' "$docs/COPYRIGHT-library.html" > licenses/rust/COPYRIGHT-library.html
sed -e 's/[[:space:]]*$//' "$docs/licenses/Apache-2.0.txt" > licenses/rust/Apache-2.0.txt
bash scripts/check-notices.sh
