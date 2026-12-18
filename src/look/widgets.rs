use zelazo::{
    app::{DragMove, Element},
    ir::{
        Align, Cursor, Dimension, Edges, FlexDirection, Justify, LayoutStyle, Role, Size, Style, TextOverflow, Token,
        tokens::{color, radius},
    },
};

use super::{
    icons::{Icon, icon, turned},
    tokens,
};

pub const fn fixed(width: f32, height: f32) -> Size<Dimension> {
    Size {
        width: Dimension::Px(width),
        height: Dimension::Px(height),
    }
}

pub fn filled(fill: &'static str) -> Style {
    Style {
        fill: Some(Token::new(fill)),
        ..Style::default()
    }
}

pub fn boxed(fill: &'static str, border: Option<&'static str>, radius: &'static str) -> Style {
    Style {
        fill: Some(Token::new(fill)),
        border: border.map(Token::new),
        radius: Some(Token::new(radius)),
        ..Style::default()
    }
}

/// Takes the room the neighbours leave, and may be narrower than its content.
pub fn grow() -> LayoutStyle {
    LayoutStyle {
        grow: 1.0,
        basis: Dimension::Px(0.0),
        min_size: Size {
            width: Dimension::Px(0.0),
            height: Dimension::Px(0.0),
        },
        ..LayoutStyle::default()
    }
}

pub fn column<Msg>(key: impl Into<String>, gap: f32) -> Element<Msg> {
    Element::container(key.into()).layout(LayoutStyle {
        direction: FlexDirection::Column,
        gap,
        ..LayoutStyle::default()
    })
}

pub fn row<Msg>(key: impl Into<String>, gap: f32) -> Element<Msg> {
    Element::container(key.into()).layout(LayoutStyle {
        direction: FlexDirection::Row,
        gap,
        align_items: Align::Center,
        ..LayoutStyle::default()
    })
}

/// A text on one line that ends in an ellipsis where the box is too narrow.
pub fn line<Msg>(
    key: impl Into<String>,
    text: impl Into<String>,
    size: &'static str,
    tint: &'static str,
) -> Element<Msg> {
    Element::text(key.into(), text.into()).style(
        Style {
            typography: Some(Token::new(size)),
            foreground: Some(Token::new(tint)),
            ..Style::default()
        }
        .text_overflow(TextOverflow::Ellipsis),
    )
}

/// A line of the given pixel height, one pixel thick, across the parent.
pub fn divider_line<Msg>(key: &str) -> Element<Msg> {
    Element::container(key.to_owned())
        .layout(LayoutStyle {
            size: Size {
                width: Dimension::Percent(100.0),
                height: Dimension::Px(1.0),
            },
            shrink: 0.0,
            ..LayoutStyle::default()
        })
        .style(filled(super::tokens::DIVIDER))
}

const BUTTON_SIDE: f32 = 32.0;
const BUTTON_ICON: f32 = 18.0;

/// A square button of the toolbar with an icon.
pub struct IconButton {
    key: String,
    name: String,
    glyph: Icon,
    tint: &'static str,
    on: bool,
    turn: f32,
}

impl IconButton {
    pub fn new(key: &str, name: &str, glyph: Icon, tint: &'static str) -> Self {
        Self {
            key: key.to_owned(),
            name: name.to_owned(),
            glyph,
            tint,
            on: false,
            turn: 0.0,
        }
    }

    /// Draws the button as switched on.
    #[must_use]
    pub const fn on(mut self, on: bool) -> Self {
        self.on = on;
        self
    }

    /// Turns the icon clockwise by `degrees`.
    #[must_use]
    pub const fn turn(mut self, degrees: f32) -> Self {
        self.turn = degrees;
        self
    }

    /// `msg` of `None` leaves the button dead.
    pub fn build<Msg: Clone + Send + Sync + 'static>(self, msg: Option<Msg>) -> Element<Msg> {
        let glyph = icon(format!("{}-icon", self.key), self.glyph, BUTTON_ICON, self.tint);
        let mut button = Element::new(self.key, Role::Button)
            .named(self.name)
            .layout(LayoutStyle {
                size: fixed(BUTTON_SIDE, BUTTON_SIDE),
                align_items: Align::Center,
                justify: Justify::Center,
                shrink: 0.0,
                ..LayoutStyle::default()
            })
            .style(Style {
                fill: Some(Token::new(if self.on { tokens::BUTTON_HOVER } else { tokens::TOOL })),
                border: self.on.then(|| Token::new(color::ACCENT)),
                radius: Some(Token::new(radius::MD)),
                ..Style::default()
            })
            .child(turned(glyph, self.turn));
        if let Some(msg) = msg {
            button = button.cursor(Cursor::Pointer).on_press(msg);
        }
        button
    }
}

/// A button with a text, 30 or 26 pixels high, in the grey of the panels.
pub fn text_button<Msg: Clone + Send + Sync + 'static>(
    key: &str,
    label: &str,
    size: Size<Dimension>,
    tint: &'static str,
    msg: Msg,
) -> Element<Msg> {
    Element::new(key, Role::Button)
        .named(label.to_owned())
        .layout(LayoutStyle {
            size,
            align_items: Align::Center,
            justify: Justify::Center,
            shrink: 0.0,
            ..LayoutStyle::default()
        })
        .style(boxed(tokens::BUTTON_IDLE, None, radius::MD))
        .cursor(Cursor::Pointer)
        .on_press(msg)
        .child(line(format!("{key}-label"), label, tokens::SMALL, tint))
}

/// A rounded label on a dark background: the SOP class, the zoom, the size of the picture.
pub fn badge<Msg>(key: &str, text: &str, fill: &'static str, tint: &'static str) -> Element<Msg> {
    Element::container(key.to_owned())
        .layout(LayoutStyle {
            align_items: Align::Center,
            padding: Edges::symmetric(4.0, 8.0),
            shrink: 0.0,
            ..LayoutStyle::default()
        })
        .style(boxed(fill, None, radius::SM))
        .child(line(format!("{key}-text"), text, tokens::SMALL, tint))
}

/// The thin bar between two panels: dragging it asks for the new width of the panel it belongs to.
pub fn handle<Msg: Clone + Send + Sync + 'static>(
    key: &str,
    thickness: f32,
    map: impl Fn(DragMove) -> Msg + Send + Sync + 'static,
) -> Element<Msg> {
    Element::new(key, Role::Group)
        .named("Resize")
        .layout(LayoutStyle {
            size: Size {
                width: Dimension::Px(thickness),
                height: Dimension::Percent(100.0),
            },
            shrink: 0.0,
            ..LayoutStyle::default()
        })
        .style(boxed(tokens::DIVIDER, None, radius::SM))
        .cursor(Cursor::ColResize)
        .on_drag(map)
}
