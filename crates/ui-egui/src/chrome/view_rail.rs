//! The view rail: the view controls in the mode bar (page stepping, the quick tools, zoom,
//! fit, rotation and quick actions) for the active document.
//! 自用 fork: 精简为固定簇并入 Mode Bar（打印按钮之后、命令搜索之前）。

use craft::behavior::IconId;
use craft::behavior::kurbo::Size;
use craft::theme::TypeRole;
use craft::ui::buttons::{IconButton, ToggleButton};
use craft::ui::contract::{Bind, Props as _, Show as _};
use craft::ui::display::Text;
use craft::ui::runtime::env::Env;
use craft::ui::runtime::focus;
use craft::ui::text::{TextField, ZoomField, ZoomScale};
use egui::Ui;

use crate::{PdfCraftApp, QuickTool};

/// The rail cluster inside the mode bar: page stepping, the quick tools, zoom, fit, rotation
/// and the quick actions, between the document buttons and the command search.
pub(crate) fn mode_bar_cluster(app: &mut PdfCraftApp, ui: &mut Ui) {
    let quick = app.quick_tool;
    let Some((index, id)) = app.active_ids() else { return };
    let Some(doc) = app.session.get(id) else { return };
    let page_count = doc.info.pages.len();
    let labels: Vec<String> = doc.info.pages.iter().map(|p| p.label.clone()).collect();
    let Some(view) = app.views.get_mut(index) else { return };
    let current = view.current();
    let Some(page) = doc.info.pages.get(current) else { return };
    let page_size = Size::new(f64::from(page.width.max(1.0)), f64::from(page.height.max(1.0)));

    let env = Env::of(ui);
    let height = env.tokens.size.control.md;
    let field_w = 64.0;

    // 页码组：上一页、下一页、页码输入框 + 位置文字
    IconButton::command(IconId::new("chevron_up"), "view.previous_page").show(ui);
    IconButton::command(IconId::new("chevron_down"), "view.next_page").show(ui);
    ui.add_space(2.0);
    page_number_group(ui, view, &labels, page_count, current, height, field_w);
    ui.add_space(4.0);

    // 快速工具：select / hand，选中者高亮
    ToggleButton::command("view.select_tool").icon(IconId::new("mouse_pointer_2")).selected(quick == QuickTool::Select).icon_only().show(ui);
    ToggleButton::command("view.hand_tool").icon(IconId::new("hand")).selected(quick == QuickTool::Hand).icon_only().show(ui);
    ui.add_space(4.0);

    // 缩放组：放大、缩小、缩放输入框
    IconButton::command(IconId::new("zoom_in"), "view.zoom.in").show(ui);
    IconButton::command(IconId::new("zoom_out"), "view.zoom.out").show(ui);
    ui.add_space(2.0);
    zoom_group(ui, view, page_size, height, field_w);
    ui.add_space(4.0);

    // 适应切换 + 三个快捷操作
    IconButton::command(IconId::new("maximize_2"), "view.fit_toggle").label(crate::commands::control_label("view.fit_toggle")).show(ui);
    // 自用 fork: 单页/双页视图切换 — 标签显示当前状态，单击切换（默认单页）。
    let two_up = view.view.display == crate::canvas::PageDisplay::TwoUp;
    let layout = IconButton::new(IconId::new("columns-2"))
        .label(crate::i18n::t(if two_up { "Two-page view" } else { "Single page" }).to_string())
        .show(ui);
    if layout.clicked() {
        view.view.display = if two_up { crate::canvas::PageDisplay::Single } else { crate::canvas::PageDisplay::TwoUp };
        let page = view.current();
        view.view.go_to(page);
    }
    IconButton::command(IconId::new("rotate_cw"), "page.rotate").show(ui);
    IconButton::command(IconId::new("highlighter"), "comment.highlight").show(ui);
    IconButton::command(IconId::new("trash-2"), "page.delete").show(ui);
}

fn page_number_group(ui: &mut Ui, view: &mut crate::DocView, labels: &[String], page_count: usize, current: usize, height: f32, field_w: f32) {
    let reselect = std::mem::take(&mut view.page_input_reselect);
    let input_id = view.page_input_id();
    let field_size = egui::vec2(field_w, height);
    let (field_rect, _) = ui.allocate_exact_size(field_size, egui::Sense::hover());
    let edit = TextField::new("Current page", Bind::bound(&mut view.page_input))
        .id(input_id)
        .mono()
        .centred()
        .select_on_focus()
        .select_all(reselect)
        .submits()
        .show_at(ui, field_rect);
    if !edit.events.is_empty() {
        view.page_input_draft = true;
    }
    if edit.submitted {
        let typed = view.page_input.clone();
        view.go_to_typed(&typed, labels);
        view.page_input_draft = false;
    }
    if edit.escaped {
        view.page_input_draft = false;
    }
    if !(view.page_input_draft && focus::is_focused(ui.ctx(), edit.response.id)) {
        view.page_input_draft = false;
        view.page_input = view.current_page_label(labels.get(view.current()).map(String::as_str));
    }

    let label = labels.get(current).map_or("", String::as_str);
    let shown = if current < page_count { current + 1 } else { page_count };
    let of = crate::i18n::fmt(crate::i18n::t("Page {p} of {n}"), &[("p", &shown.to_string()), ("n", &page_count.to_string())]);
    let position = super::page_position(current, page_count, label);
    ui.add_space(egui::Vec2::new(4.0, 0.0).x);
    // 自用 fork: 需求 4 — position 字号和 ZoomField 保持一致
    Text::new(position).role(TypeRole::Caption).tooltip(of).show(ui);
}

fn zoom_group(ui: &mut Ui, view: &mut crate::DocView, page_size: Size, height: f32, field_w: f32) {
    let zoom_size = egui::vec2(field_w, height);
    let (zoom_rect, _) = ui.allocate_exact_size(zoom_size, egui::Sense::hover());
    let field = ZoomField::new("Zoom", view.canvas_view(), page_size).scale(ZoomScale::Points).show_at(ui, zoom_rect);
    if let Some(edited) = field.view.committed() {
        view.apply_canvas_view(edited);
    }
}
