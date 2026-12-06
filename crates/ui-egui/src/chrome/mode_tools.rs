//! 自用 fork: the Mode Bar's custom tools — the user's picked commands as chips between the view
//! rail and the search. The gear's drawer lists the catalogue's ready tools; a row dragged onto the
//! bar adds it, a chip dragged within the bar reorders it, and a chip dragged out of the bar
//! (or onto the open drawer) removes it. Empty until the user adds the first tool.

use std::sync::Arc;

use craft::behavior::IconId;
use craft::keymap::CommandRef;
use craft::ui::buttons::IconButton;
use craft::ui::contract::{DragPreview, DropMark, DropTarget, DropZone, Props as _, Show as _};
use craft::ui::rails::{DrawerGroup, DrawerKind, DropAt, RailTool, SlotId, ToolDrag, ToolSlot, ToolbarDrawer, ToolbarEdit};
use craft::ui::runtime::drag;
use craft::ui::runtime::env::Env;
use egui::{Id, Pos2, Rect};
use pdfcraft_engine::catalog::{Availability, TOOL_GROUPS};
use pdfcraft_engine::commands;
use serde::{Deserialize, Serialize};

use crate::{PdfCraftApp, i18n};

/// The one-tool-per-slot id of the `i`-th chip: the slots mirror the tools' order.
const fn slot_of(index: usize) -> SlotId {
    index as SlotId
}

/// The state of the Mode Bar's custom tools: the tools the user put there, in order, plus the
/// transient drag bookkeeping, which passes of one frame and frames alike must both see.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct ModeTools {
    /// The command identifiers, each a registry command.
    pub(crate) tools: Vec<String>,
    /// A chip's press, waiting to grow into a drag.
    #[serde(skip)]
    pub(crate) press: Option<Press>,
    /// What a drag session the bar saw is doing, to tell a drop from a drag-out.
    #[serde(skip)]
    pub(crate) watch: Watch,
}

impl ModeTools {
    /// Drops ids the command registry no longer has, and duplicates.
    pub(crate) fn normalize(&mut self) {
        let mut seen = std::collections::HashSet::new();
        self.tools.retain(|id| commands::command(id).is_some() && seen.insert(id.clone()));
    }
}

/// A chip's press, waiting to grow into a drag.
#[derive(Clone, Copy, Debug)]
struct Press {
    /// The chip's index.
    chip: usize,
    /// Where the press began.
    start: Pos2,
}

/// What a drag session the bar saw is doing, to tell a drop from a drag-out.
#[derive(Clone, Debug, Default)]
struct Watch {
    /// The payload of the session the last pass saw, with the pointer's place.
    last: Option<(ToolDrag, Option<Pos2>)>,
    /// A target took this session's drop (the bar, or the open drawer) — no removal then.
    dropped: bool,
}

/// The drawer's groups: every catalogue group's ready tools.
fn catalog_groups() -> Vec<DrawerGroup<String>> {
    TOOL_GROUPS
        .iter()
        .filter_map(|group| {
            let tools: Vec<RailTool<String>> = group
                .sections
                .iter()
                .flat_map(|section| section.items.iter())
                .filter(|item| item.availability == Availability::Ready && commands::command(item.command).is_some())
                .map(|item| RailTool::new(item.command.to_owned(), CommandRef::new(item.command)))
                .collect();
            (!tools.is_empty()).then(|| DrawerGroup::new(i18n::t(group.label).to_owned(), tools))
        })
        .collect()
}

/// The bar's slots: one tool per slot, so a slot's index is its tool's place.
fn slots_of(tools: &[String]) -> Vec<ToolSlot<String>> {
    tools.iter().enumerate().map(|(i, id)| ToolSlot::new(slot_of(i), vec![RailTool::new(id.clone(), CommandRef::new(id))])).collect()
}

/// Puts `id` before the tool at `before`, first taking the occurrence at `from` (a chip's own
/// reorder) or the list's other occurrence of `id` (an add of a tool already on the bar) away.
fn place_tool(tools: &mut Vec<String>, id: &str, from: Option<usize>, mut before: usize) {
    let taken = match from {
        Some(i) if i < tools.len() => {
            tools.remove(i);
            Some(i)
        }
        _ => tools.iter().position(|tool| tool == id).inspect(|&i| {
            tools.remove(i);
        }),
    };
    if taken.is_some_and(|i| before > i) {
        before -= 1;
    }
    tools.insert(before.min(tools.len()), id.to_owned());
}

/// Where a drop at `at` lands: before the tool at `before`.
fn before_index(chips: &[Rect], at: Pos2) -> usize {
    chips.iter().position(|rect| rect.center().x > at.x).unwrap_or(chips.len())
}

