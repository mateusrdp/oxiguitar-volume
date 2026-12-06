// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! How the volume moves across a beat. The score has Guitar Pro's mark
//! (fade in, fade out or volume swell), which every format keeps; the
//! curve is this plugin's own, kept on the beat (OxiGuitar carries it with
//! the beat and saves it in the song's `.oxg` file), as
//!
//! ```json
//! {"points": [[0, 0], [0.5, 100], [1, 60]]}
//! ```
//!
//! each point a place in the beat (0 its start, 1 its end) and the volume
//! there, from 0 (silent) to 100 (full). A mark with no curve plays its
//! kind's own ([`Shape::of`]): that is how the plugin converts the marks
//! in a file into its own curves.

use oxiguitar_plugin::score::Fade;
use oxiguitar_plugin::serde_json::{self, Value, json};

/// A beat's curve.
#[derive(Clone, Debug, PartialEq)]
pub struct Shape {
    /// The volume in time order: (place in the beat, 0 to 1; the volume,
    /// 0 to 100). Straight lines between the points; the first and last
    /// hold to the beat's ends.
    pub points: Vec<(f64, f64)>,
}

impl Shape {
    /// A mark's own curve, as OxiGuitar's sound played it before: a fade
    /// in rises from silence over the beat, a fade out falls to silence
    /// over its second half, a swell rises to full in the middle and falls
    /// back.
    pub fn of(kind: Fade) -> Shape {
        let points = match kind {
            Fade::In => vec![(0.0, 0.0), (1.0, 100.0)],
            Fade::Out => vec![(0.0, 100.0), (0.5, 100.0), (1.0, 0.0)],
            Fade::Swell => vec![(0.0, 0.0), (0.5, 100.0), (1.0, 0.0)],
        };
        Shape { points }
    }

    /// The curve kept on a beat; `None` for what isn't one.
    pub fn from_text(text: &str) -> Option<Shape> {
        let value: Value = serde_json::from_str(text).ok()?;
        let mut points: Vec<(f64, f64)> = value
            .get("points")?
            .as_array()?
            .iter()
            .filter_map(|p| {
                let p = p.as_array()?;
                let (at, level) = (p.first()?.as_f64()?, p.get(1)?.as_f64()?);
                (at.is_finite() && level.is_finite() && (0.0..=1.0).contains(&at))
                    .then(|| (at, level.clamp(0.0, 100.0)))
            })
            .collect();
        if points.is_empty() {
            return None;
        }
        points.sort_by(|a, b| a.0.total_cmp(&b.0));
        Some(Shape { points })
    }

    /// The curve as kept on a beat.
    pub fn to_text(&self) -> String {
        let points: Vec<Value> = self.points.iter().map(|&(at, v)| json!([at, v])).collect();
        json!({ "points": points }).to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mark_s_own_curve_fades_in_out_or_swells() {
        assert_eq!(Shape::of(Fade::In).points, [(0.0, 0.0), (1.0, 100.0)]);
        assert_eq!(
            Shape::of(Fade::Out).points,
            [(0.0, 100.0), (0.5, 100.0), (1.0, 0.0)]
        );
        assert_eq!(
            Shape::of(Fade::Swell).points,
            [(0.0, 0.0), (0.5, 100.0), (1.0, 0.0)]
        );
    }

    #[test]
    fn a_kept_curve_is_read_back_in_order_and_in_range() {
        let shape = Shape {
            points: vec![(0.0, 20.0), (0.25, 100.0), (1.0, 40.0)],
        };
        assert_eq!(Shape::from_text(&shape.to_text()), Some(shape));
        let odd = r#"{"points": [[1, 250], [0, -5], [2, 50], ["x", 1], [0.5, 50]], "later": 1}"#;
        assert_eq!(
            Shape::from_text(odd),
            Some(Shape {
                points: vec![(0.0, 0.0), (0.5, 50.0), (1.0, 100.0)]
            })
        );
        for none in [
            "",
            "{}",
            "[1]",
            r#"{"points": []}"#,
            r#"{"points": [[3, 1]]}"#,
        ] {
            assert_eq!(Shape::from_text(none), None, "{none}");
        }
    }
}
