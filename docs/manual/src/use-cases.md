# How to use it

## Fade a beat in or out

1. Put the caret on the beat, or select the beats.
2. Click **Fade In**, **Fade Out** or **Volume Swell** on the palette, under Effects. The Volume window opens on that mark's curve.
3. Drag the curve's points: the beat goes across, the volume up the side, from 0 (silent) to 100 % (full). The two points in the middle move together: the volume holds between them.
4. Click **OK**. The mark appears on the beat, and the track follows your curve when the song plays.

Undo takes the whole change back in one step. A beat that already has a mark opens the window on it; choose **Off** to take it away.

## The Track tab

The **Volume** section of the Track tab shows the same drawing for the beat the caret is on. Pick a mark, or drag a point and let go, and it is written at once; the red button takes the mark off.

![The Volume section of the Track tab: a mark to pick, the red button that removes it, and the drawing of the volume over the beat](images/volume-section.png)

## How the marks sound

- **Fade in**: the track rises from silence to full over the beat, so its notes come in without their attack.
- **Fade out**: full for the first half of the beat, then down to silence at its end.
- **Volume swell**: up from silence to full in the middle of the beat, then back down.

The volume steps evenly in decibels, as a volume pedal's taper does: half way up is 30 dB down, and the bottom is silence. Between marks the track plays at full volume. The volume leaves full in the last 5 ms before a marked beat (so a fade in's notes start silent) and comes back to full 5 ms after it, so nothing clicks.

The pedal moves the whole track, as a real one would: a note that rings into a faded beat fades with it.

## Files from elsewhere

A Guitar Pro file's fade ins, fade outs and volume swells play with their own curves above. When you save the song in any format, the mark goes with it; your own curves stay in the `.oxg` file beside it.

## Without a window

Other plugins (such as the AI assistant) and OxiGuitar's command line can run the tools with options. For example, `{"where": {"track": "Lead", "bars": [3, 4]}, "curve": [[0, 100], [100, 40]]}` on Fade Out puts a fade from full to 40 % on every beat of bars 3 and 4 of the track called Lead. A hidden tool, Remove Volume Marks, takes the marks off.
