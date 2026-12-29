//! A comparison against the draft captured at import, never a second XMP parser.
use super::*;
use crate::camera_controls::{Field, label};
use crate::ui::inspector_ui::panel_note;
use gpui_kit::{Div, relative};
use omuse::xmp_preset::Disposition;

const VISIBLE: usize = 3;

#[derive(Clone)]
pub(super) struct Summary {
    changes: Vec<Change>,
    skipped: usize,
    unchanged: usize,
}

#[derive(Clone)]
struct Change {
    label: String,
    amount: String,
    fraction: f64,
}

impl Summary {
    pub(super) fn new(base: &serde_json::Value, plan: &PresetPlan) -> Self {
        let skipped = plan
            .report()
            .rows
            .iter()
            .filter(|row| row.disposition == Disposition::Refused)
            .count();
        let mut changes = Vec::new();
        let mut unchanged = 0;
        for (key, target) in plan.mapped_values() {
            let field = Field {
                path: format!("/{key}"),
                label: label(key),
                value: base[key].clone(),
            };
            let (Some(value), Some(spec)) = (
                field.value.as_f64(),
                EditorView::camera_numeric_spec(&field),
            ) else {
                continue;
            };
            // Native controls store f32, even when a typed draft has more digits.
            let delta = f64::from(target) - f64::from(value as f32);
            if delta == 0. {
                unchanged += 1;
                continue;
            }
            changes.push(Change {
                label: field.label,
                amount: signed_amount(delta, key == "exposure"),
                fraction: delta / (spec.max - spec.min),
            });
        }
        // Stable ties retain the parser's alphabetical native key order.
        changes.sort_by(|a, b| b.fraction.abs().total_cmp(&a.fraction.abs()));
        Self {
            changes,
            skipped,
            unchanged,
        }
    }

    pub(super) fn render(&self, cx: &App) -> Div {
        let theme = cx.omarchy();
        let heading = if !self.changes.is_empty() {
            "Changes from draft at import"
        } else if self.unchanged != 0 {
            "Supported settings already match the draft"
        } else {
            "No supported settings to apply"
        };
        let mut card = div()
            .debug_selector(|| "camera-xmp-summary".into())
            .flex()
            .flex_col()
            .flex_shrink_0()
            .min_w_0()
            .gap_1()
            .p_2()
            .bg(theme.accent.opacity(0.06))
            .child(
                panel_note(heading, cx)
                    .text_color(theme.bright)
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD),
            );
        for (index, change) in self.changes.iter().take(VISIBLE).enumerate() {
            // Each half of the track represents one full native slider range.
            let extent = (change.fraction as f32).clamp(-1., 1.) / 2.;
            let track = div()
                .relative()
                .w_full()
                .h(px(4.))
                .bg(theme.divider())
                .child(
                    div()
                        .absolute()
                        .left(relative(0.5 + extent.min(0.)))
                        .w(relative(extent.abs()))
                        .h_full()
                        .bg(theme.accent)
                        .debug_selector(move || format!("camera-xmp-bar-{index}")),
                )
                .child(
                    div()
                        .absolute()
                        .left(relative(0.5))
                        .w(px(1.))
                        .h_full()
                        .bg(theme.bright),
                );
            let row = div()
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .min_w_0()
                .child(panel_note(change.label.clone(), cx).text_color(theme.foreground))
                .child(panel_note(change.amount.clone(), cx).text_color(theme.bright));
            card = card.child(div().flex().flex_col().child(row).child(track));
        }
        card.child(panel_note(self.counts(), cx))
    }

    fn counts(&self) -> String {
        let mut counts = Vec::new();
        if self.changes.len() > VISIBLE {
            counts.push(format!("{} more in report", self.changes.len() - VISIBLE));
        }
        if self.unchanged != 0 {
            counts.push(format!("{} unchanged", self.unchanged));
        }
        counts.push(format!("{} skipped", self.skipped));
        counts.join(" · ")
    }
}

fn signed_amount(delta: f64, exposure: bool) -> String {
    let sign = if delta < 0. { "−" } else { "+" };
    let unit = if exposure { " EV" } else { "" };
    let magnitude = if delta.abs() < 0.001 {
        "<0.001".to_owned()
    } else {
        format!("{:.3}", delta.abs())
    };
    let number = magnitude.trim_end_matches('0').trim_end_matches('.');
    format!("{sign}{number}{unit}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn compare(base: Settings, attributes: &str) -> Summary {
        let target = TargetIdentity {
            kind: SourceKind::Rendered,
            layer_id: "layer".into(),
            source_id: "photo".into(),
            editor_instance: 1,
            revision: 0,
            working_space: "Srgb".into(),
            processing: "Native16V1".into(),
            tone_mapping: "SmoothV1".into(),
            camera_make: None,
            camera_model: None,
            camera_profile: None,
        };
        let xml = format!(
            r#"<rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"><rdf:Description xmlns:c="http://ns.adobe.com/camera-raw-settings/1.0/" {attributes}/></rdf:RDF>"#
        );
        let plan = omuse::xmp_preset::parse(xml.as_bytes(), target).unwrap();
        let summary = Summary::new(&serde_json::to_value(base).unwrap(), &plan);
        assert_eq!(
            summary.changes.len() + summary.unchanged,
            plan.mapped_count()
        );
        summary
    }

    #[test]
    fn ranks_deltas_by_native_range_and_breaks_ties_by_key() {
        let mut base = Settings::for_new_edit();
        base.exposure = 2.5;
        base.vignette_midpoint = 80.;
        base.clarity = 7.;
        let summary = compare(
            base,
            r#"c:Shadows2012="40" c:Highlights2012="-40" c:Contrast2012="40" c:Exposure2012="0" c:VignetteMidpoint="50" c:Clarity2012="7" c:ProcessVersion="11" c:Temperature="6000""#,
        );
        let rows: Vec<_> = summary
            .changes
            .iter()
            .take(VISIBLE)
            .map(|c| (c.label.as_str(), c.amount.as_str(), c.fraction))
            .collect();
        assert_eq!(
            rows,
            [
                ("Vignette midpoint", "−30", -0.3),
                ("Exposure", "−2.5 EV", -0.25),
                ("Contrast", "+40", 0.2),
            ]
        );
        assert_eq!(
            summary.counts(),
            "2 more in report · 1 unchanged · 1 skipped"
        );
    }

    #[test]
    fn refuses_aliases_and_invalid_values_without_counting_identity() {
        let summary = compare(
            Settings::for_new_edit(),
            r#"c:Exposure="1" c:Exposure2012="-1" c:Vibrance="101" c:Whites2012="NaN" c:Name="Example" c:Saturation="0""#,
        );
        assert!(summary.changes.is_empty());
        assert_eq!(summary.counts(), "1 unchanged · 4 skipped");
    }

    #[test]
    fn shows_the_full_signed_range_and_preserves_tiny_changes() {
        let mut base = Settings::for_new_edit();
        base.exposure = -5.;
        let summary = compare(
            base,
            r#"c:Exposure2012="5" c:Blacks2012="-0.0001" c:VignetteAmount="15" c:Saturation="10.125" c:Vibrance="-25" c:Whites2012="60" c:Clarity2012="-28""#,
        );
        assert_eq!(summary.changes[0].fraction, 1.);
        assert_eq!(summary.changes[0].amount, "+10 EV");
        assert_eq!(summary.changes.last().unwrap().amount, "−<0.001");
        assert_eq!(summary.counts(), "4 more in report · 0 skipped");
    }
}
