// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! The fades the instrument would play itself (`performs` in the
//! manifest). OxiGuitar's timeline flags every note of a beat with a fade
//! mark to fade in or out (`FADE_IN`, `FADE_OUT`), and a sound plugin that
//! knows those flags shapes each note's level. With this plugin loaded the
//! mark is the volume pedal's (`curve`), so those flags come off the
//! notes, and the fade is heard once, the plugin's way.
//!
//! A note that slides out keeps its `FADE_OUT`: that one is the slide's,
//! not the mark's. Everything else about every note is left as it came.

use std::collections::HashMap;

use oxiguitar_plugin::api::realtime::flags;
use oxiguitar_plugin::score::{Beat, NotePlace, Slide};
use oxiguitar_plugin::{Perform, PlayedNote};

/// Whether the note `played` was played from slides out of it.
fn slides_out(beat: &Beat, played: &PlayedNote) -> bool {
    beat.notes
        .iter()
        .find(|n| match n.place {
            NotePlace::Fretted { string, .. } => string == played.string,
            NotePlace::Pitched(p) => played.string == 0 && p.0 == played.key,
        })
        .is_some_and(|n| {
            n.effects
                .slides
                .iter()
                .any(|s| matches!(s, Slide::OutDown | Slide::OutUp))
        })
}

/// The track's notes without the fade flags of beats with a fade mark.
pub fn perform(track: &Perform) -> Vec<PlayedNote> {
    let faded: HashMap<(u32, u32, u32, u32), &Beat> = track
        .beats
        .iter()
        .filter(|b| b.content.effects.fade.is_some())
        .map(|b| ((b.staff, b.bar, b.voice, b.beat), &*b.content))
        .collect();
    let mut notes = track.notes.clone();
    if faded.is_empty() {
        return notes;
    }
    for n in &mut notes {
        let Some(bar) = track.visits.get(n.visit as usize) else {
            continue;
        };
        let Some(beat) = faded.get(&(n.staff, *bar, n.voice, n.beat)) else {
            continue;
        };
        n.flags &= !flags::FADE_IN;
        if !slides_out(beat, n) {
            n.flags &= !flags::FADE_OUT;
        }
    }
    notes
}

#[cfg(test)]
mod tests {
    use oxiguitar_plugin::api::message::PerformStaff;
    use oxiguitar_plugin::api::realtime::attack;
    use oxiguitar_plugin::score::{BeatKind, Dynamic, Fade, Note};
    use oxiguitar_plugin::{InstrumentClass, PlayedBeat};

    use super::*;

    fn played(beat: u32, string: u8, flags: u16) -> PlayedNote {
        PlayedNote {
            staff: 0,
            voice: 0,
            visit: 1,
            beat,
            string,
            key: 64,
            start: f64::from(beat),
            end: f64::from(beat) + 1.0,
            velocity: 95,
            sound: 0,
            harmonic: 0,
            attack: attack::PICKED,
            flags,
            pitch: Vec::new(),
        }
    }

    /// Beat `at` of bar 3, notes on strings 1 and 2 (the second sliding
    /// out), with a fade mark or none.
    fn beat(at: u32, fade: Option<Fade>) -> PlayedBeat {
        let note = |string| Note {
            place: NotePlace::Fretted { string, fret: 3 },
            tie: false,
            dynamic: Dynamic::MF,
            effects: Default::default(),
            spelling: None,
            plugins: Default::default(),
        };
        let mut sliding = note(2);
        sliding.effects.slides = vec![Slide::OutDown];
        let mut content = Beat {
            kind: BeatKind::Notes,
            notes: vec![note(1), sliding],
            ..Beat::default()
        };
        content.effects.fade = fade;
        PlayedBeat {
            start: f64::from(at),
            end: f64::from(at) + 1.0,
            staff: 0,
            bar: 3,
            voice: 0,
            beat: at,
            content: Box::new(content),
        }
    }

    #[test]
    fn a_fade_mark_s_flags_come_off_and_a_slide_out_keeps_its_own() {
        let both = flags::FADE_IN | flags::FADE_OUT | flags::GHOST;
        let track = Perform {
            track: 0,
            class: InstrumentClass::Fretted,
            // Bar 3 is the second visit.
            visits: vec![0, 3],
            notes: vec![
                played(0, 1, both),
                played(0, 2, both),
                played(1, 1, flags::FADE_OUT),
            ],
            beats: vec![beat(0, Some(Fade::Swell)), beat(1, None)],
            program: 29,
            staves: vec![PerformStaff {
                tuning: vec![64, 59, 55, 50, 45, 40],
                capo: 0,
            }],
            settings: "{}".into(),
        };
        let out = perform(&track);
        assert_eq!(out[0].flags, flags::GHOST);
        assert_eq!(out[1].flags, flags::GHOST | flags::FADE_OUT);
        // No mark: a slide out's fade, say, stays.
        assert_eq!(out[2].flags, flags::FADE_OUT);
        // Without fade marks, the notes come back as they came.
        let plain = Perform {
            beats: vec![beat(0, None)],
            ..track.clone()
        };
        assert_eq!(perform(&plain), plain.notes);
    }
}
