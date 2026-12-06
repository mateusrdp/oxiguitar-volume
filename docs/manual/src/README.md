# Volume plugin

This plugin is a volume pedal on every track of a song in OxiGuitar. On any beat you draw how the volume moves, from silent to full, and the track follows it when the song plays. Fade ins, fade outs and volume swells are three ready-made curves of it.

You get three tools on the palette, under Effects, **Fade In**, **Fade Out** and **Volume Swell**, a small window to draw each mark's curve, and a **Volume** section in the Track tab with the same drawing for the beat the caret is on. [How to use it](use-cases.md) walks through it.

## What a volume pedal does

A volume pedal is a pedal you rock with your foot to turn the guitar down and up while you play. Guitarists use it to make notes swell in without the pick's attack (the "violin" sound), to fade a chord away, or to bring a part in slowly. It changes the level of everything the track plays, ringing notes included.

## Volume marks in a score

Guitar Pro writes three volume marks on a beat: **fade in**, **fade out** and **volume swell**. They are part of the score: Guitar Pro files hold them, and OxiGuitar draws them with or without this plugin.

What a mark can't say is exactly how the volume moves. This plugin adds that: each mark can carry its own curve, saved in the song's `.oxg` file beside it, since no score format has a place for it. A mark with no curve of its own, as every file you open has, plays the mark's own curve: that is how the plugin turns Guitar Pro's marks into its own.
