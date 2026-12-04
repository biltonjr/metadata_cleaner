use image::{ImageEncoder, ImageFormat, codecs::jpeg::JpegEncoder};
use img_parts::{
    jpeg::{Jpeg, JpegSegment, markers},
    png::Png,
    webp::WebP,
};
use metadata_cleaner::{
    CleanError, Format, GpsStatus, LosslessLimit, clean_image_lossless, inspect_image,
};

const JPEG_ROTATED: &[u8] = include_bytes!("fixtures/rust/01-orientacion-gps.jpg");
const PNG: &[u8] = include_bytes!("fixtures/rust/02-paleta-alfa.png");
const APNG: &[u8] = include_bytes!("fixtures/rust/03-animado.png");
const ANIMATED_WEBP: &[u8] = include_bytes!("fixtures/rust/04-animado.webp");
const BROKEN_JPEG: &[u8] = include_bytes!("fixtures/rust/05-danado.jpg");
const WEBP: &[u8] = include_bytes!("fixtures/rust/06-estatico.webp");

fn jpeg_with_metadata() -> Vec<u8> {
    let pixels: Vec<u8> = (0..16 * 16 * 3).map(|i| (i * 7 % 251) as u8).collect();
    let mut encoded = Vec::new();
    JpegEncoder::new_with_quality(&mut encoded, 90)
        .write_image(&pixels, 16, 16, image::ExtendedColorType::Rgb8)
        .unwrap();
    let mut jpeg = Jpeg::from_bytes(encoded.into()).unwrap();
    let extra = [
        (markers::APP1, &b"Exif\0\0not a tiff"[..]),
        (markers::APP1, b"http://ns.adobe.com/xap/1.0/\0<x/>"),
        (markers::APP13, b"Photoshop 3.0\0abc"),
        (markers::APP0 + 1, b"JFXX\0thumbnail"),
        (markers::COM, b"secreto"),
    ];
    for (position, (marker, contents)) in extra.into_iter().enumerate() {
        jpeg.segments_mut().insert(
            1 + position,
            JpegSegment::new_with_contents(marker, contents.to_vec().into()),
        );
    }
    jpeg.encoder().bytes().to_vec()
}

fn decode(bytes: &[u8], format: ImageFormat) -> image::RgbaImage {
    image::load_from_memory_with_format(bytes, format)
        .unwrap()
        .into_rgba8()
}

#[test]
fn jpeg_keeps_the_exact_scan_and_removes_every_metadata_segment() {
    let input = jpeg_with_metadata();
    assert!(inspect_image(input.clone(), Format::Jpeg).unwrap().xmp);

    let output = clean_image_lossless(&input, Format::Jpeg).unwrap();
    assert!(output.len() < input.len());
    assert_eq!(
        decode(&output, ImageFormat::Jpeg),
        decode(&input, ImageFormat::Jpeg)
    );

    let (before, after) = (
        Jpeg::from_bytes(input.into()).unwrap(),
        Jpeg::from_bytes(output.clone().into()).unwrap(),
    );
    let image_data = |jpeg: &Jpeg| {
        jpeg.segments()
            .iter()
            .filter(|segment| matches!(segment.marker(), 0xc0..=0xc2 | 0xc4 | 0xdb))
            .map(|segment| (segment.marker(), segment.contents().to_vec()))
            .collect::<Vec<_>>()
    };
    assert_eq!(image_data(&before), image_data(&after));
    assert!(
        after
            .segments()
            .iter()
            .all(|segment| !matches!(segment.marker(), 0xe1..=0xef | 0xfe))
    );

    let report = inspect_image(output, Format::Jpeg).unwrap();
    assert!(!report.exif && !report.xmp && !report.iptc_or_photoshop && !report.comments);
    assert_eq!(report.gps, GpsStatus::Absent);
}

