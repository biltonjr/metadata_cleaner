use metadata_cleaner::{Format, GpsStatus, Inspection, clean_image, inspect_image};

const JPEG: &[u8] = include_bytes!("fixtures/rust/01-orientacion-gps.jpg");
const PNG: &[u8] = include_bytes!("fixtures/rust/02-paleta-alfa.png");
const WEBP: &[u8] = include_bytes!("fixtures/rust/06-estatico.webp");

#[test]
fn inspection_detects_categories_and_differentiates_exif_from_gps() {
    let jpeg = inspect_image(JPEG.to_vec(), Format::Jpeg).unwrap();
    assert_eq!(
        jpeg,
        Inspection {
            exif: true,
            gps: GpsStatus::Present,
            xmp: true,
            icc: true,
            comments: true,
            ..Inspection::default()
        }
    );
    let png = inspect_image(PNG.to_vec(), Format::Png).unwrap();
    assert_eq!(
        png,
        Inspection {
            xmp: true,
            png_text: true,
            ..Inspection::default()
        }
    );
    let webp = inspect_image(WEBP.to_vec(), Format::WebP).unwrap();
    assert_eq!(
        webp,
        Inspection {
            exif: true,
            xmp: true,
            ..Inspection::default()
        }
    );
}

#[test]
fn cleaned_images_have_no_recognized_metadata() {
    for (source, format) in [
        (JPEG, Format::Jpeg),
        (PNG, Format::Png),
        (WEBP, Format::WebP),
    ] {
        let cleaned = clean_image(source, format, 95).unwrap();
        assert_eq!(
            inspect_image(cleaned, format).unwrap(),
            Inspection::default()
        );
    }
}

#[test]
fn jpeg_sees_segments_after_the_image_scan() {
    let mut jpeg = clean_image(JPEG, Format::Jpeg, 95).unwrap();
    let end = jpeg.len() - 2;
    jpeg.splice(
        end..end,
        [
            &b"\xff\xfe\x00\x05abc"[..],
            &b"\xff\xed\x00\x14Photoshop 3.0\x008BIM"[..],
        ]
        .into_iter()
        .flatten()
        .copied(),
    );

    let report = inspect_image(jpeg, Format::Jpeg).unwrap();
    assert!(report.comments && report.iptc_or_photoshop);
}

#[test]
fn unreadable_exif_leaves_gps_unknown() {
    let mut jpeg = clean_image(JPEG, Format::Jpeg, 95).unwrap();
    jpeg.splice(2..2, b"\xff\xe1\x00\x09Exif\0\0?".iter().copied());
    let report = inspect_image(jpeg, Format::Jpeg).unwrap();
    assert!(report.exif);
    assert_eq!(report.gps, GpsStatus::UnreadableExif);
}
