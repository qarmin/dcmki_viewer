use dcmki_viewer::directory::DirRow;
use zelazo::{
    app::{Element, ViewCx},
    ir::{
        Align, Cursor, Dimension, Edges, FlexDirection, LayoutStyle, Role, Size, Style, Token,
        tokens::{color, radius},
    },
    widgets::{ElementExt, text_input},
};

use crate::{
    Msg, Viewer, keys,
    look::{boxed, fixed, line, row, text_button, tokens, windowed},
};

const HEADER_ROW: f32 = 26.0;
const FILE_ROW: f32 = 36.0;
const PADDING: f32 = 8.0;
const GAP: f32 = 6.0;
const FILTER_HEIGHT: f32 = 30.0;
const ACCENT_BAR: f32 = 3.0;
const NONE: &str = "-";

fn height(row: &DirRow) -> f32 {
    if row.is_header { HEADER_ROW } else { FILE_ROW }
}

fn file_row(row: &DirRow, index: usize, selected: bool) -> Element<Msg> {
    let key = keys::file_row(index);
    let fill = if row.is_header {
        tokens::BUTTON_IDLE
    } else if selected {
        color::SELECTION
    } else {
        tokens::ROW
    };
    let label = if row.is_header {
        line(
            format!("{key}-text"),
            row.sop_class.clone(),
            tokens::SMALL_BOLD,
            color::ACCENT,
        )
    } else {
        line(
            format!("{key}-text"),
            row.path.clone(),
            tokens::CAPTION,
            if selected {
                color::ON_SURFACE
            } else {
                tokens::TEXT_SECONDARY
            },
        )
    };
    let mut node = Element::new(key.clone(), if row.is_header { Role::Group } else { Role::ListItem })
        .named(if row.is_header {
            row.sop_class.clone()
        } else {
            row.path.clone()
        })
        .layout(LayoutStyle {
            direction: FlexDirection::Row,
            align_items: Align::Center,
            size: Size {
                width: Dimension::Percent(100.0),
                height: Dimension::Px(height(row)),
            },
            padding: Edges {
                left: if row.is_header { 6.0 } else { 16.0 },
                right: 4.0,
                ..Edges::all(0.0)
            },
            shrink: 0.0,
            ..LayoutStyle::default()
        })
        .style(Style {
            fill: Some(Token::new(fill)),
            radius: Some(Token::new(radius::SM)),
            ..Style::default()
        })
        .child(label.layout(crate::look::grow()));
    if selected {
        node = node.child(
            Element::container(format!("{key}-accent"))
                .layout(LayoutStyle {
                    position: zelazo::ir::Position::Absolute,
                    inset: Edges {
                        left: Some(0.0),
                        top: Some(5.0),
                        right: None,
                        bottom: None,
                    },
                    size: fixed(ACCENT_BAR, FILE_ROW - 10.0),
                    ..LayoutStyle::default()
                })
                .style(boxed(color::ACCENT, None, radius::SM)),
        );
    } else if !row.is_header {
        node = node.cursor(Cursor::Pointer).on_press(Msg::SelectFile(row.path.clone()));
    }
    node
}

pub fn panel(app: &Viewer, cx: &ViewCx) -> Element<Msg> {
    let dir = app.dir.as_ref();
    let rows = dir.map_or(&[][..], |dir| dir.rows.as_slice());
    let current = app.doc.as_ref().map(|doc| doc.path.to_string_lossy().into_owned());
    let heights: Vec<f32> = rows.iter().map(height).collect();
    let list = windowed(cx, keys::FILES_LIST, "Files", &heights, |index| {
        rows.get(index).map_or_else(
            || Element::container(format!("file-gap-{index}")),
            |row| {
                file_row(
                    row,
                    index,
                    !row.is_header && current.as_deref() == Some(row.path.as_str()),
                )
            },
        )
    });
    let filter_text = dir.map_or("", |dir| dir.filter.as_str());
    let filter = text_input(cx, keys::FILES_FILTER, "Filter files", filter_text)
        .placeholder("Filter files...")
        .build()
        .on_input(Msg::FilterFiles)
        .map_node(|mut node| {
            node.layout.align_items = Align::Center;
            node.layout.min_size.height = Dimension::Px(FILTER_HEIGHT);
            node
        });
    let only_visible = dir.is_none_or(|dir| dir.only_visible);
    let toggle = text_button(
        keys::FILES_ONLY_VISIBLE,
        if only_visible { "Hide empty" } else { "Show all" },
        Size {
            width: Dimension::Percent(100.0),
            height: Dimension::Px(26.0),
        },
        color::ACCENT,
        Msg::ToggleOnlyVisible,
    );
    let name = app
        .doc
        .as_ref()
        .map(|doc| doc.file_name.as_str())
        .filter(|name| !name.is_empty())
        .unwrap_or(NONE);
    let note = Element::text(keys::FILES_NOTE, dir.map_or("", |dir| dir.note.as_str()).to_owned()).style(Style {
        typography: Some(Token::new(tokens::CAPTION)),
        foreground: Some(Token::new(tokens::TEXT_HINT)),
        ..Style::default()
    });
    Element::container(keys::FILES_PANEL)
        .layout(LayoutStyle {
            direction: FlexDirection::Column,
            gap: GAP,
            padding: Edges::all(PADDING),
            size: Size {
                width: Dimension::Px(app.files_width),
                height: Dimension::Percent(100.0),
            },
            shrink: 0.0,
            ..LayoutStyle::default()
        })
        .style(boxed(color::SURFACE, None, radius::LG))
        .child(
            row("files-path-row", 0.0)
                .layout(LayoutStyle {
                    size: Size {
                        width: Dimension::Auto,
                        height: Dimension::Px(18.0),
                    },
                    shrink: 0.0,
                    ..LayoutStyle::default()
                })
                .child(line(
                    keys::FILES_PATH,
                    dir.map_or("", |dir| dir.path.as_str()),
                    tokens::SMALL_BOLD,
                    color::ACCENT,
                )),
        )
        .child(filter)
        .child(toggle)
        .child(list)
        .child(note)
        .child(line(keys::FILES_CURRENT, name, tokens::TINY, tokens::TEXT_HINT))
}
