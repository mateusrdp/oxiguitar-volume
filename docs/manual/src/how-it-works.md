# Architecture and strategy

The plugin keeps everything about the volume except the mark's sign on the page, which belongs to the score. It works through four of OxiGuitar's plugin hooks: tools on the palette, a window and a Track tab section, an **effect** that follows the score, and the **perform** hook.

## What a beat keeps

Guitar Pro's mark (fade in, fade out or volume swell) says that the beat has a volume move. The plugin's data on the beat says what it is:

```json
{"points": [[0, 0], [0.5, 100], [1, 60]]}
```

each point a place in the beat (0 its start, 1 its end) and the volume there, from 0 to 100. A mark whose curve is its kind's own keeps no data.

## Playing it

The **effect** is a volume pedal on every track, after the amplifiers and equalizers (order 400), like a mixer's fader. OxiGuitar prepares it with the track's marked beats and the times they play. The plugin joins them into one curve over the song, and on the audio thread it scales the track's sound by it. The volume is full between marks, leaves full over the 5 ms before a marked beat and comes back to full over the 5 ms after it. Two marks closer than that join with a straight line. The curve is read once a block, and nothing is allocated while the song plays.

The volume steps evenly in decibels: 100 is full, 50 is 30 dB down, 1 is about 60 dB down, and 0 is silence. That is how OxiGuitar's sound played fades before, and how a volume pedal's taper feels.

OxiGuitar's timeline also flags every note of a beat with a fade mark to fade in or out, for sound plugins that shape a note's level. The **perform** hook takes those flags off the marked notes, so the fade isn't heard twice. A note that slides out keeps its fade out: that one is the slide's.

## Why a plugin

Fades and swells are special cases of a volume pedal, and mostly a production choice. OxiGuitar's core keeps reading, writing and drawing Guitar Pro's marks, so files open and save the same with or without the plugin; the tools, the drawing and the sound live here.
