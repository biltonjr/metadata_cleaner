use image::{ImageFormat, Rgba};
use img_parts::{jpeg::Jpeg, png::Png, webp::WebP};
use metadata_cleaner::{CleanError, Format, clean_image};

const JPEG: &[u8] = include_bytes!("fixtures/rust/01-orientacion-gps.jpg");
const PNG: &[u8] = include_bytes!("fixtures/rust/02-paleta-alfa.png");
const APNG: &[u8] = include_bytes!("fixtures/rust/03-animado.png");
const ANIMATED_WEBP: &[u8] = include_bytes!("fixtures/rust/04-animado.webp");
const BROKEN_JPEG: &[u8] = include_bytes!("fixtures/rust/05-danado.jpg");
const WEBP: &[u8] = include_bytes!("fixtures/rust/06-estatico.webp");

#[test]
fn jpeg_applies_exif_orientation_and_removes_metadata() {
    let output = clean_image(JPEG, Format::Jpeg, 95).unwrap();
    let pixels = image::load_from_memory_with_format(&output, ImageFormat::Jpeg)
        .unwrap()
        .into_rgb8();
    assert_eq!(pixels.dimensions(), (32, 48));

    for ((x, y), expected) in [
        ((8, 8), [0, 0, 255]),
        ((24, 8), [255, 0, 0]),
        ((8, 36), [255, 255, 0]),
        ((24, 36), [0, 255, 0]),
    ] {
        for (actual, expected) in pixels.get_pixel(x, y).0.into_iter().zip(expected) {
            assert!(actual.abs_diff(expected) <= 24, "diferencia en ({x}, {y})");
        }
    }

    let jpeg = Jpeg::from_bytes(output.into()).unwrap();
    // APP1 through APP15 include EXIF, XMP, ICC and IPTC. COM carries comments.
    assert!(
        jpeg.segments()
            .iter()
            .all(|segment| !matches!(segment.marker(), 0xe1..=0xef | 0xfe))
    );
}

#[test]
fn png_preserves_indexed_colors_and_alpha_without_text() {
    let output = clean_image(PNG, Format::Png, 95).unwrap();
    let pixels = image::load_from_memory_with_format(&output, ImageFormat::Png)
        .unwrap()
        .into_rgba8();
    let red = Rgba([255, 0, 0, 0]);
    let green = Rgba([0, 255, 0, 128]);
    let blue = Rgba([0, 0, 255, 255]);
    assert_eq!(pixels.dimensions(), (3, 2));
    assert!(
        pixels
            .pixels()
            .copied()
            .eq([red, green, blue, blue, red, green])
    );

    let png = Png::from_bytes(output.into()).unwrap();
    for kind in [*b"tEXt", *b"iTXt", *b"zTXt", *b"iCCP", *b"eXIf"] {
        assert!(png.chunk_by_type(kind).is_none(), "{kind:?}");
    }
}

#[test]
fn animations_are_reported_without_cleaned_bytes() {
    for (source, format) in [(APNG, Format::Png), (ANIMATED_WEBP, Format::WebP)] {
        assert!(matches!(
            clean_image(source, format, 95),
            Err(CleanError::UnsupportedAnimation)
        ));
    }
}

#[test]
fn webp_honors_quality_and_preserves_alpha_without_metadata() {
    let high_quality = clean_image(WEBP, Format::WebP, 95).unwrap();
    let low_quality = clean_image(WEBP, Format::WebP, 25).unwrap();
    assert_ne!(high_quality, low_quality);

    for output in [high_quality, low_quality] {
        let pixels = image::load_from_memory_with_format(&output, ImageFormat::WebP)
            .unwrap()
            .into_rgba8();
        assert_eq!(pixels.dimensions(), (8, 6));
        assert!(
            pixels
                .enumerate_pixels()
                .all(|(x, _, pixel)| { pixel.0[3] == if x < 4 { 64 } else { 255 } })
        );

        let webp = WebP::from_bytes(output.into()).unwrap();
        for kind in [*b"EXIF", *b"XMP ", *b"ICCP"] {
            assert!(!webp.has_chunk(kind), "{kind:?}");
        }
    }
}

#[test]
fn invalid_image_and_invalid_quality_are_distinct_errors() {
    assert!(matches!(
        clean_image(BROKEN_JPEG, Format::Jpeg, 95),
        Err(CleanError::Image(_))
    ));
    for quality in [0, 101] {
        assert!(matches!(
            clean_image(JPEG, Format::Jpeg, quality),
            Err(CleanError::InvalidQuality)
        ));
    }
}
