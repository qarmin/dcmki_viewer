use dicom::{encoding::adapters::PixelDataObject, object::DefaultDicomObject};
use dicom_dictionary_std::tags::{
    PIXEL_REPRESENTATION, PLANAR_CONFIGURATION, RESCALE_INTERCEPT, RESCALE_SLOPE, VOILUT_FUNCTION, WINDOW_CENTER,
    WINDOW_WIDTH,
};
use imagia::{
    ColorType, Image,
    dicom::{
        FrameShape, Photometric, TransferSyntax, decode_frame,
        window::{Display, Modality, Rescale, Voi, VoiFunction, Window, to_8bit},
    },
};

const SIGNED_PIXEL_REPRESENTATION: u32 = 1;
const PLANAR_BY_PLANE: u32 = 1;

fn text(obj: &DefaultDicomObject, tag: dicom::core::Tag) -> Option<String> {
    obj.get(tag)?.value().to_str().ok().map(|s| s.trim().to_string())
}

fn first_number(obj: &DefaultDicomObject, tag: dicom::core::Tag) -> Option<f64> {
    text(obj, tag)?.split('\\').next()?.trim().parse().ok()
}

fn frame_shape(obj: &DefaultDicomObject) -> Result<FrameShape, String> {
    let width = u32::from(obj.cols().ok_or("missing Columns")?);
    let height = u32::from(obj.rows().ok_or("missing Rows")?);
    let bits_stored = u8::try_from(obj.bits_stored().ok_or("missing Bits Stored")?).map_err(|e| e.to_string())?;
    let color = match obj.samples_per_pixel().unwrap_or(1) {
        1 => ColorType::Gray,
        3 => ColorType::Rgb,
        other => return Err(format!("unsupported Samples per Pixel {other}")),
    };
    let photometric = obj
        .photometric_interpretation()
        .map_or(Photometric::default_for(color), Photometric::from_dicom);
    Ok(FrameShape {
        width,
        height,
        bits_stored,
        color,
        photometric,
    })
}

fn display(obj: &DefaultDicomObject, shape: FrameShape) -> Display {
    let rescale = Rescale {
        slope: first_number(obj, RESCALE_SLOPE).unwrap_or(1.0),
        intercept: first_number(obj, RESCALE_INTERCEPT).unwrap_or(0.0),
    };
    let voi = match (first_number(obj, WINDOW_CENTER), first_number(obj, WINDOW_WIDTH)) {
        (Some(center), Some(width)) => Voi::Window(Window {
            center,
            width,
            function: text(obj, VOILUT_FUNCTION)
                .and_then(|f| VoiFunction::from_dicom(&f))
                .unwrap_or_default(),
        }),
        _ => Voi::Auto,
    };
    Display {
        signed: first_number(obj, PIXEL_REPRESENTATION).is_some_and(|v| v as u32 == SIGNED_PIXEL_REPRESENTATION),
        modality: Modality::Rescale(rescale),
        voi,
        photometric: shape.photometric,
    }
}

/// Native colour frames stored plane by plane (Planar Configuration 1) into the interleaved order imagia reads.
fn interleave(frame: &[u8], shape: FrameShape, bytes_per_sample: usize) -> Vec<u8> {
    let pixels = shape.width as usize * shape.height as usize;
    let channels = shape.color.channels();
    let plane = pixels * bytes_per_sample;
    let mut out = vec![0u8; frame.len().min(plane * channels)];
    for pixel in 0..pixels {
        for channel in 0..channels {
            let from = channel * plane + pixel * bytes_per_sample;
            let to = (pixel * channels + channel) * bytes_per_sample;
            if let (Some(src), Some(dst)) = (
                frame.get(from..from + bytes_per_sample),
                out.get_mut(to..to + bytes_per_sample),
            ) {
                dst.copy_from_slice(src);
            }
        }
    }
    out
}

