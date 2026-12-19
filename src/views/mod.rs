mod files;
mod overlays;
mod picture;
mod tags;
mod toolbar;

use zelazo::{
    app::{Element, Key, ViewCx},
    ir::{Align, Dimension, Edges, FlexDirection, LayoutStyle, Size},
};

use crate::{
    MIN_CENTER_WIDTH, MIN_FILES_WIDTH, MIN_TAGS_WIDTH, Msg, Viewer, keys,
    look::{self, grow},
};

/// Space around the panels, and between a panel and the bar beside it.
const PAD: f32 = 8.0;
const GAP: f32 = 4.0;
const HANDLE: f32 = 6.0;

/// The widest a side panel may get while the centre keeps its least width.
fn widest(window: f32, others: f32) -> f32 {
    window - 2.0 * PAD - others - 2.0 * (GAP + HANDLE + GAP) - MIN_CENTER_WIDTH
}

pub fn root(app: &Viewer, cx: &ViewCx) -> Element<Msg> {
    let (window, _) = cx.window_size();
    let files_visible = app.show_files && app.dir.is_some();
    let files_width = app.files_width;
    let tags_width = app.tags_width;
    let mut panels = Element::container("panels")
        .layout(LayoutStyle {
            direction: FlexDirection::Row,
            gap: GAP,
            padding: Edges::all(PAD),
            size: Size {
                width: Dimension::Percent(100.0),
                height: Dimension::Percent(100.0),
            },
            ..LayoutStyle::default()
        })
        .style(look::filled(zelazo::ir::tokens::color::BACKGROUND));
    if files_visible {
        let most = widest(window, if app.show_tags { tags_width } else { 0.0 });
        panels = panels
            .child(files::panel(app, cx))
            .child(look::handle(keys::FILES_HANDLE, HANDLE, move |drag| {
                Msg::FilesWidth((files_width + drag.dx).clamp(MIN_FILES_WIDTH, most.max(MIN_FILES_WIDTH)))
            }));
    }
    panels = panels.child(
        Element::container("center")
            .layout(LayoutStyle {
                direction: FlexDirection::Column,
                gap: 6.0,
                ..grow()
            })
            .with_children([toolbar::toolbar(app), picture::image_area(app, cx)])
            .with_children(picture::frame_strip(app)),
    );
    if app.show_tags {
        let most = widest(window, if files_visible { files_width } else { 0.0 });
        panels = panels
            .child(look::handle(keys::TAGS_HANDLE, HANDLE, move |drag| {
                Msg::TagsWidth((tags_width - drag.dx).clamp(MIN_TAGS_WIDTH, most.max(MIN_TAGS_WIDTH)))
            }))
            .child(tags::panel(app, cx));
    }
    let zoom_in = picture::zoom_by(app, cx, 1.25);
    let zoom_out = picture::zoom_by(app, cx, 0.8);
    Element::container(keys::ROOT)
        .layout(LayoutStyle {
            size: Size {
                width: Dimension::Percent(100.0),
                height: Dimension::Percent(100.0),
            },
            align_items: Align::Stretch,
            ..LayoutStyle::default()
        })
        .child(panels)
        .with_children(overlays::overlays(app, cx))
        .on_key(move |key, _| match key {
            Key::Escape => Some(Msg::Escape),
            Key::Left => Some(Msg::StepFrame(-1)),
            Key::Right => Some(Msg::StepFrame(1)),
            Key::Char('+' | '=') => Some(Msg::Zoom(zoom_in)),
            Key::Char('-') => Some(Msg::Zoom(zoom_out)),
            Key::Char('0') => Some(Msg::Zoom(picture::RESET)),
            _ => None,
        })
}
