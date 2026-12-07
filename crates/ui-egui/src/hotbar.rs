//! The user's toolbar commands, saved in the settings' `hotbar` table and shown by the Mode Bar.
use craft::behavior::DockSide;
use pdfcraft_engine::commands::command;
use serde::{Deserialize, Serialize};

/// The commands the user put on the toolbar, in order.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Hotbar {
    /// The commands the user put on the toolbar, in order.
    pub tools: Vec<String>,
}

impl Hotbar {
    /// Drops tool ids the command registry no longer has, and duplicates.
    pub fn normalize(&mut self) {
        let mut seen = std::collections::HashSet::new();
        self.tools.retain(|id| command(id).is_some() && seen.insert(id.clone()));
    }

    /// Parse and validate a comma-separated list of command identifiers for the hotbar.
    pub fn set_tools(&mut self, value: &str) -> Result<(), String> {
        let tools: Vec<String> = value.split(',').map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned).collect();
        if let Some(id) = tools.iter().find(|id| command(id).is_none()) {
            return Err(format!("Unknown hotbar command: {id}"));
        }
        self.tools = tools;
        self.normalize();
        Ok(())
    }
}

/// Reads a `hotbar` object saved before the toolbar became a dock panel: its tool list (filtered as `normalize`
/// does) and the side it was docked to. Position, size, full-side and placement are dropped. The old physical
/// `"left"` maps to `Start`, as `DockSide`'s own aliases do, so a right-to-left window docks it on the right.
pub(crate) fn migrate_legacy(value: &serde_json::Value) -> (Vec<String>, Option<DockSide>) {
    let mut bar = Hotbar {
        tools: value
            .get("tools")
            .and_then(|tools| tools.as_array())
            .map(|tools| tools.iter().filter_map(|id| id.as_str().map(str::to_owned)).collect())
            .unwrap_or_default(),
    };
    bar.normalize();
    let side = match value.get("dock").and_then(|dock| dock.as_str()) {
        Some("left") => Some(DockSide::Start),
        Some("right") => Some(DockSide::End),
        Some("top") => Some(DockSide::Top),
        Some("bottom") => Some(DockSide::Bottom),
        _ => None,
    };
    (bar.tools, side)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PdfCraftApp;

    /// An old `hotbar` object keeps its tools and the side it was docked to, drops what the dock workspace owns now
    /// (position, size, full-side, placement), and a side the dock has no name for docks nowhere.
    #[test]
    fn hotbar_preferences_round_trip() {
        let old = serde_json::json!({
            "tools": ["comment.freehand_highlight", "comment.ink"],
            "position": [0.0, 0.5], "vertical": true, "button_size": 48.0, "dock": "left", "full_side": true, "placed": true,
        });
        let (tools, side) = migrate_legacy(&old);
        assert_eq!(tools, ["comment.freehand_highlight", "comment.ink"]);
        assert_eq!(side, Some(DockSide::Start));
        assert_eq!(migrate_legacy(&serde_json::json!({ "dock": "top" })).1, Some(DockSide::Top));
        assert_eq!(migrate_legacy(&serde_json::json!({ "dock": "float" })).1, None);

        // The list survives a save and a restore, and nothing but the list is saved.
        let mut bar = Hotbar::default();
        bar.set_tools("comment.freehand_highlight,comment.ink").unwrap();
        let saved = serde_json::to_value(&bar).unwrap();
        assert_eq!(saved, serde_json::json!({ "tools": ["comment.freehand_highlight", "comment.ink"] }));
        let restored: Hotbar = serde_json::from_value(old).unwrap();
        assert_eq!(restored.tools, bar.tools, "an old object with the dropped keys still deserializes");

        // The floating bar's options are gone from the control channel.
        let ctx = egui::Context::default();
        let mut app = PdfCraftApp::for_unit_tests();
        for key in ["hotbar-size", "hotbar-side", "hotbar-full-side"] {
            assert!(app.set_option(&ctx, key, "left").is_err(), "{key} is removed");
        }
        app.set_option(&ctx, "hotbar-tools", "comment.freehand_highlight,comment.ink").unwrap();
        let saved = app.settings_snapshot();
        let mut fresh = PdfCraftApp::for_unit_tests();
        fresh.apply_settings(&saved);
        assert_eq!(fresh.hotbar.tools, app.hotbar.tools);
    }

    /// Ids the registry no longer has, and duplicates, are dropped on restore; an unknown id given to the control
    /// channel is refused and leaves the list as it was.
    #[test]
    fn hotbar_restore_filters_unknown_tools_and_offscreen_positions() {
        let (tools, _) = migrate_legacy(&serde_json::json!({ "tools": ["invalid", "comment.ink", "comment.ink"] }));
        assert_eq!(tools, ["comment.ink"]);

        let mut app = PdfCraftApp::for_unit_tests();
        app.hotbar.set_tools("comment.ink").unwrap();
        assert!(app.set_option(&egui::Context::default(), "hotbar-tools", "does.not.exist").is_err());
        assert_eq!(app.hotbar.tools, ["comment.ink"]);
    }
}
