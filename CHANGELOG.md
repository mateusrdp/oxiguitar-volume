# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project
follows [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Security

- **serde_json 1.0.157** (RUSTSEC-2026-0649, RUSTSEC-2026-0650): a JSON value from untrusted input could overflow the stack, and a `RawValue` read from a map skipped validation.
- **serde 1.0.230**: the version we used (serde 1.0.229, with serde_core and serde_derive) was yanked from crates.io.

## [0.1.1] - 2026-12-07

### Added

- **The manifest names the manual** (mateusrdp/oxiguitar-ai#29): its new `manual` key gives the address of this plugin's manual, https://mateusrdp.github.io/oxiguitar-volume/, where OxiGuitar's AI assistant reads how to use the plugin. Older versions of OxiGuitar ignore the key. The SDK is at its tag, `v0.29.0` (plugin interface 3.3), whose manifest check knows the key; the plugin still asks for interface 3.2.

## [0.1.0] - 2026-12-06

### Added

- **The volume plugin** (mateusrdp/oxiguitar#388): a volume pedal on every track, moved by a curve on each beat. The palette's **Fade In**, **Fade Out** and **Volume Swell** open a window to draw the volume across the beat, from silent to full, for the caret's beat or the selected beats, in one Undo step; the Track tab's **Volume** section has the same editor for the caret's beat.
- Played by the plugin: an effect after the amps and equalizers scales the track by the curve, in even steps of decibels, full between marks; the perform hook takes the fade flags off the marked notes so the instrument doesn't fade them a second time.
- Guitar Pro's fade in, fade out and volume swell marks play as curves of their own; the marks stay the score's, so every format keeps them, and drawn curves are kept on the beat in the song's `.oxg` file.
- Automation: the tools run with options (where, curve), and a hidden Remove Volume Marks, for other plugins and the command line.
- Needs OxiGuitar 0.27.1 or later (plugin interface 3.2).
