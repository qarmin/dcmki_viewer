use dcmki_viewer::tags::TagItem;
use zelazo::{
    app::{Element, ViewCx},
    ir::{Align, Cursor, Dimension, Edges, FlexDirection, LayoutStyle, Role, Size, Style, tokens::color},
    widgets::{ElementExt, button, text_input},
};

use crate::{
    Menu, Msg, Pick, Viewer, keys,
    look::{Icon, column, divider_line, grow, icon, line, row, tokens, turned, windowed},
};

const HEADER_ROW: f32 = 28.0;
const TAG_ROW: f32 = 64.0;
const DEPTH_INDENT: f32 = 14.0;
const CHEVRON: f32 = 12.0;
const PANEL_GAP: f32 = 8.0;
const ROW_GAP: f32 = 4.0;
const BUTTON_ICON: f32 = 16.0;
const FIELD_HEIGHT: f32 = 32.0;
const ICON_BUTTON_WIDTH: f32 = 44.0;

fn row_height(tag: &TagItem) -> f32 {
    if tag.is_item_header { HEADER_ROW } else { TAG_ROW }
}

fn depth_tint(tag: &TagItem) -> &'static str {
    match tag.depth {
        ..=0 => tokens::DEPTH_0,
        1..=2 => tokens::DEPTH_2,
        3..=4 => tokens::DEPTH_4,
        _ => tokens::DEPTH_DEEP,
    }
}

fn name_tint(tag: &TagItem) -> &'static str {
    if tag.is_private {
        tokens::PRIVATE
    } else {
        depth_tint(tag)
    }
}

fn title_line(key: &str, tag: &TagItem) -> Element<Msg> {
    row(format!("{key}-title"), ROW_GAP)
        .child(
            line(
                format!("{key}-name"),
                format!("{}  {}", tag.tag, tag.name),
                tokens::TAG,
                name_tint(tag),
            )
            .layout(grow()),
        )
        .child(line(format!("{key}-vr"), tag.vr.clone(), tokens::CAPTION, tokens::VR))
}

fn body(key: &str, tag: &TagItem) -> Element<Msg> {
    column(format!("{key}-body"), ROW_GAP)
        .layout(LayoutStyle {
            direction: FlexDirection::Column,
            gap: ROW_GAP,
            ..grow()
        })
        .child(title_line(key, tag))
        .child(line(
            format!("{key}-value"),
            tag.value.clone(),
            tokens::VALUE,
            tokens::TEXT_SECONDARY,
        ))
}

fn tag_row(tag: &TagItem) -> Element<Msg> {
    let key = keys::tag_row(tag.source_index);
    let indent = tag.depth.max(0) as f32 * DEPTH_INDENT;
    let content = if tag.is_item_header {
        line(
            format!("{key}-item"),
            format!("-- {} --", tag.name),
            tokens::ITEM,
            if tag.depth <= 0 {
                tokens::HEADER_0
            } else {
                depth_tint(tag)
            },
        )
        .layout(LayoutStyle {
            padding: Edges {
                left: 6.0,
                ..Edges::all(0.0)
            },
            ..grow()
        })
    } else if tag.is_sequence {
        let chevron = turned(
            icon(format!("{key}-chevron"), Icon::ChevronRight, CHEVRON, name_tint(tag)),
            if tag.is_collapsed { 0.0 } else { 90.0 },
        );
        row(format!("{key}-sequence"), ROW_GAP)
            .layout(LayoutStyle {
                direction: FlexDirection::Row,
                gap: ROW_GAP,
                padding: Edges {
                    top: 8.0,
                    left: 4.0,
                    ..Edges::all(0.0)
                },
                align_items: Align::Start,
                ..grow()
            })
            .child(chevron)
            .child(body(&key, tag))
    } else {
        Element::container(format!("{key}-plain"))
            .layout(LayoutStyle {
                direction: FlexDirection::Column,
                padding: Edges {
                    top: 8.0,
                    left: 10.0,
                    ..Edges::all(0.0)
                },
                ..grow()
            })
            .child(body(&key, tag))
    };
    let rule = divider_line(&format!("{key}-rule"));
    let mut node = Element::new(key.clone(), Role::ListItem)
        .named(format!("{} {}", tag.tag, tag.name))
        .layout(LayoutStyle {
            direction: FlexDirection::Column,
            size: Size {
                width: Dimension::Percent(100.0),
                height: Dimension::Px(row_height(tag)),
            },
            shrink: 0.0,
            ..LayoutStyle::default()
        })
        .style(Style {
            fill: Some(zelazo::ir::Token::new(tokens::ROW)),
            ..Style::default()
        })
        .child(
            Element::container(format!("{key}-indent"))
                .layout(LayoutStyle {
                    direction: FlexDirection::Row,
                    padding: Edges {
                        left: indent,
                        ..Edges::all(0.0)
                    },
                    ..grow()
                })
                .child(content),
        )
        .child(rule)
        .on_context_menu({
            let source_index = tag.source_index;
            move |press| {
                Msg::OpenMenu(Menu::Tag {
                    source_index,
                    at: (press.window_x, press.window_y),
                })
            }
        });
    if tag.is_sequence {
        node = node
            .cursor(Cursor::Pointer)
            .on_press(Msg::ToggleSequence(tag.source_index));
    }
    node
}

