// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! OxiGuitar's volume plugin (mateusrdp/oxiguitar#388): a volume pedal on
//! every track, moved by a curve on each beat. Guitar Pro's fade in, fade
//! out and volume swell are special cases of it: the plugin owns their
//! tools and plays them its way, while the marks stay the score's (every
//! format keeps them, and the page draws them).
//!
//! - `editor` is what the user sees: the palette's Fade In, Fade Out and
//!   Volume Swell tools and the window they open, where a mark gets its
//!   curve.
//! - `form` is the window's state and rules; `shape` what a mark keeps,
//!   on its beat, as this plugin's own data.
//! - `curve` joins a track's marks, as the player plays them, into the
//!   volume through the song, and scales the track by it.
//! - `perform` takes the fade flags off the marked notes, so the
//!   instrument doesn't fade them a second time.
//! - `automation` runs the tools as told, for other plugins and the
//!   command line, without a window (mateusrdp/oxiguitar-ai#26).
//! - `section` is the Track tab's section: the window's editor on the
//!   caret's beat.
//! - `ui/volume.slint` draws the window and the section.
//!
//! OxiGuitar knows none of this: it places the tools the manifest
//! declares, shows the plugin's views, carries what the plugin keeps on
//! beats and saves it beside the score, tells the effect its track's
//! marked beats with the times they play, and says where the score is on
//! every call.

use std::sync::Arc;

use oxiguitar_plugin::audio::PrepareEffect;
use oxiguitar_plugin::score::Fade;
use oxiguitar_plugin::{
    Effect, Error, Event, Host, Perform, Performer, PlayedNote, Plugin, Processor, Tool, TrackView,
    Ui, Value,
};

pub mod automation;
pub mod curve;
pub mod editor;
pub mod form;
pub mod perform;
pub mod section;
pub mod shape;

/// The plugin's id, under which it keeps its data on beats.
pub const ID: &str = "oxiguitar.volume";

/// The effect's id in the manifest.
pub const EFFECT: &str = "volume";

/// The Track tab's section's id in the manifest.
pub const SECTION: &str = "volume";

/// The plugin.
#[derive(Debug)]
pub struct VolumePlugin {
    fade_in: editor::MarkTool,
    fade_out: editor::MarkTool,
    swell: editor::MarkTool,
    editor: editor::Editor,
    remove: automation::Remove,
    section: section::Section,
}

impl Plugin for VolumePlugin {
    fn start(host: Host) -> Result<VolumePlugin, Error> {
        let shared = Arc::new(editor::Shared::default());
        let tool = |kind| editor::MarkTool {
            kind,
            host: host.clone(),
            shared: shared.clone(),
        };
        Ok(VolumePlugin {
            fade_in: tool(Fade::In),
            fade_out: tool(Fade::Out),
            swell: tool(Fade::Swell),
            editor: editor::Editor {
                host: host.clone(),
                shared,
            },
            remove: automation::Remove { host: host.clone() },
            section: section::Section::new(host),
        })
    }

    fn effect(&self, id: &str) -> Option<&dyn Effect> {
        (id == EFFECT).then_some(self as &dyn Effect)
    }

    fn tool(&self, id: &str) -> Option<&dyn Tool> {
        match id {
            "fade-in" => Some(&self.fade_in),
            "fade-out" => Some(&self.fade_out),
            "volume-swell" => Some(&self.swell),
            "remove" => Some(&self.remove),
            _ => None,
        }
    }

    /// The section follows the selection and the score.
    fn event(&self, event: &Event) {
        if let Err(e) = self.section.event(event) {
            self.editor
                .host
                .notify(oxiguitar_plugin::Level::Warning, e.to_string());
        }
    }

    fn performer(&self) -> Option<&dyn Performer> {
        Some(self)
    }

    fn ui(&self) -> Option<&dyn Ui> {
        Some(self)
    }
}

