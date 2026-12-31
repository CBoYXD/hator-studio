#!/usr/bin/env bash
# Compare exact package versions with the notices included in both archives.
set -euo pipefail
cd "$(dirname "$0")/.."
export LC_ALL=C
tmp="$(mktemp -d)"
trap 'rm -rf -- "$tmp"' EXIT
for target in x86_64-unknown-linux-gnu x86_64-pc-windows-msvc x86_64-pc-windows-gnullvm; do
    cargo tree --locked --target "$target" --edges normal --prefix none --format '{p}' |
        awk 'NR > 1 && $2 ~ /^v[0-9]/ { print $1, substr($2, 2) }' > "$tmp/$target"
    test -s "$tmp/$target"
done
sort -u "$tmp"/x86_64-* > "$tmp/needed"
awk '/^  [a-zA-Z0-9_-]+ [0-9][^ ]*$/ { print $1, $2 }' licenses/THIRD_PARTY.txt |
    sort -u > "$tmp/included"
comm -23 "$tmp/needed" "$tmp/included" > "$tmp/missing"
if [[ -s "$tmp/missing" ]]; then
    echo 'Missing dependency notices. Review the licenses and run scripts/notices.sh.' >&2
    cat "$tmp/missing" >&2
    exit 1
fi
printf 'All %s dependency versions have notices.\n' "$(wc -l < "$tmp/needed")"
