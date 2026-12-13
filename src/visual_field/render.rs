use std::sync::OnceLock;

use imagia::{ColorType, Image};
use resvg::{
    render as resvg_render, tiny_skia,
    usvg::{FontdbResolver, Options, Resolvers, Tree},
};

fn font_resolver() -> &'static FontdbResolver {
    static RESOLVER: OnceLock<FontdbResolver> = OnceLock::new();
    RESOLVER.get_or_init(FontdbResolver::system)
}

pub fn svg_to_image(svg_str: &str) -> Option<Image> {
    let resolvers = Resolvers {
        font: font_resolver(),
        ..Default::default()
    };

    let tree = Tree::from_str(svg_str, &Options::default(), &resolvers)
        .map_err(|e| log::warn!("SVG parse error: {e}"))
        .ok()?;

    let w = tree.size().width() as u32;
    let h = tree.size().height() as u32;
    let mut pixmap = tiny_skia::Pixmap::new(w, h)?;
    resvg_render(&tree, tiny_skia::Transform::default(), &mut pixmap.as_mut());

    Image::from_u8(w, h, ColorType::Rgba, pixmap.take()).ok()
}
