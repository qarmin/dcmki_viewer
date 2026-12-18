//! The DICOM files both frontends are compared on and tested with: a three frame secondary capture, a CT image and one more in a subdirectory.

use std::{fs, path::Path};

use dicom::{
    core::{DataElement, PrimitiveValue, VR, value::DataSetSequence},
    dictionary_std::{tags, uids},
    object::{FileMetaTableBuilder, InMemDicomObject},
};

const SIDE: u16 = 160;
const FRAMES: u16 = 3;
const SECONDARY_CAPTURE: &str = uids::SECONDARY_CAPTURE_IMAGE_STORAGE;
const CT: &str = uids::CT_IMAGE_STORAGE;

fn text(tag: dicom::core::Tag, vr: VR, value: &str) -> DataElement<InMemDicomObject> {
    DataElement::new(tag, vr, PrimitiveValue::from(value))
}

fn number(tag: dicom::core::Tag, value: u16) -> DataElement<InMemDicomObject> {
    DataElement::new(tag, VR::US, PrimitiveValue::from(value))
}

fn pixels(frame: u16) -> Vec<u8> {
    let mut data = Vec::with_capacity(usize::from(SIDE) * usize::from(SIDE) * usize::from(FRAMES));
    for y in 0..SIDE {
        for x in 0..SIDE {
            let (dx, dy) = (i32::from(x) - 80, i32::from(y) - 80);
            let ring = (f64::from(dx * dx + dy * dy).sqrt() - f64::from(20 + frame * 12)).abs() < 5.0;
            let gradient = ((u32::from(x) + u32::from(y)) * 255 / (2 * u32::from(SIDE))) as u8;
            data.push(if ring { 240 } else { gradient / 2 });
        }
    }
    data
}

fn build(sop_class: &str, patient: &str, description: &str, frames: u16) -> InMemDicomObject {
    let referenced = InMemDicomObject::from_element_iter([
        text(tags::REFERENCED_SOP_CLASS_UID, VR::UI, CT),
        text(tags::REFERENCED_SOP_INSTANCE_UID, VR::UI, "1.2.826.0.1.3680043.8.498.1"),
    ]);
    let mut pixel_data = Vec::new();
    for frame in 0..frames {
        pixel_data.extend(pixels(frame));
    }
    InMemDicomObject::from_element_iter([
        text(tags::SOP_CLASS_UID, VR::UI, sop_class),
        text(tags::SOP_INSTANCE_UID, VR::UI, "1.2.826.0.1.3680043.8.498.2"),
        text(tags::PATIENT_NAME, VR::PN, patient),
        text(tags::PATIENT_ID, VR::LO, "FIXTURE-001"),
        text(tags::STUDY_DESCRIPTION, VR::LO, description),
        text(tags::MODALITY, VR::CS, "OT"),
        text(tags::PHOTOMETRIC_INTERPRETATION, VR::CS, "MONOCHROME2"),
        text(tags::NUMBER_OF_FRAMES, VR::IS, &frames.to_string()),
        number(tags::SAMPLES_PER_PIXEL, 1),
        number(tags::ROWS, SIDE),
        number(tags::COLUMNS, SIDE),
        number(tags::BITS_ALLOCATED, 8),
        number(tags::BITS_STORED, 8),
        number(tags::HIGH_BIT, 7),
        number(tags::PIXEL_REPRESENTATION, 0),
        DataElement::new(
            tags::REFERENCED_IMAGE_SEQUENCE,
            VR::SQ,
            DataSetSequence::from(vec![referenced]),
        ),
        text(dicom::core::Tag(0x0009, 0x0010), VR::LO, "FIXTURE PRIVATE"),
        text(dicom::core::Tag(0x0009, 0x1001), VR::LO, "private value"),
        DataElement::new(tags::PIXEL_DATA, VR::OB, PrimitiveValue::from(pixel_data)),
    ])
}

#[expect(clippy::disallowed_methods, reason = "a small fixture, the copy does not matter")]
fn write(path: &Path, sop_class: &str, object: InMemDicomObject) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let meta = FileMetaTableBuilder::new()
        .transfer_syntax(uids::EXPLICIT_VR_LITTLE_ENDIAN)
        .media_storage_sop_class_uid(sop_class)
        .media_storage_sop_instance_uid("1.2.826.0.1.3680043.8.498.2");
    object.with_meta(meta)?.write_to_file(path)?;
    Ok(())
}

/// Writes the fixture files below `out`: `multi_frame.dcm`, `single.dcm` and `nested/second.dcm`.
pub fn write_fixture(out: &Path) -> Result<(), Box<dyn std::error::Error>> {
    write(
        &out.join("multi_frame.dcm"),
        SECONDARY_CAPTURE,
        build(SECONDARY_CAPTURE, "Fixture^Multi", "Three frames", FRAMES),
    )?;
    write(&out.join("single.dcm"), CT, build(CT, "Fixture^Single", "One frame", 1))?;
    write(
        &out.join("nested/second.dcm"),
        CT,
        build(CT, "Fixture^Nested", "A file in a subdirectory", 1),
    )?;
    Ok(())
}
