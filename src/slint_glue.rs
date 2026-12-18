use std::rc::Rc;

use arboard::Clipboard;
use dcmki_viewer::{directory::DirRow, loader::ContentKind as CoreKind, tags::TagItem as CoreTag};
use log::error;
use slint::{Image, ModelRc, Rgba8Pixel, SharedPixelBuffer, VecModel};

use crate::{ContentKind, FileItem, TagItem};

const THUMBNAIL_SIDE: u32 = 80;

pub fn image_to_slint(img: &imagia::Image) -> Image {
    let mut buffer = SharedPixelBuffer::<Rgba8Pixel>::new(img.width(), img.height());
    if let Err(e) = img.write_rgba8(buffer.make_mut_bytes()) {
        error!("convert frame: {e}");
    }
    Image::from_rgba8(buffer)
}

/// Converts a frame to a small thumbnail (fits 80x80).
pub fn image_to_thumbnail(img: &imagia::Image) -> Image {
    match img.resize_to_fit(THUMBNAIL_SIDE, THUMBNAIL_SIDE, imagia::ops::Filter::Bilinear) {
        Ok(thumb) => image_to_slint(&thumb),
        Err(e) => {
            error!("thumbnail: {e}");
            image_to_slint(img)
        }
    }
}

pub fn tags_model(tags: &[CoreTag]) -> ModelRc<TagItem> {
    let items: Vec<TagItem> = tags
        .iter()
        .map(|t| TagItem {
            tag: t.tag.as_str().into(),
            name: t.name.as_str().into(),
            vr: t.vr.as_str().into(),
            value: t.value.as_str().into(),
            is_private: t.is_private,
            depth: t.depth,
            is_item_header: t.is_item_header,
            is_sequence: t.is_sequence,
            is_collapsed: t.is_collapsed,
            source_index: t.source_index,
        })
        .collect();
    ModelRc::from(Rc::new(VecModel::from(items)))
}

pub fn dir_row_to_file_item(row: &DirRow) -> FileItem {
    FileItem {
        path: row.path.as_str().into(),
        sop_class: row.sop_class.as_str().into(),
        content_kind: match row.content_kind {
            CoreKind::PixelData => ContentKind::PixelData,
            CoreKind::EncapsulatedPdf => ContentKind::EncapsulatedPdf,
            CoreKind::Other => ContentKind::Other,
        },
        is_header: row.is_header,
    }
}

pub fn copy_to_clipboard(cb_opt: &mut Option<Clipboard>, text: &str) {
    if text.is_empty() {
        return;
    }
    if let Some(c) = cb_opt
        && let Err(e) = c.set_text(text)
    {
        error!("Clipboard error: {e}");
    }
}
