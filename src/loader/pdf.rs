use hayro::{
    PixmapSettings, RenderCache, RenderSettings,
    hayro_interpret::InterpreterSettings,
    hayro_syntax::Pdf,
    render,
    vello_cpu::{color::palette::css::WHITE, peniko::ImageAlphaType},
};
use imagia::{ColorType, Image};
use log::warn;

pub(super) fn render_pages(pdf: &Pdf) -> Vec<Image> {
    let interp = InterpreterSettings::default();
    let render_settings = RenderSettings::default();
    let pixmap_settings = PixmapSettings {
        x_scale: 2.0,
        y_scale: 2.0,
        bg_color: WHITE,
    };
    let cache = RenderCache::new();

    pdf.pages()
        .iter()
        .enumerate()
        .filter_map(|(i, page)| {
            let pixmap = render(page, &cache, &interp, &render_settings, &pixmap_settings);
            let width = pixmap.width() as u32;
            let height = pixmap.height() as u32;
            let bytes = pixmap.take_rgba8(ImageAlphaType::Alpha);
            Image::from_u8(width, height, ColorType::Rgba, bytes)
                .map_err(|e| warn!("page {i}: {e}"))
                .ok()
        })
        .collect()
}