/// The window and the section (`ui/volume.slint`).
impl Ui for VolumePlugin {
    fn shown(&self, view: &str, _track: Option<&TrackView>) -> Result<(), Error> {
        match view {
            SECTION => self.section.shown(),
            editor::DIALOG => self
                .editor
                .host
                .set_view(view, editor::properties(&self.editor.shared)),
            _ => Ok(()),
        }
    }

    fn callback(&self, view: &str, callback: &str, args: Vec<Value>) -> Result<(), Error> {
        match (view, callback) {
            (SECTION, _) => self.section.callback(callback, &args),
            (editor::DIALOG, "ok" | "cancel") => {
                self.editor.finish(callback == "ok")?;
                self.editor.host.close_view(view)
            }
            (editor::DIALOG, _) => {
                if self.editor.on(callback, &args) {
                    self.editor
                        .host
                        .set_view(view, editor::properties(&self.editor.shared))
                } else {
                    Ok(())
                }
            }
            _ => Ok(()),
        }
    }

    /// The window closed by the user (its close button, Escape) forgets
    /// the mark, as Cancel does.
    fn closed(&self, view: &str, _accepted: bool) -> Result<(), Error> {
        match view {
            editor::DIALOG => self.editor.finish(false),
            _ => Ok(()),
        }
    }
}

impl Effect for VolumePlugin {
    /// The volume follows the fade marks among `prepare.beats`; without
    /// them the track passes untouched. Every track has the pedal while
    /// the plugin is on.
    fn prepare(&self, prepare: &PrepareEffect) -> Result<Box<dyn Processor>, Error> {
        Ok(Box::new(Volume {
            curve: curve::Curve::of(&prepare.beats, ID),
        }))
    }
}

/// A track through its volume pedal.
struct Volume {
    curve: curve::Curve,
}

impl Processor for Volume {
    /// Told nothing of where the score is: full volume.
    fn process(&mut self, _left: &mut [f32], _right: &mut [f32]) {}

    fn process_at(&mut self, left: &mut [f32], right: &mut [f32], time: f64, step: f64) {
        // The score isn't playing, or the track has no mark: as above.
        if step == 0.0 || self.curve.is_empty() {
            return;
        }
        self.curve.apply(left, right, time, step);
    }
}

impl Performer for VolumePlugin {
    fn perform(&self, track: &Perform) -> Result<Vec<PlayedNote>, Error> {
        Ok(perform::perform(track))
    }
}

oxiguitar_plugin::export_plugin!(VolumePlugin);

#[cfg(test)]
mod tests {
    use oxiguitar_plugin::audio::PlayedBeat;
    use oxiguitar_plugin::audio::PreparedTrack;
    use oxiguitar_plugin::{InstrumentClass, TrackInfo};

    use super::*;

    const MANIFEST: &str = include_str!("../manifest.json");

    #[test]
    fn the_manifest_is_valid_for_the_plugin() {
        let problems = oxiguitar_plugin::check::<VolumePlugin>(MANIFEST, env!("CARGO_PKG_VERSION"));
        assert!(problems.is_empty(), "{}", problems.join("; "));
    }

    fn plugin() -> VolumePlugin {
        VolumePlugin::start(Host::detached()).unwrap()
    }

    /// Prepared with the beats given, as the host prepares an effect that
    /// follows the score.
    fn prepared(beats: Vec<PlayedBeat>) -> PrepareEffect {
        PrepareEffect {
            effect: EFFECT.into(),
            rate: 48_000,
            frames: 512,
            track: PreparedTrack {
                info: TrackInfo {
                    index: 0,
                    name: "Lead".into(),
                    class: InstrumentClass::Fretted,
                },
                program: 29,
                percussion: false,
                tuning: vec![64, 59, 55, 50, 45, 40],
                capo: 0,
                settings: "{}".into(),
            },
            beats,
        }
    }

