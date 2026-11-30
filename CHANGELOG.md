# Changelog

## Unreleased — 0.1.0-dev.8

- Faithful colour by default: accents keep the wallpaper seed's own OKLCH hue and chroma (no 0.19
  chroma cap, no forced lift), secondary and tertiary come from the wallpaper's real candidates
  (chroma >= 0.02, same-hue fallback for near-monochrome images), and new graphics roles
  `primaryVivid`, `secondaryVivid`, `tertiaryVivid` and `onPrimaryVivid` reach 3:1 at the seed's hue.

## 0.1.0-dev.7

- The Arch release ships only the native `orient` package. The Python library stays on
  PyPI, because its Pillow parity is pinned below Pillow 13 and Arch now carries 13.

- Add Pillow-compatible RGB preview PNGs and exact RGBA artwork operations for
  native consumers. Expose raw RGBA decoding and fractional crops, then share
  oriented RGB previews and PNG encoding for consistent native output.

- Add themes for Ghostty, WezTerm, niri, Waybar, mako, SwayNC, fuzzel, Helix,
  Zed, Starship, tmux, fish, Zathura, qt5ct/qt6ct, Hyprlock, Dunst, Yazi,
  Lazygit and Cava. Validate dark/light sample renders with format parsers and
  compare standalone/Python exports; document unavailable application parsers.
- Add a standalone installation and template adoption guide, Matugen migration
  notes, and worked niri/Waybar and Hyprland examples. Palette colors and the
  development version are unchanged.

- Add persistent JSON-lines RPC with request IDs for desktop helper processes.

- Expose bounded native decoding as `orient-decoder` for direct Rust consumers.
  Preserve Pillow thumbnail notices and freeze 55 additional normalized frames.

- Match Pillow thumbnail arithmetic and JPEG draft decoding, restoring exact
  native gallery and tested wallpaper palettes.
  Add a fingerprinted JSON interface for native desktop consumers and safe
  decoder subprocess cancellation.

- Move deterministic engine calculations into Rust with abi3 Python bindings.
  Preserve Pillow decoding, Python API, palette colors and template output.
  Source builds now require Rust and maturin.
- Add the standalone Rust `orient` binary with LCMS2 conversion and bounded video
  decoding. The wheel retains `python -m orient` and drops its console script;
  Arch splits the binary and Python library. Pillow remains Python's decoder.

## 0.1.0-dev.5

Add tokenless TestPyPI-first publishing with a protected production approval gate,
installed-wheel checks on Python 3.13/3.14, and the python-orient-colors Arch recipe
with clean-chroot validation. Document CLI/library entry points, palette JSON
format 1, and the 0.x compatibility policy. Palette and engine behavior is unchanged.

## 0.1.0-dev.4

Support Pillow 11 and 12 without forcing library users to one patch version.
Document the independent implementation and its historical integration context.

## 0.1.0-dev.3

Orient-owned source is now MIT-licensed for reuse in other desktops, libraries and
applications. Package metadata and the bundled license agree. Palette generation
and template behavior are unchanged; palette JSON format remains 1.

## 0.1.0-dev.2

Initial standalone Orient preview with image/frame analysis, readable dark/light
palettes, source color families/regions, Matugen-compatible templates and export.
The palette JSON format is1. No desktop or running display server is required.
