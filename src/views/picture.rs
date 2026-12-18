use zelazo::{
    app::{Element, ViewCx},
    ir::{
        Align, Cursor, Dimension, Edges, FlexDirection, Justify, LayoutStyle, MediaFit, Overflow, Position, Role, Size,
        Style,
        tokens::{color, radius},
    },
    widgets::{ZoomInput, picture_box, zoom_view},
};

use crate::{
    MAX_ZOOM, Menu, Msg, Viewer,
    keys::{self, FRAME_SOURCE, thumbnail_source},
    look::{Icon, boxed, filled, fixed, grow, icon, line, row, tokens},
};

pub const RESET: ZoomInput = ZoomInput::To {
    zoom: 1.0,
    scroll: (0.0, 0.0),
};

/// The picture is drawn with its pixels, not blended, once it is shown larger than this.
const PIXELATED_ABOVE: f32 = 3.0;
const BADGE_MARGIN: f32 = 8.0;
const RESET_ICON: f32 = 14.0;
const STRIP_HEIGHT: f32 = 110.0;
const TILE: (f32, f32) = (86.0, 90.0);
const LABEL_HEIGHT: f32 = 18.0;
const STRIP_GAP: f32 = 6.0;

pub fn zoom_by(app: &Viewer, cx: &ViewCx, factor: f32) -> ZoomInput {
    zoom_view(cx, keys::ZOOM, &app.zoom).max(MAX_ZOOM).by(factor)
}

fn corner(key: &str, bottom: bool, left: bool, children: Vec<Element<Msg>>, fill: &'static str) -> Element<Msg> {
    let edge = Some(BADGE_MARGIN);
    Element::container(key.to_owned())
        .layout(LayoutStyle {
            position: Position::Absolute,
            inset: Edges {
                top: (!bottom).then_some(BADGE_MARGIN),
                bottom: edge.filter(|_| bottom),
                left: edge.filter(|_| left),
                right: edge.filter(|_| !left),
            },
            direction: FlexDirection::Row,
            align_items: Align::Center,
            gap: 6.0,
            padding: Edges::symmetric(4.0, 8.0),
            ..LayoutStyle::default()
        })
        .style(boxed(fill, None, radius::SM))
        .with_children(children)
}

fn picture_node(app: &Viewer, cx: &ViewCx) -> Element<Msg> {
    let mut video = Element::video(keys::PICTURE_VIDEO, FRAME_SOURCE).layout(LayoutStyle {
        size: Size {
            width: Dimension::Percent(100.0),
            height: Dimension::Percent(100.0),
        },
        ..LayoutStyle::default()
    });
    video = video.style(Style::default().fit(MediaFit::Fill));
    if app.zoom.zoom() > PIXELATED_ABOVE {
        video = video.map_node(|mut node| {
            node.style = node.style.pixelated();
            node
        });
    }
    let content = picture_box(cx, keys::PICTURE, app.picture, MediaFit::Contain, [video]);
    zoom_view(cx, keys::ZOOM, &app.zoom)
        .max(MAX_ZOOM)
        .build(content, Msg::Zoom)
        .cursor(if app.zoom.zoom() > 1.0 {
            Cursor::Grab
        } else {
            Cursor::Arrow
        })
        .on_context_menu(|press| {
            Msg::OpenMenu(Menu::Image {
                at: (press.window_x, press.window_y),
            })
        })
}