/// Applies one edit the drawer reported to the tools' order.
fn apply_drawer_edit(tools: &mut Vec<String>, edit: &ToolbarEdit<String>) {
    let at_place = |at: &DropAt| match at {
        DropAt::NewSlot { before, .. } => *before,
        DropAt::Slot { slot, index, .. } => *slot as usize + *index,
        &_ => usize::MAX,
    };
    match edit {
        ToolbarEdit::Add { tool, at, .. } => place_tool(tools, &tool.id, None, at_place(at)),
        ToolbarEdit::Remove { tool, .. } => tools.retain(|id| id != tool),
        ToolbarEdit::Move { tool, at, .. } => place_tool(tools, tool, None, at_place(at)),
        ToolbarEdit::RemoveFrom { slot, .. } => {
            let at = *slot as usize;
            if at < tools.len() {
                tools.remove(at);
            }
        }
        ToolbarEdit::MoveFrom { slot, index: _, at, .. } => {
            let from = *slot as usize;
            if from < tools.len() {
                let id = tools[from].clone();
                place_tool(tools, &id, Some(from), at_place(at));
            }
        }
        ToolbarEdit::Reset => tools.clear(),
        &_ => {}
    }
}

/// The chips row as a drop target: a drop left of a chip's middle inserts before it, else after the
/// last chip. The drop reports that place; the mark is the insertion line the ghost layer paints.
struct BarDrop {
    zone: Rect,
    chips: Vec<Rect>,
}

impl DropTarget<ToolDrag> for BarDrop {
    type Drop = usize;

    fn accept(&self, _: &ToolDrag, at: Pos2, _: craft::behavior::DropOperation) -> Option<usize> {
        Some(before_index(&self.chips, at))
    }

    fn mark(&self, before: &usize) -> DropMark {
        let x = match self.chips.get(*before) {
            Some(rect) => rect.left(),
            None => self.chips.last().map_or(self.zone.right(), |rect| rect.right()),
        };
        DropMark::line(egui::pos2(x, self.zone.top()), egui::pos2(x, self.zone.bottom()))
    }
}

/// The custom tools between the view rail cluster and the command search.
pub(crate) fn cluster(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    app.mode_tools.normalize();
    let ctx = ui.ctx().clone();
    let active = drag::active::<ToolDrag>(&ctx);
    let mut watch = std::mem::take(&mut app.mode_tools.watch);
    if let Some(payload) = active.as_deref() {
        watch.last = Some((*payload, ui.input(|i| i.pointer.interact_pos())));
        watch.dropped = false;
    }

    // The chips. A drag the bar started suppresses the chip's own click: its press became the drag.
    let mut chips: Vec<Rect> = Vec::new();
    for id in app.mode_tools.tools.clone().into_iter() {
        let out = IconButton::new(IconId::new(chip_icon(&id))).label(i18n::t(chip_label(&id)).to_string()).show(ui);
        chips.push(out.response.rect);
        if out.clicked() && active.is_none() {
            app.execute(ui.ctx(), &id);
        }
    }
    // The gear — renders after the chips so the bar's drop zone can extend right up to its left edge,
    // with no visual gap when the chip row is empty.
    let gear = IconButton::new(IconId::new("settings")).label(i18n::t("Custom tools").to_string()).show(ui);
    // The drop zone: the full chip row, or when empty the space up to the gear's left edge.
    let zone = match (chips.first(), chips.last()) {
        (Some(first), Some(last)) => Rect::from_min_max(egui::pos2(first.left(), first.top()), egui::pos2(last.right(), last.bottom())),
        _ => Rect::from_min_max(
            egui::pos2(gear.response.rect.left() - 26.0, gear.response.rect.top()),
            egui::pos2(gear.response.rect.left(), gear.response.rect.bottom()),
        ),
    };

    // A chip's drag: the chip senses no drag (an IconButton), so the bar watches its press and starts
    // the framework's drag session past the slop, which keeps the drawer's rows interoperable.
    // The press lives in app state: the cluster runs in several passes per frame, and app state is
    // the only store every one of them sees.
    let mut press = app.mode_tools.press;
    let down = ui.input(|i| i.pointer.primary_down());
    let pos = ui.input(|i| i.pointer.interact_pos());
    if !down || active.is_some() {
        if !down {
            press = None;
        }
    } else {
        if press.is_none()
            && let Some(at) = pos
            && let Some(chip) = chips.iter().position(|rect| rect.contains(at))
        {
            press = Some(Press { chip, start: at });
        }
        if let Some(pressed) = press
            && let Some(at) = pos
            && at.distance(pressed.start) > 8.0
            && let Some(id) = app.mode_tools.tools.get(pressed.chip)
        {
            let env = Env::of(ui);
            let source = Id::new(("mode-tools-chip", pressed.chip));
            let payload = ToolDrag::rail(slot_of(pressed.chip), 0);
            drag::start(&ctx, source, &env.view(), Arc::new(payload), None, DragPreview::Badge(i18n::t(chip_label(id)).to_string().into()));
            press = None;
        }
    }
    app.mode_tools.press = press;

    // The bar takes the drop: between two chips (a reorder from a chip, an add from the drawer).
    let tools = app.mode_tools.tools.clone();
    if let Some(before) =
        drag::zone_target::<ToolDrag, _>(ui, ui.scope_id().with(ZONE), DropZone::new(ui.layer_id(), zone), &BarDrop { zone, chips: chips.clone() })
        && let Some(payload) = active.as_deref()
    {
        match *payload {
            ToolDrag::Rail { slot, .. } => {
                place_tool(&mut app.mode_tools.tools, &tools[slot as usize], Some(slot as usize), before);
            }
            ToolDrag::Drawer { group, index, .. } => {
                if let Some(tool) = catalog_groups().get(group).and_then(|group| group.tools.get(index)) {
                    place_tool(&mut app.mode_tools.tools, &tool.id, None, before);
                }
            }
            _ => {}
        }
        app.mode_tools.normalize();
        watch.dropped = true;
    }

    // The gear was already rendered above; handle its open state and drawer here.
    let mut open: bool = ui.memory(|m| m.data.get_temp(ui.scope_id().with(DRAWER_OPEN))).unwrap_or(false);
    if gear.clicked() {
        open = !open;
    }
    if open {
        let groups = catalog_groups();
        let slots = slots_of(&tools);
        let drawer = ToolbarDrawer::new(gear.response.rect, &groups, &slots, None)
            .kind(DrawerKind::Searchable)
            // A tool the bar holds stays draggable in its group, so it can also be reordered by a drop on the bar.
            .grouped_tools_drag()
            .opened_by(&gear.response);
        let out = drawer.show(ui);
        if !out.edits.is_empty() {
            let had_remove = out.edits.iter().any(|edit| {
                matches!(edit, ToolbarEdit::RemoveFrom { .. } | ToolbarEdit::Remove { .. } | ToolbarEdit::Reset)
            });
            for edit in &out.edits {
                apply_drawer_edit(&mut app.mode_tools.tools, edit);
            }
            app.mode_tools.normalize();
            if had_remove {
                watch.dropped = true;
            }
        }
        if let Some(id) = out.select {
            app.execute(ui.ctx(), &id);
        }
        if out.closed {
            open = false;
        }
    }
    ui.memory_mut(|m| m.data.insert_temp(ui.scope_id().with(DRAWER_OPEN), open));

    // A session that ended without a target taking its drop removes the chip it carried out of the bar.
    if active.is_none()
        && let Some((ToolDrag::Rail { slot, .. }, pos)) = watch.last.take()
        && !watch.dropped
        && pos.is_none_or(|p| !zone.contains(p))
        && (slot as usize) < app.mode_tools.tools.len()
    {
        app.mode_tools.tools.remove(slot as usize);
        app.mode_tools.normalize();
    }
    app.mode_tools.watch = watch;
}

