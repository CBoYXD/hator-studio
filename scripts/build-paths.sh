#!/usr/bin/env bash
# Keep local checkout and Cargo paths out of the compiler's source locations.
# An existing toolchain override takes precedence.
if [[ -z "${RUSTFLAGS:-}${CARGO_ENCODED_RUSTFLAGS:-}" ]]; then
    native_path() {
        if command -v cygpath >/dev/null; then
            cygpath -aw "$1"
        else
            printf '%s' "$1"
        fi
    }
    flags=(
        "--remap-path-prefix=$(native_path "$HOME")=/build"
        "--remap-path-prefix=$(rustc --print sysroot)=/rust"
        "--remap-path-prefix=$(native_path "${CARGO_HOME:-$HOME/.cargo}")=/cargo"
        "--remap-path-prefix=$(native_path "${CARGO_TARGET_DIR:-$PWD/target}")=/target"
        "--remap-path-prefix=$(native_path "$PWD")=/hator-studio"
    )
    CARGO_ENCODED_RUSTFLAGS="$(IFS=$'\037'; printf '%s' "${flags[*]}")"
    export CARGO_ENCODED_RUSTFLAGS
fi
