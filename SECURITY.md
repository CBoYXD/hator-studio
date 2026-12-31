# Security and privacy

Use the latest release. The app communicates directly with a HID device and
can change the functions of physical buttons. Review new profiles and macros
in demo mode, especially key sequences that could trigger system shortcuts.

## Reporting

Use [private vulnerability reporting](https://github.com/CBoYXD/hator-studio/security/advisories/new)
when available. If private reporting is unavailable, contact the
[maintainer](https://github.com/CBoYXD) for a private channel before sharing
sensitive details. Include the release version, platform and brief reproduction
steps using synthetic data.

Keep device paths, dumps, full status reports, key sequences, local profiles
and recovery files private. Remove personal information from screenshots.
The optional `HATOR_TRACE` environment variable prints raw reports to standard
error. Leave it unset for normal use.

## Device access

Run the app as a standard user. On Linux only the separate access installer
needs administrator approval. Its rule matches the wireless receiver and
configuration interface. The application uses a per-user lock, validates
settings, writes changed fields and checks the result. Other vendors' tools
do not honor that lock. Close them before editing.

See [recovery](docs/RECOVERY.md) if a write was interrupted.
