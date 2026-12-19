//! The icons of the viewer, SVG files built into the binary and drawn as masks in the color of the node's foreground.

use zelazo::{
    app::Element,
    assets::SvgAssets,
    ir::{Dimension, LayoutStyle, Size, Style, Token},
    svg::SvgSource,
};

macro_rules! icons {
    ($($variant:ident => $file:literal),* $(,)?) => {
        zelazo::ir::named_enum! {
            pub enum Icon: "icon" {
                $($variant => $file),*
            }
        }

        const FILES: &[(Icon, &[u8])] = &[
            $((Icon::$variant, include_bytes!(concat!("../../assets/icons/", $file, ".svg")))),*
        ];
    };
}

icons! {
    ChevronRight => "chevron-right",
    ChevronsDown => "chevrons-down",
    ChevronsRight => "chevrons-right",
    File => "file",
    FolderOpen => "folder-open",
    Info => "info",
    List => "list",
    Reset => "reset",
    Save => "save",
}

pub fn assets() -> SvgAssets {
    let mut assets = SvgAssets::new();
    for (icon, bytes) in FILES {
        assets.add_lazily(icon.as_str(), bytes);
    }
    assets
}

/// An icon `size` square in the color of `tint` (a token).
pub fn icon<Msg>(key: impl Into<String>, icon: Icon, size: f32, tint: &'static str) -> Element<Msg> {
    let pixels = size.round().max(1.0) as u32;
    Element::image(key.into(), SvgSource::new(icon.as_str(), pixels, pixels).to_string())
        .layout(LayoutStyle {
            size: Size {
                width: Dimension::Px(size),
                height: Dimension::Px(size),
            },
            shrink: 0.0,
            ..LayoutStyle::default()
        })
        .style(Style {
            foreground: Some(Token::new(tint)),
            ..Style::default()
        })
}

/// The same icon turned clockwise by `degrees`.
pub fn turned<Msg>(element: Element<Msg>, degrees: f32) -> Element<Msg> {
    element.map_node(|mut node| {
        node.style = node.style.rotate(degrees);
        node
    })
}
