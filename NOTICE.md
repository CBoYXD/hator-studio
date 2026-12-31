# Notices

Hator Studio is an independent project by CBoYXD. It is not affiliated
with, sponsored by or endorsed by HATOR. The [MIT license](LICENSE) covers
the original software, documentation, app icon and mouse illustration.
Third-party materials retain their own terms.

## Names and artwork

Hator Studio is the name of this unofficial tool. HATOR, Pulsar and SyncHUB
are third-party marks. All trademarks belong to their respective owners.
No rights to those marks are granted. The app icon and device illustration
were drawn for this project. The screenshots show the built-in demo.

## Interoperability

The Rust implementation communicates with the receiver through the operating
system's HID interface. The [protocol notes](PROTOCOL.md) describe the report
formats, measurements and limits of the hardware tests.

- [SyncHUB Web](https://hator.io/) 3.2.14 was a reference for device identifiers,
  report layouts, settings and value ranges.
- The [HTM640 manual](https://downloads.hator.com/wp-content/uploads/instructions/hator-mice-manual/HATOR_Pulsar_3_Pro_wireless_HTM640_manual.pdf)
  describes the physical controls and connection modes. Page 2 contains the
  manufacturer's intellectual property notice.
- [pulsar-linux](https://github.com/cjvnjde/pulsar-linux) documents a different
  wired device. Hator Studio implements the wireless receiver protocol.

The distribution contains no vendor logos, product photographs, manuals,
web client code, firmware, installers or manufacturer drivers.

## Third-party software

- [Rust dependency notices](licenses/THIRD_PARTY.txt) were generated with
  cargo-about from the locked crates for Linux and Windows. Some packages
  have multiple licenses.
- The Rust standard library has [its own notices](licenses/rust/COPYRIGHT-library.html)
  and [license terms](licenses/rust/Apache-2.0.txt).
- The Linux build includes the C implementation of [HIDAPI](licenses/HIDAPI-BSD.txt)
  under its BSD license. The Windows build uses the native HID backend.
- The optional LLVM-MinGW cross-build uses the LLVM unwind runtime.
  Its [license](licenses/LLVM.txt) includes the LLVM exceptions.
- The optional GNOME Shell indicator ships as source and runs the CLI as a
  separate process. GNOME Shell itself is provided by the host system.

## Embedded fonts

The font files come from `epaint_default_fonts` 0.31.1. Additional fonts
are read from the user's system at runtime.

| Font | Attribution | Terms |
| --- | --- | --- |
| Hack Regular | Source Foundry Authors, 2018. Includes work from DejaVu and Bitstream Vera. | [Hack notices](licenses/fonts/Hack-Regular.txt) |
| Ubuntu Light | Copyright 2011 Canonical Ltd. | [Ubuntu Font Licence 1.0](licenses/fonts/UFL.txt) |
| Noto Emoji | Copyright 2013 Google Inc. All Rights Reserved. | [SIL Open Font License 1.1](licenses/fonts/OFL.txt) |
| Emoji icon font | Copyright 2014 John Slegers | [MIT](licenses/fonts/emoji-icon-font-mit-license.txt) |
