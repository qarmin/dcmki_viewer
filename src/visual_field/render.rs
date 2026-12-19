use imagia::Image;

pub fn svg_to_image(svg_str: &str) -> Option<Image> {
    imagia::decode(svg_str.as_bytes())
        .map_err(|e| log::warn!("SVG render error: {e}"))
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_shapes_and_text() {
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="20"><rect width="40" height="20" fill="#fff"/><text x="2" y="15" font-size="14" fill="#000">Ab</text></svg>"##;
        let img = svg_to_image(svg).expect("svg renders");
        assert_eq!((img.width(), img.height()), (40, 20));
        let channels = img.color().channels();
        let data = img.as_u8().expect("8-bit");
        assert!(data.chunks(channels).any(|p| p[0] < 128), "text pixels drawn");
    }
}
