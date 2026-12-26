# oxiguitar-volume

The volume plugin for [OxiGuitar](https://github.com/mateusrdp/oxiguitar), a free, open-source guitar tablature and score viewer, editor and player for Windows, macOS and Linux. It is a volume pedal on every track, moved by a curve you draw on each beat; Guitar Pro's fade in, fade out and volume swell are three ready-made curves of it (mateusrdp/oxiguitar#388).

In plain words: a volume pedal turns the whole track down and up as you rock it. This plugin writes Guitar Pro's fade and swell marks, lets you draw how the volume moves across a beat, from silent to full, and plays it. The [manual](https://mateusrdp.github.io/oxiguitar-volume/) shows how.

- Plugin file `volume.oxp`, id `oxiguitar.volume`, shown as **Volume**.
- **Three tools on the palette**, under Effects: **Fade In**, **Fade Out** and **Volume Swell**. Each opens the **Volume window** for the caret's beat or the selected beats: the mark (Off, Fade in, Fade out, Volume swell) and the volume across the beat as a curve whose points you drag, as the wah-wah plugin's editor has it. On a beat without a mark the window opens on the mark you clicked, so OK adds it. One step for Undo.
- **The Track tab's Volume section**: the same editor on the caret's beat, written at once, and a button that takes the mark off.
- **Played by the plugin**: an effect after the amps and equalizers scales the whole track by the curve (even steps in decibels, as a pedal's taper; full between marks, with 5 ms either side so nothing clicks), and the perform hook takes the fade flags off the marked notes so the instrument doesn't fade them again.
- **Guitar Pro's marks converted**: a mark without a curve of its own plays its kind's: a fade in rises from silence over the beat, a fade out falls to silence over its second half, a swell rises to full in the middle and falls back. The marks stay the score's, so every format keeps them; your curves go in the song's `.oxg` file.
- Automation: the tools take options (where, curve) for other plugins and the command line; a hidden Remove Volume Marks takes marks off.

Needs OxiGuitar 1.0 or later.

## Install

The [manual's install page](https://mateusrdp.github.io/oxiguitar-volume/install.html) says how to install it on each system. On macOS, Homebrew installs it too, from [our tap](https://github.com/mateusrdp/homebrew-oxiguitar): `brew install --cask oxiguitar-volume`.

## Building

```sh
./build-oxp.sh
```

makes `dist/volume-VERSION-SYSTEM-ARCH.oxp` for the system it runs on. Copy it into OxiGuitar's plugins folder (the manual's Installing page).

## Testing

Every test, with one command (`--corpus DIR` adds your own files):

```sh
python3 scripts/test-all.py
```

## Licence

GPL-3.0-or-later. See LICENSE.
Contributions are welcome under the same terms; see
[CONTRIBUTING.md](CONTRIBUTING.md).