/// One frame ready for display: decoded by imagia, gray frames windowed to 8 bits.
pub fn decode_display_frame(obj: &DefaultDicomObject, index: u32) -> Result<Image, String> {
    let uid = obj.transfer_syntax_uid();
    let ts = TransferSyntax::from_uid(uid).ok_or_else(|| format!("unsupported transfer syntax {uid}"))?;
    let shape = frame_shape(obj)?;
    let data = obj.frame_pixel_data(index).ok_or_else(|| format!("no frame {index}"))?;
    let planar = first_number(obj, PLANAR_CONFIGURATION).is_some_and(|v| v as u32 == PLANAR_BY_PLANE);
    let image = if planar && shape.color != ColorType::Gray && !ts.is_encapsulated() {
        let bytes_per_sample = if shape.bits_stored > 8 { 2 } else { 1 };
        decode_frame(ts, &interleave(&data, shape, bytes_per_sample), shape)
    } else {
        decode_frame(ts, &data, shape)
    }
    .map_err(|e| e.to_string())?;
    if image.color() == ColorType::Gray && image.bits() > 8 {
        to_8bit(&image, &display(obj, shape)).map_err(|e| e.to_string())
    } else if image.color() == ColorType::Gray && shape.photometric == Photometric::Monochrome1 {
        to_8bit(&image, &display(obj, shape)).map_err(|e| e.to_string())
    } else {
        Ok(image)
    }
}

#[cfg(test)]
mod tests {
    use dicom::{
        core::{DataElement, PrimitiveValue, VR, value::PixelFragmentSequence},
        object::{FileMetaTableBuilder, InMemDicomObject},
    };
    use dicom_dictionary_std::tags::{
        BITS_ALLOCATED, BITS_STORED, COLUMNS, HIGH_BIT, PHOTOMETRIC_INTERPRETATION, PIXEL_DATA, ROWS, SAMPLES_PER_PIXEL,
    };

    use super::*;

    const SIDE: u16 = 8;
    const EXPLICIT_VR_LE: &str = "1.2.840.10008.1.2.1";
    const JPEG_LS_LOSSLESS: &str = "1.2.840.10008.1.2.4.80";
    const SOP_CLASS: &str = "1.2.840.10008.5.1.4.1.1.7";
    const SOP_INSTANCE: &str = "1.2.3";

    fn gradient() -> Vec<u16> {
        (0..u32::from(SIDE) * u32::from(SIDE))
            .map(|i| (i * 60) as u16)
            .collect()
    }

    fn object(ts: &str, pixel_data: DataElement<InMemDicomObject>) -> DefaultDicomObject {
        let mut obj = InMemDicomObject::new_empty();
        for (tag, value) in [
            (ROWS, SIDE),
            (COLUMNS, SIDE),
            (SAMPLES_PER_PIXEL, 1),
            (BITS_ALLOCATED, 16),
            (BITS_STORED, 12),
            (HIGH_BIT, 11),
        ] {
            obj.put(DataElement::new(tag, VR::US, PrimitiveValue::from(value)));
        }
        obj.put(DataElement::new(
            PHOTOMETRIC_INTERPRETATION,
            VR::CS,
            PrimitiveValue::from("MONOCHROME2"),
        ));
        obj.put(pixel_data);
        obj.with_meta(
            FileMetaTableBuilder::new()
                .transfer_syntax(ts)
                .media_storage_sop_class_uid(SOP_CLASS)
                .media_storage_sop_instance_uid(SOP_INSTANCE),
        )
        .expect("file meta")
    }

    fn assert_full_range(image: &Image) {
        let pixels = image.as_u8().expect("8-bit output");
        assert_eq!(image.bits(), 8);
        assert_eq!(pixels.first(), Some(&0));
        assert_eq!(pixels.last(), Some(&255));
    }

    #[test]
    fn native_sixteen_bit_frames_are_windowed_to_eight_bits() {
        let bytes: Vec<u8> = gradient().into_iter().flat_map(u16::to_le_bytes).collect();
        let obj = object(
            EXPLICIT_VR_LE,
            DataElement::new(PIXEL_DATA, VR::OW, PrimitiveValue::from(bytes)),
        );
        assert_full_range(&decode_display_frame(&obj, 0).expect("native frame"));
    }

    #[test]
    fn encapsulated_frames_go_through_imagia() {
        let source = Image::from_samples(u32::from(SIDE), u32::from(SIDE), 12, ColorType::Gray, gradient())
            .expect("source image");
        let ts = TransferSyntax::from_uid(JPEG_LS_LOSSLESS).expect("known syntax");
        let frame = imagia::dicom::encode_frame(ts, &source).expect("encoded frame");
        let sequence = PixelFragmentSequence::new(vec![], vec![frame]);
        let obj = object(JPEG_LS_LOSSLESS, DataElement::new(PIXEL_DATA, VR::OB, sequence));
        assert_full_range(&decode_display_frame(&obj, 0).expect("encapsulated frame"));
    }
}