pub fn image_area(app: &Viewer, cx: &ViewCx) -> Element<Msg> {
    let mut area = Element::container(keys::IMAGE_AREA)
        .layout(LayoutStyle {
            overflow_x: Overflow::Clip,
            overflow_y: Overflow::Clip,
            ..grow()
        })
        .style(boxed(tokens::IMAGE_BACK, None, radius::LG));
    if app.picture.is_some() {
        area = area.child(picture_node(app, cx));
    } else {
        area = area.child(
            Element::container("no-image-box")
                .layout(LayoutStyle {
                    size: Size {
                        width: Dimension::Percent(100.0),
                        height: Dimension::Percent(100.0),
                    },
                    align_items: Align::Center,
                    justify: Justify::Center,
                    ..LayoutStyle::default()
                })
                .child(line(keys::NO_IMAGE, "No image", tokens::BODY, tokens::TEXT_HINT)),
        );
    }
    if app.zoom.zoom() > 1.0 {
        let percent = format!("{}%", (app.zoom.zoom() * 100.0).round());
        area = area.child(
            corner(
                keys::ZOOM_BADGE,
                true,
                true,
                vec![
                    line("zoom-badge-text", percent, tokens::SMALL, color::ON_SURFACE),
                    icon("zoom-badge-icon", Icon::Reset, RESET_ICON, color::ON_SURFACE),
                ],
                tokens::BADGE_BACK,
            )
            .cursor(Cursor::Pointer)
            .on_press(Msg::Zoom(RESET)),
        );
    }
    if let Some(info) = app
        .doc
        .as_ref()
        .map(|doc| doc.image_info.as_str())
        .filter(|info| !info.is_empty())
    {
        area = area.child(corner(
            keys::SIZE_BADGE,
            true,
            false,
            vec![line("size-badge-text", info, tokens::SMALL, color::ON_SURFACE)],
            tokens::BADGE_BACK,
        ));
    }
    area
}

fn tile(app: &Viewer, index: usize, label_fill: &'static str) -> Element<Msg> {
    let current = index == app.frame;
    let eager = app.doc.as_ref().is_some_and(|doc| doc.lazy.is_none());
    let thumbnail = if eager {
        Element::video(format!("frame-{index}-thumb"), thumbnail_source(index))
            .style(Style::default().fit(MediaFit::Contain))
    } else {
        Element::container(format!("frame-{index}-thumb")).style(filled(tokens::PLACEHOLDER))
    }
    .layout(LayoutStyle {
        grow: 1.0,
        margin: Edges::all(1.0),
        ..LayoutStyle::default()
    });
    Element::new(keys::frame_tile(index), Role::Button)
        .named(format!("Frame {}", index + 1))
        .layout(LayoutStyle {
            direction: FlexDirection::Column,
            size: fixed(TILE.0, TILE.1),
            shrink: 0.0,
            overflow_x: Overflow::Clip,
            overflow_y: Overflow::Clip,
            ..LayoutStyle::default()
        })
        .style(boxed(
            if current { color::ACCENT } else { label_fill },
            None,
            radius::MD,
        ))
        .cursor(Cursor::Pointer)
        .on_press(Msg::SelectFrame(index))
        .child(thumbnail)
        .child(
            Element::container(format!("frame-{index}-label-box"))
                .layout(LayoutStyle {
                    size: Size {
                        width: Dimension::Percent(100.0),
                        height: Dimension::Px(LABEL_HEIGHT),
                    },
                    align_items: Align::Center,
                    justify: Justify::Center,
                    shrink: 0.0,
                    ..LayoutStyle::default()
                })
                .child(line(
                    format!("frame-{index}-label"),
                    (index + 1).to_string(),
                    tokens::STRONG,
                    tokens::FRAME_LABEL,
                )),
        )
}

/// The strip of thumbnails under the picture, for a file of several frames.
pub fn frame_strip(app: &Viewer) -> Option<Element<Msg>> {
    let count = app.doc.as_ref().map_or(0, |doc| doc.frame_count);
    (count > 1).then(|| {
        let tiles = (0..count).map(|index| tile(app, index, tokens::FRAME_BACK));
        Element::container(keys::FRAMES)
            .layout(LayoutStyle {
                size: Size {
                    width: Dimension::Auto,
                    height: Dimension::Px(STRIP_HEIGHT),
                },
                shrink: 0.0,
                overflow_x: Overflow::Clip,
                ..LayoutStyle::default()
            })
            .style(boxed(color::SURFACE_VARIANT, None, radius::MD))
            .child(
                row("frames-scroll", STRIP_GAP)
                    .layout(LayoutStyle {
                        direction: FlexDirection::Row,
                        gap: STRIP_GAP,
                        padding: Edges::all(8.0),
                        size: Size {
                            width: Dimension::Percent(100.0),
                            height: Dimension::Percent(100.0),
                        },
                        overflow_x: Overflow::Scroll,
                        overflow_y: Overflow::Clip,
                        ..LayoutStyle::default()
                    })
                    .with_children(tiles),
            )
    })
}
