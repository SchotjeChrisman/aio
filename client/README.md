# AIO client

The Flutter client for Linux, Android and macOS, and its component gallery.

- Client: `flutter run -d <device>`. On first start it asks for the runner's address and
  certificate fingerprint, then shows this device's fingerprint to add on the runner
  (`dev/add-device.sh <name> <fingerprint>` for the dev runner).
- Gallery: `flutter run -t lib/gallery/main.dart`.
- NixOS: `nix develop -c flutter run -d linux`.
- Generated files (`*.g.dart`): `protocol/generate.sh`, `tool/generate_tokens.py`,
  `tool/export_glyphs.py`.

Manrope (`assets/fonts/Manrope.ttf`) is under the SIL Open Font License, in
`assets/fonts/OFL.txt`.