fn square(cx: &ViewCx, key: &str, name: &str, glyph: Icon, msg: Msg) -> Element<Msg> {
    button(cx, key, name)
        .secondary()
        .icon_only(icon(format!("{key}-icon"), glyph, BUTTON_ICON, color::ON_SURFACE))
        .map_node(|mut node| {
            node.layout.min_size.width = Dimension::Px(ICON_BUTTON_WIDTH);
            node
        })
        .on_press(msg)
}

pub fn panel(app: &Viewer, cx: &ViewCx) -> Element<Msg> {
    let header = row("tags-header", 6.0)
        .child(line("tags-title", "DICOM Tags", tokens::HEADING, color::ON_SURFACE).layout(grow()))
        .child(square(
            cx,
            keys::TAGS_EXPORT,
            "Export tags",
            Icon::Save,
            Msg::Choose(Pick::ExportTags),
        ))
        .child(square(
            cx,
            keys::TAGS_COLLAPSE,
            "Collapse all",
            Icon::ChevronsRight,
            Msg::CollapseAll,
        ))
        .child(square(
            cx,
            keys::TAGS_EXPAND,
            "Expand all",
            Icon::ChevronsDown,
            Msg::ExpandAll,
        ));
    let search = row("tags-search-row", 6.0)
        .child(
            text_input(cx, keys::TAGS_SEARCH, "Search tags", app.tag_view.search.clone())
                .placeholder("Search tags...")
                .build()
                .on_input(Msg::SearchTags)
                .map_node(|mut node| {
                    node.layout.align_items = Align::Center;
                    node.layout.min_size.height = Dimension::Px(FIELD_HEIGHT);
                    node.layout.grow = 1.0;
                    node.layout.basis = Dimension::Px(0.0);
                    node.layout.min_size.width = Dimension::Px(0.0);
                    node
                }),
        )
        .child(
            button(cx, keys::TAGS_MODE, app.tag_view.mode.label())
                .secondary()
                .on_press(Msg::CycleFilterMode),
        );
    let rows = &app.tag_view.rows;
    let heights: Vec<f32> = rows.iter().map(row_height).collect();
    let list = windowed(cx, keys::TAGS_LIST, "DICOM tags", &heights, |index| {
        rows.get(index)
            .map_or_else(|| Element::container(format!("tag-gap-{index}")), tag_row)
    });
    Element::container(keys::TAGS_PANEL)
        .layout(LayoutStyle {
            direction: FlexDirection::Column,
            gap: PANEL_GAP,
            size: Size {
                width: Dimension::Px(app.tags_width),
                height: Dimension::Percent(100.0),
            },
            shrink: 0.0,
            ..LayoutStyle::default()
        })
        .child(header)
        .child(search)
        .child(list)
}
