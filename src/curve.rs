// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! The volume through the song: every marked beat of the track as the
//! player plays it (an effect that follows the score is prepared with its
//! track's marked beats and their times), joined into one curve the pedal
//! reads on the audio thread. Between marks the volume is full.
//!
//! Where a mark starts after full volume, the volume moves to the mark's
//! first level over the [`RAMP`] before the beat, so its notes start at that
//! level (a fade in's first note starts silent) and nothing clicks; where a
//! mark ends, it comes back to full over the [`RAMP`] after. Marks closer
//! together than two ramps join with a straight line.

use oxiguitar_plugin::audio::PlayedBeat;

use crate::shape::Shape;

/// The seconds the volume takes to leave or come back to full around a
/// mark: short enough not to be heard as a fade, long enough not to
/// click.
pub const RAMP: f64 = 0.005;

/// The volume's range: from full down to 60 dB below it, then silence, as
/// OxiGuitar's sound played fades before.
pub const FLOOR_DB: f64 = 60.0;

/// The gain of a level (0 to 1): even steps in decibels, as a volume
/// pedal's taper, and silence at 0.
pub fn gain(level: f64) -> f32 {
    if level <= 0.0 {
        0.0
    } else {
        10f64.powf(FLOOR_DB / 20.0 * (level.min(1.0) - 1.0)) as f32
    }
}

/// The volume over the score's time: (seconds, level 0 to 1) points,
/// straight lines between, full before the first and after the last.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Curve {
    points: Vec<(f64, f64)>,
}

impl Curve {
    /// The curve of a track's played beats: those with a fade mark, each
    /// with the curve this plugin kept on it (`plugin` is its id), or its
    /// mark's own. Where two voices' marks play at once, the volume
    /// follows the one that started first.
    pub fn of(beats: &[PlayedBeat], plugin: &str) -> Curve {
        let mut marks: Vec<(f64, f64, Shape)> = beats
            .iter()
            .filter(|b| b.end > b.start)
            .filter_map(|b| {
                let kind = b.content.effects.fade?;
                let kept = b
                    .content
                    .plugins
                    .get(plugin)
                    .and_then(|data| Shape::from_text(data));
                Some((b.start, b.end, kept.unwrap_or_else(|| Shape::of(kind))))
            })
            .collect();
        marks.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut points: Vec<(f64, f64)> = Vec::new();
        let mut run_end: Option<f64> = None;
        for (start, end, shape) in marks {
            let (Some(&(_, first)), Some(&(_, last))) = (shape.points.first(), shape.points.last())
            else {
                continue;
            };
            match run_end {
                Some(e) if start < e - 1e-9 => continue,
                // Far enough apart: full volume between them.
                Some(e) if start - e > 2.0 * RAMP => {
                    points.push((e + RAMP, 1.0));
                    points.push((start - RAMP, 1.0));
                }
                Some(_) => {}
                None => points.push((start - RAMP, 1.0)),
            }
            let level = |v: f64| v / 100.0;
            points.push((start, level(first)));
            points.extend(
                shape
                    .points
                    .iter()
                    .map(|&(place, v)| (start + (end - start) * place, level(v))),
            );
            points.push((end, level(last)));
            run_end = Some(end);
        }
        if let Some(e) = run_end {
            points.push((e + RAMP, 1.0));
        }
        points.dedup();
        Curve { points }
    }

    /// Whether the track has no fade mark at all.
    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }

    /// The level (0 to 1) at `time`.
    pub fn at(&self, time: f64) -> f64 {
        self.level(self.points.partition_point(|p| p.0 <= time), time)
    }

    /// The level at `time`, `next` being the first point after it.
    fn level(&self, next: usize, time: f64) -> f64 {
        let (Some(a), Some(b)) = (
            next.checked_sub(1).and_then(|i| self.points.get(i)),
            self.points.get(next),
        ) else {
            // Before the first point or after the last: full.
            return 1.0;
        };
        if b.0 > a.0 {
            a.1 + (b.1 - a.1) * (time - a.0) / (b.0 - a.0)
        } else {
            a.1
        }
    }

    /// Scales `left` and `right` by the volume, the first frame at `time`
    /// seconds and each next one `step` later. Nothing is allocated, and
    /// the curve is searched once a block: this runs on the audio thread.
    pub fn apply(&self, left: &mut [f32], right: &mut [f32], time: f64, step: f64) {
        let mut next = self.points.partition_point(|p| p.0 <= time);
        for (i, (l, r)) in left.iter_mut().zip(right.iter_mut()).enumerate() {
            let t = time + i as f64 * step;
            while self.points.get(next).is_some_and(|p| p.0 <= t) {
                next += 1;
            }
            let g = gain(self.level(next, t));
            *l *= g;
            *r *= g;
        }
    }
}

