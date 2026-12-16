//! Official Windows Phone monochrome icons (`WindowsIcons` `appbar.*.svg`),
//! normalized to `76x76` `viewBox` with `fill="currentColor"` so every icon
//! inherits theme foreground, accent, or reverse-video press colors dynamically.
//!
//! Icons are decorative by default (`accessibility_elements_hidden(true)`); use
//! [`labeled_icon`] when an icon stands alone with semantic meaning.

use nsh_core::element::{ImageSrc, Svg};
use nsh_core::prelude::*;

pub use super::icons_catalog::IconName;

/// Default Windows Phone icon size in points.
pub const ICON_SIZE: f32 = 20.0;

impl IconName {
    /// Complete `<svg viewBox="0 0 76 76" fill="currentColor">` markup for this icon.
    pub fn svg_markup(self) -> String {
        format!(
            concat!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="76" height="76" "#,
                r#"viewBox="0 0 76 76" fill="currentColor">{}</svg>"#
            ),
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
        for icon in IconName::ALL {
            assert!(
                names.insert(icon.name()),
                "duplicate icon name: {}",
                icon.name()
            );
            sources.insert(icon.source_file());
            assert!(icon.body().contains("currentColor"));
            assert!(icon.svg_markup().contains(r#"viewBox="0 0 76 76""#));
        }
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