    /// One fade out, played from 0.25 s to 0.5 s.
    fn marks() -> Vec<PlayedBeat> {
        vec![PlayedBeat {
            start: 0.25,
            end: 0.5,
            staff: 0,
            bar: 0,
            voice: 0,
            beat: 0,
            content: Box::new(oxiguitar_plugin::score::Beat {
                effects: oxiguitar_plugin::score::BeatEffects {
                    fade: Some(Fade::Out),
                    ..Default::default()
                },
                ..Default::default()
            }),
        }]
    }

    /// A second of a steady sound through the plugin, in blocks of 512,
    /// with the score playing or not.
    fn run(p: &mut Box<dyn Processor>, playing: bool) -> Vec<f32> {
        let (mut l, mut r) = (vec![0.5f32; 48_000], vec![0.5f32; 48_000]);
        let step = 1.0 / 48_000.0;
        for (k, (a, b)) in l.chunks_mut(512).zip(r.chunks_mut(512)).enumerate() {
            let time = (k * 512) as f64 * step;
            p.process_at(a, b, time, if playing { step } else { 0.0 });
        }
        assert_eq!(l, r);
        l
    }

    #[test]
    fn the_volume_changes_the_track_only_while_a_mark_s_beat_plays() {
        let volume = plugin();
        let mut p = volume.prepare(&prepared(marks())).unwrap();
        assert_eq!(p.latency(), 0);
        assert!(run(&mut p, false).iter().all(|s| *s == 0.5));
        let l = run(&mut p, true);
        // Full before the mark and through its first half; falling over
        // its second half to silence; full again after the ramp.
        assert!(l[..12_000].iter().all(|s| *s == 0.5));
        assert!(l[12_000..18_000].iter().all(|s| *s == 0.5));
        assert!(l[18_001..24_000].windows(2).all(|w| w[1] <= w[0]));
        assert_eq!(l[24_000], 0.0);
        assert!(l[24_300..].iter().all(|s| *s == 0.5));
        // A track without marks passes untouched.
        let mut none = volume.prepare(&prepared(Vec::new())).unwrap();
        assert!(run(&mut none, true).iter().all(|s| *s == 0.5));
    }

    #[test]
    fn the_tools_and_the_views_are_the_manifest_s() {
        let volume = plugin();
        for id in ["fade-in", "fade-out", "volume-swell", "remove"] {
            assert!(volume.tool(id).is_some(), "{id}");
        }
        assert!(volume.tool("other").is_none());
        assert!(volume.ui().is_some() && volume.performer().is_some());
        assert!(volume.effect(EFFECT).is_some() && volume.effect("wah").is_none());
        // With no score open a tool says so and opens nothing.
        assert_eq!(
            volume.tool("fade-in").unwrap().run(None).unwrap(),
            "No score is open."
        );
    }

    fn component(name: &str) -> oxiguitar_plugin_test::UiComponent {
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("ui/volume.slint");
        let compiled = oxiguitar_plugin_test::compile_ui_file(&file).unwrap();
        compiled
            .components
            .into_iter()
            .find(|c| c.name == name)
            .unwrap()
    }

    /// The file compiles as OxiGuitar compiles it, with every property and
    /// callback the window and the section use.
    #[test]
    fn the_slint_file_has_what_the_views_set_and_hear() {
        let window = component("VolumeWindow");
        let shared = editor::Shared::default();
        for (name, _) in editor::properties(&shared) {
            assert!(window.properties.contains(&name), "{name}");
        }
        for name in [
            "kind-chosen",
            "pressed",
            "dragged",
            "released",
            "ok",
            "cancel",
        ] {
            assert!(window.callbacks.iter().any(|c| c == name), "{name}");
        }
        let section = component("VolumeSection");
        for (name, _) in section::properties(None, 0) {
            assert!(section.properties.contains(&name), "{name}");
        }
        for name in ["kind-chosen", "pressed", "dragged", "released", "remove"] {
            assert!(section.callbacks.iter().any(|c| c == name), "{name}");
        }
    }
}
