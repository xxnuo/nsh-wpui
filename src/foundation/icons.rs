//! Official Windows Phone monochrome icons (`WindowsIcons` `appbar.*.svg`),
//! normalized with optically centered square `viewBox` and `fill="currentColor"` so
//! every icon inherits theme foreground, accent, or reverse-video press colors dynamically.
//!
//! Icons are decorative by default (`accessibility_elements_hidden(true)`); use
//! [`labeled_icon`] when an icon stands alone with semantic meaning.

use nsh_core::element::{ImageSrc, Svg};
use nsh_core::prelude::*;

pub use super::icons_catalog::IconName;

/// Default Windows Phone icon size in points.
pub const ICON_SIZE: f32 = 20.0;

impl IconName {
    /// Complete `<svg viewBox="..." fill="currentColor">` markup with an
    /// optically centered square `viewBox` for this icon.
    pub fn svg_markup(self) -> String {
        format!(
            concat!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="76" height="76" "#,
                r#"viewBox="{}" fill="currentColor">{}</svg>"#
            ),
            self.view_box(),
            self.body()
        )
    }
}

/// Renders a decorative `20pt` Windows Phone icon inheriting the current text color.
pub fn icon(name: IconName) -> Svg {
    svg(ImageSrc::svg_markup(&name.svg_markup()))
        .size(px(ICON_SIZE))
        .flex_shrink_0()
        .accessibility_elements_hidden(true)
}

/// Renders a standalone semantic icon with an accessibility label.
pub fn labeled_icon(name: IconName, label: impl Into<SharedString>) -> Svg {
    svg(ImageSrc::svg_markup(&name.svg_markup()))
        .size(px(ICON_SIZE))
        .flex_shrink_0()
        .accessible(true)
        .role(AccessibilityRole::Image)
        .label(label.into())
}

/// Runtime catalog helper exposing the full `WindowsIcons` registry to TSX as `WpIcons`.
#[module]
pub struct WpIcons;

#[module]
impl WpIcons {
    /// Returns the total number of built-in Windows Phone icons.
    pub fn count() -> u32 {
        IconName::ALL.len() as u32
    }

    /// Returns the kebab-case names of every built-in Windows Phone icon.
    pub fn all() -> Vec<SharedString> {
        IconName::ALL
            .iter()
            .map(|icon| SharedString::from(icon.name()))
            .collect()
    }

    /// Searches built-in Windows Phone icons matching `query` (case-insensitive)
    /// and returns their kebab-case names.
    pub fn search(query: SharedString) -> Vec<SharedString> {
        IconName::search(&query)
            .into_iter()
            .map(|icon| SharedString::from(icon.name()))
            .collect()
    }
}

/// Registers [`WpIcons`] in the `nsh-wpui` native module registry.
#[allow(dead_code)]
pub(crate) fn register(registry: &mut Registry) {
    registry.module::<WpIcons>();
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn catalog_covers_all_1260_svgs_with_unique_names() {
        let mut names = HashSet::new();
        let mut sources = HashSet::new();
        let mut tightened_count = 0usize;
        for icon in IconName::ALL {
            assert!(
                names.insert(icon.name()),
                "duplicate icon name: {}",
                icon.name()
            );
            sources.insert(icon.source_file());
            assert!(icon.body().contains("currentColor"));
            let vb = icon.view_box();
            assert!(
                icon.svg_markup().contains(&format!(r#"viewBox="{}""#, vb)),
                "svg_markup missing viewBox for {}",
                icon.name()
            );
            let nums: Vec<f32> = vb
                .split_whitespace()
                .map(|part| {
                    part.parse::<f32>().unwrap_or_else(|e| {
                        panic!("invalid float `{part}` in viewBox `{vb}` for {}: {e}", icon.name())
                    })
                })
                .collect();
            assert_eq!(
                nums.len(),
                4,
                "expected 4 floats in viewBox `{vb}` for {}",
                icon.name()
            );
            let (vb_x, vb_y, vb_w, vb_h) = (nums[0], nums[1], nums[2], nums[3]);
            assert!(
                vb_x.is_finite() && vb_y.is_finite() && vb_w.is_finite() && vb_h.is_finite(),
                "non-finite viewBox `{vb}` for {}",
                icon.name()
            );
            assert!(
                (vb_w - vb_h).abs() < 1e-3,
                "non-square viewBox `{vb}` for {}",
                icon.name()
            );
            assert!(
                (38.0..=76.0).contains(&vb_w),
                "viewBox side {vb_w} out of 38.0..=76.0 for {}",
                icon.name()
            );
            let cx = vb_x + vb_w * 0.5;
            let cy = vb_y + vb_h * 0.5;
            assert!(
                (0.0..=76.0).contains(&cx) && (0.0..=76.0).contains(&cy),
                "viewBox `{vb}` center ({cx}, {cy}) outside 0..=76 for {}",
                icon.name()
            );
            assert!(
                vb_x >= -20.0 && vb_y >= -20.0 && vb_x + vb_w <= 96.0 && vb_y + vb_h <= 96.0,
                "viewBox `{vb}` unexpectedly out of bounds for {}",
                icon.name()
            );
            if vb_w < 76.0 {
                tightened_count += 1;
            }
        }
        assert!(
            tightened_count > 1200,
            "expected almost all icons to have tightened optical viewBox (<76), got {tightened_count}"
        );
        assert_eq!(sources.len(), 1260);
        assert_eq!(WpIcons::count() as usize, IconName::ALL.len());
        assert_eq!(WpIcons::all().len(), IconName::ALL.len());
    }

    #[test]
    fn from_name_and_search_resolve_icons() {
        assert_eq!(IconName::from_name("home"), Some(IconName::Home));
        assert_eq!(IconName::from_name("  ARROW-LEFT "), Some(IconName::ArrowLeft));
        assert_eq!(
            IconName::from_name("appbar.battery.3.svg"),
            Some(IconName::Battery)
        );
        assert_eq!(IconName::from_name("does-not-exist"), None);

        let battery_matches = IconName::search("battery");
        assert!(battery_matches.contains(&IconName::Battery));
        assert!(battery_matches.contains(&IconName::BatteryCharging));
        assert!(battery_matches.len() >= 4);

        let ts_matches = WpIcons::search(SharedString::from("camera"));
        assert!(ts_matches.iter().any(|s| s.as_str() == "camera"));
        assert!(IconName::search("xyznonexistenticon").is_empty());
    }
}
