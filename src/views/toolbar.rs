use zelazo::{
    app::Element,
    ir::{Align, Dimension, Justify, LayoutStyle, Size, tokens::color},
};

use crate::{
    Msg, Pick, Viewer, keys,
    look::{Icon, IconButton, badge, filled, line, row, tokens},
};

const HEIGHT: f32 = 36.0;
const GAP: f32 = 8.0;
const GROUP_GAP: f32 = 3.0;
const SEPARATOR_HEIGHT: f32 = 22.0;
const NO_FILE: &str = "No file open";

fn separator<Msg>(key: &str) -> Element<Msg> {
    Element::container(key.to_owned())
        .layout(LayoutStyle {
            size: Size {
                width: Dimension::Px(1.0),
                height: Dimension::Px(SEPARATOR_HEIGHT),
            },
            shrink: 0.0,
            ..LayoutStyle::default()
        })
        .style(filled(tokens::DIVIDER))
}

pub fn toolbar(app: &Viewer) -> Element<Msg> {
    let dir_mode = app.dir.is_some();
    let name = app
        .doc
        .as_ref()
        .map(|doc| doc.file_name.as_str())
        .filter(|name| !name.is_empty());
    let sop = app
        .doc
        .as_ref()
        .map(|doc| doc.sop_class.as_str())
        .filter(|sop| !sop.is_empty());
    let files_on = app.show_files && dir_mode;
    let files_tint = match (files_on, dir_mode) {
        (true, _) => color::ACCENT,
        (false, true) => color::ON_SURFACE,
        (false, false) => tokens::TEXT_DISABLED,
    };
    let group = row("toolbar-buttons", GROUP_GAP).with_children([
        IconButton::new(keys::TOGGLE_FILES, "File list", Icon::List, files_tint)
            .on(files_on)
            .build(dir_mode.then_some(Msg::ToggleFiles)),
        IconButton::new(keys::OPEN_FILE, "Open file", Icon::File, color::ON_SURFACE)
            .build(Some(Msg::Choose(Pick::OpenFile))),
        IconButton::new(keys::OPEN_FOLDER, "Open folder", Icon::FolderOpen, tokens::FOLDER)
            .build(Some(Msg::Choose(Pick::OpenFolder))),
    ]);
    let file_name = line(
        keys::FILE_NAME,
        name.unwrap_or(NO_FILE),
        tokens::STRONG,
        if name.is_some() { color::ON_SURFACE } else { tokens::VR },
    );
    let tags_tint = if app.show_tags {
        color::ACCENT
    } else {
        tokens::TEXT_HINT
    };
    row(keys::TOOLBAR, GAP)
        .layout(LayoutStyle {
            direction: zelazo::ir::FlexDirection::Row,
            align_items: Align::Center,
            justify: Justify::Center,
            gap: GAP,
            shrink: 0.0,
            size: Size {
                width: Dimension::Auto,
                height: Dimension::Px(HEIGHT),
            },
            ..LayoutStyle::default()
        })
        .child(group)
        .child(separator("toolbar-separator-left"))
        .child(file_name)
        .with_children(sop.map(|sop| badge(keys::SOP_CLASS, sop, color::SURFACE_VARIANT, color::ACCENT)))
        .child(separator("toolbar-separator-right"))
        .child(IconButton::new(keys::ABOUT, "About", Icon::Info, color::ON_SURFACE).build(Some(Msg::ShowAbout(true))))
        .child(
            IconButton::new(keys::TOGGLE_TAGS, "Tags panel", Icon::ChevronRight, tags_tint)
                .on(app.show_tags)
                .turn(if app.show_tags { 0.0 } else { 180.0 })
                .build(Some(Msg::ToggleTags)),
        )
}