#[test]
fn png_keeps_idat_bytes_and_drops_text_chunks() {
    let output = clean_image_lossless(PNG, Format::Png).unwrap();
    assert!(output.len() < PNG.len());
    assert_eq!(
        decode(&output, ImageFormat::Png),
        decode(PNG, ImageFormat::Png)
    );

    let (before, after) = (
        Png::from_bytes(PNG.to_vec().into()).unwrap(),
        Png::from_bytes(output.clone().into()).unwrap(),
    );
    let idat = |png: &Png| {
        png.chunks()
            .iter()
            .filter(|chunk| chunk.kind() == *b"IDAT")
            .map(|chunk| chunk.contents().to_vec())
            .collect::<Vec<_>>()
    };
    assert_eq!(idat(&before), idat(&after));
    assert_eq!(
        after.chunk_by_type(*b"PLTE"),
        before.chunk_by_type(*b"PLTE")
    );
    assert!(!inspect_image(output, Format::Png).unwrap().png_text);
}

#[test]
fn webp_keeps_the_bitstream_and_alpha_and_drops_exif_and_xmp() {
    let output = clean_image_lossless(WEBP, Format::WebP).unwrap();
    assert!(output.len() < WEBP.len());
    assert_eq!(
        decode(&output, ImageFormat::WebP),
        decode(WEBP, ImageFormat::WebP)
    );

    let (before, after) = (
        WebP::from_bytes(WEBP.to_vec().into()).unwrap(),
        WebP::from_bytes(output.clone().into()).unwrap(),
    );
    for kind in [*b"VP8 ", *b"VP8L", *b"ALPH"] {
        assert_eq!(
            before.chunk_by_id(kind).map(|chunk| chunk.content().data()),
            after.chunk_by_id(kind).map(|chunk| chunk.content().data()),
            "{kind:?}"
        );
    }
    let report = inspect_image(output, Format::WebP).unwrap();
    assert!(!report.exif && !report.xmp && !report.icc);
}

#[test]
fn images_that_need_pixel_changes_are_reported_instead_of_altered() {
    assert!(matches!(
        clean_image_lossless(JPEG_ROTATED, Format::Jpeg),
        Err(CleanError::LosslessUnavailable(LosslessLimit::Orientation))
    ));

    let profile = moxcms::ColorProfile::new_display_p3().encode().unwrap();
    let mut with_profile = Vec::new();
    let mut encoder = image::codecs::png::PngEncoder::new(&mut with_profile);
    encoder.set_icc_profile(profile).unwrap();
    encoder
        .write_image(&[1, 2, 3, 255], 1, 1, image::ExtendedColorType::Rgba8)
        .unwrap();
    assert!(matches!(
        clean_image_lossless(&with_profile, Format::Png),
        Err(CleanError::LosslessUnavailable(LosslessLimit::ColorProfile))
    ));
}

#[test]
fn animations_and_broken_files_fail_without_output() {
    for (source, format) in [(APNG, Format::Png), (ANIMATED_WEBP, Format::WebP)] {
        assert!(matches!(
            clean_image_lossless(source, format),
            Err(CleanError::UnsupportedAnimation)
        ));
    }
    assert!(clean_image_lossless(BROKEN_JPEG, Format::Jpeg).is_err());
}

#[test]
fn jpeg_drops_metadata_after_the_scan_and_trailing_data() {
    let clean = clean_image_lossless(&jpeg_with_metadata(), Format::Jpeg).unwrap();
    let eoi = clean.len() - 2;
    assert_eq!(&clean[eoi..], [0xff, 0xd9]);

    let mut input = clean[..eoi].to_vec();
    input.extend_from_slice(&[0xff, 0xe1, 0x00, 0x08]);
    input.extend_from_slice(b"Exif\0\0");
    input.extend_from_slice(&[0xff, 0xfe, 0x00, 0x05, b'a', b'b', b'c', 0xff, 0xd9]);
    input.extend_from_slice(b"datos ocultos al final");
    assert!(inspect_image(input.clone(), Format::Jpeg).unwrap().exif);

    assert_eq!(clean_image_lossless(&input, Format::Jpeg).unwrap(), clean);
}
