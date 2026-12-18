use dcmki_viewer::scan::Progress;
use zelazo::{
    app::{Element, ViewCx},
    ir::{
        Align, Dimension, Edges, FlexDirection, Justify, Layer, LayoutStyle, Position, Size, Style, Token,
        tokens::{color, radius},
    },
    widgets::{MenuItem, context_menu},
};

use crate::{
    AUTHOR, CopyAction, ImageAction, LICENSE, Menu, Msg, REPO_URL, VERSION, Viewer, keys,
    look::{boxed, divider_line, fixed, line, row, text_button, tokens},
};

const CARD_WIDTH: f32 = 560.0;
const CARD_PADDING: f32 = 22.0;
const CARD_GAP: f32 = 10.0;
const LABEL_WIDTH: f32 = 92.0;
const BAR: (f32, f32) = (420.0, 10.0);
const BUILT_WITH: &str = "Rust, zelazo, dicom-rs, imagia, resvg, hayro";
const DESCRIPTION: &str = "Lightweight viewer for quickly previewing DICOM files - images, encapsulated PDFs, ophthalmic visual fields - and inspecting DICOM tags.";
const SHORTCUTS: &str = "Shortcuts: Left / Right = frame  -  wheel = scroll  -  Ctrl + wheel = zoom image  -  drag = pan  -  double click / 0 = reset  -  Esc closes panels";

pub fn overlays(app: &Viewer, cx: &ViewCx) -> Vec<Element<Msg>> {
    let mut all = Vec::new();
    if let Some(menu) = app.menu {
        all.push(menu_element(app, cx, menu));
    }
    if app.show_about {
        all.push(about(cx));
    }
    if let Some(scan) = app.dir.as_ref().and_then(|dir| dir.scanning.as_ref()) {
        all.push(loading(scan.progress));
    }
    all
}

fn menu_element(app: &Viewer, cx: &ViewCx, menu: Menu) -> Element<Msg> {
    match menu {
        Menu::Tag { source_index, at } => context_menu(
            cx,
            keys::MENU,
            at,
            CopyAction::ALL.iter().map(|action| MenuItem::new(action.label())),
            move |item| Msg::TagMenuPick(source_index, item),
            Msg::CloseMenu,
        ),
        Menu::Image { at } => context_menu(
            cx,
            keys::MENU,
            at,
            ImageAction::ALL.iter().map(|action| {
                MenuItem::new(action.label()).disabled(*action == ImageAction::ResetZoom && app.zoom.zoom() <= 1.0)
            }),
            Msg::ImageMenuPick,
            Msg::CloseMenu,
        ),
    }
}

fn full_window(key: &str, fill: &'static str) -> Element<Msg> {
    Element::container(key.to_owned())
        .layout(LayoutStyle {
            position: Position::Absolute,
            inset: Edges {
                top: Some(0.0),
                left: Some(0.0),
                right: Some(0.0),
                bottom: Some(0.0),
            },
            direction: FlexDirection::Column,
            align_items: Align::Center,
            justify: Justify::Center,
            ..LayoutStyle::default()
        })
        .style(Style {
            fill: Some(Token::new(fill)),
            ..Style::default()
        })
        .layer(Layer::Modal)
}

fn wrapped(key: &str, text: &str, size: &'static str, tint: &'static str) -> Element<Msg> {
    Element::text(key.to_owned(), text.to_owned()).style(Style {
        typography: Some(Token::new(size)),
        foreground: Some(Token::new(tint)),
        ..Style::default()
    })
}

fn info_row(key: &str, label: &str, value: Element<Msg>) -> Element<Msg> {
    row(key, 8.0)
        .child(
            line(format!("{key}-label"), label, tokens::BODY, tokens::TEXT_HINT).layout(LayoutStyle {
                size: Size {
                    width: Dimension::Px(LABEL_WIDTH),
                    height: Dimension::Auto,
                },
                shrink: 0.0,
                ..LayoutStyle::default()
            }),
        )
        .child(value)
}

