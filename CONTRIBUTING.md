# Contributing to Hator Studio

Start with [protocol notes](PROTOCOL.md) and [hardware coverage](docs/FEATURES.md).
Keep changes specific to the model and transport that support them. A matching
product name alone does not identify a receiver protocol.

## Development

Use Rust 1.97, rustfmt and Clippy. Build prerequisites are in the [README](README.md).
Run the following checks from the repository root.

```sh
cargo fmt --all --check
cargo clippy --locked --release --all-targets --all-features -- -D warnings
cargo test --locked --release
cargo run --locked --release -- demo
```

The test suite uses synthetic memory and input events. It exercises the editor,
button assignments, validation, checksums, rollback after simulated disconnects
and conflicting state without requiring a USB device. New hardware controls
should include negative tests and a round trip. Never commit a personal profile
or a raw dump. Report the exact hardware, firmware and connection used in any
manual testing.

## Packaging

From Bash on Linux or Git Bash on Windows, choose the matching platform.

```sh
bash scripts/package.sh linux
bash scripts/smoke.sh linux
```

Replace `linux` with `windows` on a Windows host. The second Windows build uses
the `windows-gui` feature to create a launcher without an attached console.
The CLI executable retains console output. A Linux host with LLVM-MinGW and
the `x86_64-pc-windows-gnullvm` Rust target can also cross-build the ZIP.

```sh
export CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER=x86_64-w64-mingw32-clang
HATOR_BUILD_TARGET=x86_64-pc-windows-gnullvm bash scripts/package.sh windows
```

Use a native Windows runner for the Windows smoke script. All smoke tests
use a temporary profile directory and exercise only offline commands.

When changing dependencies or Rust versions, review the licenses and run
`scripts/notices.sh` with cargo-about 0.9.3 and the release toolchain's
`rust-docs` component. Run `scripts/check-notices.sh` to check that each
normal dependency version appears in the notices for the supported targets.
Review embedded fonts and native components separately. Keep vendor code,
artwork, firmware and product photographs out of the repository and packages.
Regenerate the original illustrations with `assets/render-icons.sh` using
librsvg and ImageMagick. Capture screenshots with `hator demo`.

## Release process

1. Update the version in Cargo.toml and Cargo.lock, CHANGELOG.md and
   `docs/releases/vX.Y.Z.md`. Include current hardware coverage.
2. Check CI on the release commit and inspect the packaged applications.
3. Push the matching annotated tag `vX.Y.Z`. The release workflow verifies
   the tag, runs the same Linux and Windows jobs, checks both archives and
   attaches `SHA256SUMS` alongside the binaries.
4. Download the release in a clean directory and verify both checksums.
   Keep the tag fixed once users can download its assets.

When hosted runners are unavailable, run equivalent local checks, document
the actual build and test environments, and attach the reviewed archives
and checksums together. Label any missing native or hardware coverage.