/// The label of a catalogue tool, for its chip; `Custom tool` for anything else.
fn chip_label(id: &str) -> &'static str {
    catalog_of(id).map_or("Custom tool", |(label, _)| label)
}

/// The icon of a catalogue tool, for its chip.
fn chip_icon(id: &str) -> &'static str {
    catalog_of(id).map_or("circle-help", |(_, icon)| icon)
}

/// The catalogue entry of a command id.
fn catalog_of(id: &str) -> Option<(&'static str, &'static str)> {
    TOOL_GROUPS
        .iter()
        .flat_map(|group| group.sections)
        .flat_map(|section| section.items)
        .find(|item| item.command == id && item.availability == Availability::Ready)
        .map(|item| (item.label, item.icon))
}

const PRESS: &str = "mode-tools-press";
const DRAWER_OPEN: &str = "mode-tools-drawer-open";
const ZONE: &str = "mode-tools-zone";

#[cfg(test)]
mod tests {
    use super::*;

    /// Ids the registry no longer has, and duplicates, are dropped on restore; the list survives a
    /// save and a restore as settings' `hotbar.mode_tools`.
    #[test]
    fn mode_tools_round_trip_and_normalize() {
        let mut tools = ModeTools { tools: vec!["comment.ink".into(), "does.not.exist".into(), "comment.ink".into()], ..ModeTools::default() };
        tools.normalize();
        assert_eq!(tools.tools, ["comment.ink"]);

        let mut app = PdfCraftApp::for_unit_tests();
        app.mode_tools.tools = vec!["comment.ink".into()];
        let saved = app.settings_snapshot();
        let mut fresh = PdfCraftApp::for_unit_tests();
        fresh.apply_settings(&saved);
        assert_eq!(fresh.mode_tools.tools, ["comment.ink"]);
    }

    /// A reorder takes the chip from its place and puts it before the place it was dropped at,
    /// counting past the removal; an add replaces a duplicate instead of doubling it.
    #[test]
    fn place_tool_moves_and_dedupes() {
        let mut tools = vec!["a".to_owned(), "b".to_owned(), "c".to_owned()];
        place_tool(&mut tools, "a", Some(0), 2);
        assert_eq!(tools, ["b", "a", "c"]);
        place_tool(&mut tools, "c", None, 1);
        assert_eq!(tools, ["c", "b", "a"]);
        place_tool(&mut tools, "x", None, 1);
        assert_eq!(tools, ["c", "x", "b", "a"]);
        place_tool(&mut tools, "x", None, 3);
        assert_eq!(tools, ["c", "b", "a", "x"]);
    }
}