#[cfg(test)]
mod tests {
    use oxiguitar_plugin::score::{Beat, Fade};

    use super::*;

    fn beat(start: f64, end: f64, fade: Option<Fade>, data: &[(&str, &str)]) -> PlayedBeat {
        let mut content = Beat {
            plugins: data.iter().map(|&(p, d)| (p.into(), d.into())).collect(),
            ..Beat::default()
        };
        content.effects.fade = fade;
        PlayedBeat {
            start,
            end,
            staff: 0,
            bar: 0,
            voice: 0,
            beat: 0,
            content: Box::new(content),
        }
    }

    fn round(v: f64) -> f64 {
        (v * 1000.0).round() / 1000.0
    }

    #[test]
    fn marks_become_one_curve_and_the_volume_is_full_between_them() {
        let ours = (
            "oxiguitar.volume",
            r#"{"points": [[0.25, 30], [0.75, 80]]}"#,
        );
        let theirs = ("someone.else", r#"{"points": [[0, 100]]}"#);
        let curve = Curve::of(
            &[
                beat(0.0, 1.0, Some(Fade::In), &[]),
                beat(1.0, 2.0, Some(Fade::Out), &[theirs]),
                beat(2.0, 3.0, None, &[]),
                beat(3.0, 4.0, Some(Fade::Swell), &[ours]),
            ],
            "oxiguitar.volume",
        );
        let at = |t: f64| round(curve.at(t));
        // Full before, the ramp down to the fade in's silence ending as
        // its beat starts.
        assert_eq!(at(-1.0), 1.0);
        assert_eq!(at(-RAMP), 1.0);
        assert_eq!(at(0.0), 0.0);
        assert_eq!(at(0.5), 0.5);
        // The fade out joins it at once and falls over its second half.
        assert_eq!(at(1.0), 1.0);
        assert_eq!(at(1.5), 1.0);
        assert_eq!(at(1.75), 0.5);
        assert_eq!(at(2.0), 0.0);
        // Back to full after a ramp, and full until the next mark.
        assert_eq!(at(2.0 + RAMP), 1.0);
        assert_eq!(at(2.5), 1.0);
        // The user's own curve, its ends held to the beat's.
        assert_eq!(at(3.0), 0.3);
        assert_eq!(at(3.2), 0.3);
        assert_eq!(at(3.5), 0.55);
        assert_eq!(at(3.9), 0.8);
        assert_eq!(at(5.0), 1.0);
    }

    #[test]
    fn without_marks_the_volume_is_full_and_overlapping_marks_follow_the_first() {
        let none = Curve::of(&[beat(0.0, 1.0, None, &[])], "oxiguitar.volume");
        assert!(none.is_empty());
        assert_eq!(none.at(0.5), 1.0);
        let two = Curve::of(
            &[
                beat(0.0, 1.0, Some(Fade::In), &[]),
                beat(0.5, 1.0, Some(Fade::Out), &[]),
            ],
            "oxiguitar.volume",
        );
        assert_eq!(round(two.at(0.75)), 0.75);
    }

    #[test]
    fn the_level_is_a_taper_in_decibels_and_the_block_follows_the_curve() {
        assert_eq!(gain(1.0), 1.0);
        assert_eq!(gain(0.0), 0.0);
        // Half way is 30 dB down.
        assert!((20.0 * f64::from(gain(0.5)).log10() + 30.0).abs() < 1e-4);
        let curve = Curve::of(&[beat(0.0, 1.0, Some(Fade::In), &[])], "oxiguitar.volume");
        let (mut l, mut r) = (vec![1.0f32; 11], vec![1.0f32; 11]);
        curve.apply(&mut l, &mut r, 0.0, 0.1);
        assert_eq!(l, r);
        for (i, g) in l.iter().enumerate() {
            assert!((g - gain(i as f64 / 10.0)).abs() < 1e-6, "{i}: {g}");
        }
    }
}