fn about(_cx: &ViewCx) -> Element<Msg> {
    let value = |key: &str, text: &str| line(key, text, tokens::BODY, color::ON_SURFACE);
    let card = Element::container(keys::ABOUT_DIALOG)
        .layout(LayoutStyle {
            direction: FlexDirection::Column,
            gap: CARD_GAP,
            padding: Edges::all(CARD_PADDING),
            size: Size {
                width: Dimension::Px(CARD_WIDTH),
                height: Dimension::Auto,
            },
            ..LayoutStyle::default()
        })
        .style(boxed(color::SURFACE, Some(color::BORDER), radius::LG))
        .on_press_outside(Msg::ShowAbout(false))
        .with_children([
            line("about-title", "DICOM Viewer", tokens::TITLE, color::ACCENT),
            line(
                "about-version",
                format!("dcmki_viewer_zelazo v{VERSION}"),
                tokens::BODY,
                tokens::TEXT_HINT,
            ),
            divider_line("about-rule-1"),
            wrapped("about-description", DESCRIPTION, tokens::BODY, tokens::TEXT_SECONDARY),
            divider_line("about-rule-2"),
            info_row(
                "about-repo-row",
                "Repository",
                line(keys::ABOUT_REPO, REPO_URL, tokens::BODY, tokens::LINK)
                    .cursor(zelazo::ir::Cursor::Pointer)
                    .on_press(Msg::OpenUrl(REPO_URL.to_owned())),
            ),
            info_row("about-author-row", "Author", value("about-author", AUTHOR)),
            info_row("about-license-row", "License", value("about-license", LICENSE)),
            info_row("about-built-row", "Built with", value("about-built", BUILT_WITH)),
            divider_line("about-rule-3"),
            wrapped("about-shortcuts", SHORTCUTS, tokens::SMALL, tokens::TEXT_HINT),
            row("about-buttons", 0.0)
                .layout(LayoutStyle {
                    justify: Justify::End,
                    ..LayoutStyle::default()
                })
                .child(text_button(
                    keys::ABOUT_CLOSE,
                    "Close",
                    fixed(90.0, 30.0),
                    color::ON_SURFACE,
                    Msg::ShowAbout(false),
                )),
        ]);
    full_window("about-overlay", tokens::SCRIM).child(card)
}

fn loading(progress: Progress) -> Element<Msg> {
    let (title, count, share) = match progress {
        Progress::Collecting { visited, found } => (
            "Looking for files...",
            format!("{found} candidates among {visited} entries"),
            0.0,
        ),
        Progress::Checking { done, total } => (
            "Reading files...",
            format!("{done} / {total}"),
            if total == 0 { 0.0 } else { done as f32 / total as f32 },
        ),
    };
    let bar = Element::container("loading-bar")
        .layout(LayoutStyle {
            size: fixed(BAR.0, BAR.1),
            shrink: 0.0,
            ..LayoutStyle::default()
        })
        .style(boxed(tokens::BUTTON_IDLE, None, radius::MD))
        .child(
            Element::container("loading-bar-fill")
                .layout(LayoutStyle {
                    size: Size {
                        width: Dimension::Percent(share * 100.0),
                        height: Dimension::Percent(100.0),
                    },
                    ..LayoutStyle::default()
                })
                .style(boxed(color::ACCENT, None, radius::MD)),
        );
    full_window(keys::LOADING, tokens::LOADING_BACK)
        .layout(LayoutStyle {
            position: Position::Absolute,
            inset: Edges {
                top: Some(0.0),
                left: Some(0.0),
                right: Some(0.0),
                bottom: Some(0.0),
            },
            direction: FlexDirection::Column,
            align_items: Align::Center,
            justify: Justify::Center,
            gap: 20.0,
            ..LayoutStyle::default()
        })
        .child(line("loading-title", title, tokens::TITLE, color::ON_SURFACE))
        .child(line("loading-count", count, tokens::LOADING_COUNT, color::ACCENT))
        .child(bar)
        .child(text_button(
            keys::LOADING_CANCEL,
            "Cancel",
            fixed(90.0, 30.0),
            color::ON_SURFACE,
            Msg::StopScan,
        ))
}
