use metadata_cleaner::{
    CleanError, Format, GpsStatus, clean_image, clean_image_lossless, inspect_image,
};

const REAL: &[u8] = include_bytes!("fixtures/rust/07-exif.heic");

const IMAGE: &[u8] = b"<<primary hevc payload 0123456789>>";
const THUMB: &[u8] = b"<<thumbnail hevc payload>>";
const XMP: &[u8] = b"<x:xmpmeta>secret-author</x:xmpmeta>";

fn boxed(kind: &[u8; 4], payload: &[u8]) -> Vec<u8> {
    let mut bytes = ((payload.len() + 8) as u32).to_be_bytes().to_vec();
    bytes.extend_from_slice(kind);
    bytes.extend_from_slice(payload);
    bytes
}

fn full(kind: &[u8; 4], version: u8, payload: &[u8]) -> Vec<u8> {
    let mut body = vec![version, 0, 0, 0];
    body.extend_from_slice(payload);
    boxed(kind, &body)
}

fn infe(id: u16, kind: &[u8; 4], content_type: &[u8]) -> Vec<u8> {
    let mut body = id.to_be_bytes().to_vec();
    body.extend_from_slice(&[0, 0]);
    body.extend_from_slice(kind);
    body.push(0);
    if !content_type.is_empty() {
        body.extend_from_slice(content_type);
        body.push(0);
    }
    full(b"infe", 2, &body)
}

/// Big-endian TIFF whose IFD0 points to a GPS IFD.
fn gps_exif() -> Vec<u8> {
    let mut tiff = b"MM\0\x2a\0\0\0\x08".to_vec();
    tiff.extend_from_slice(&[0, 1, 0x88, 0x25, 0, 4, 0, 0, 0, 1, 0, 0, 0, 26, 0, 0, 0, 0]);
    tiff.extend_from_slice(&[0, 1, 0, 0, 0, 1, 0, 0, 0, 4, 2, 3, 0, 0, 0, 0, 0, 0]);
    let mut item = vec![0, 0, 0, 0];
    item.extend_from_slice(&tiff);
    item
}

/// Primary image, Exif, XMP and a thumbnail stored after the metadata in `mdat`.
fn heic(with_free: bool) -> Vec<u8> {
    let exif = gps_exif();
    let build = |offsets: [u32; 4]| {
        let items = [
            (1u16, offsets[0], IMAGE.len()),
            (2, offsets[1], exif.len()),
            (3, offsets[2], XMP.len()),
            (4, offsets[3], THUMB.len()),
        ];
        let mut iloc = vec![0x44, 0x00, 0, 4];
        for (id, offset, length) in items {
            iloc.extend_from_slice(&id.to_be_bytes());
            iloc.extend_from_slice(&[0, 0, 0, 0, 0, 1]);
            iloc.extend_from_slice(&offset.to_be_bytes());
            iloc.extend_from_slice(&(length as u32).to_be_bytes());
        }
        let mut iinf = vec![0, 4];
        for entry in [
            infe(1, b"hvc1", b""),
            infe(2, b"Exif", b""),
            infe(3, b"mime", b"application/rdf+xml"),
            infe(4, b"hvc1", b""),
        ] {
            iinf.extend(entry);
        }
        let reference = |kind: &[u8; 4], from: u16| {
            boxed(kind, &[&from.to_be_bytes()[..], &[0, 1, 0, 1]].concat())
        };
        let iref: Vec<u8> = [
            reference(b"cdsc", 2),
            reference(b"cdsc", 3),
            reference(b"thmb", 4),
        ]
        .concat();
        let ipco = boxed(
            b"ipco",
            &[
                boxed(b"ispe", &[0; 12]),
                boxed(b"colr", b"nclx\0\x01\0\x0d\0\x06\x80"),
            ]
            .concat(),
        );
        let ipma = full(
            b"ipma",
            0,
            &[0, 0, 0, 3, 0, 1, 2, 1, 2, 0, 3, 1, 1, 0, 4, 1, 1],
        );
        let mut meta = Vec::new();
        meta.extend(full(b"hdlr", 0, &[0; 20]));
        meta.extend(full(b"pitm", 0, &[0, 1]));
        meta.extend(full(b"iloc", 1, &iloc));
        meta.extend(full(b"iinf", 0, &iinf));
        meta.extend(full(b"iref", 0, &iref));
        meta.extend(boxed(b"iprp", &[ipco, ipma].concat()));
        full(b"meta", 0, &meta)
    };
    let ftyp = boxed(b"ftyp", b"heic\0\0\0\0mif1heic");
    let free = if with_free {
        boxed(b"free", &[0; 24])
    } else {
        Vec::new()
    };
    let start = (ftyp.len() + build([0; 4]).len() + free.len() + 8) as u32;
    let mut offsets = [start; 4];
    offsets[1] = offsets[0] + IMAGE.len() as u32;
    offsets[2] = offsets[1] + exif.len() as u32;
    offsets[3] = offsets[2] + XMP.len() as u32;
    let payload = [IMAGE, &exif, XMP, THUMB].concat();
    [ftyp, build(offsets), free, boxed(b"mdat", &payload)].concat()
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

#[test]
fn exif_and_xmp_are_cut_and_the_other_items_keep_their_bytes() {
    for with_free in [false, true] {
        let input = heic(with_free);
        let before = inspect_image(input.clone(), Format::Heic).unwrap();
        assert!(before.exif && before.xmp);
        assert_eq!(before.gps, GpsStatus::Present);

        let output = clean_image_lossless(&input, Format::Heic).unwrap();
        assert!(output.len() < input.len());
        assert!(find(&output, b"secret-author").is_none());
        assert!(find(&output, b"Exif").is_none() && find(&output, b"mime").is_none());
        // The thumbnail moved forward, and the cleaner already checked its offset.
        assert!(find(&output, IMAGE).is_some() && find(&output, THUMB).is_some());
        assert!(find(&input, THUMB).unwrap() > find(&output, THUMB).unwrap());
        assert!(find(&output, b"free").is_none());

        let after = inspect_image(output.clone(), Format::Heic).unwrap();
        assert!(!after.exif && !after.xmp && !after.icc);
        assert_eq!(after.gps, GpsStatus::Absent);
        // Cleaning twice changes nothing.
        assert_eq!(clean_image_lossless(&output, Format::Heic).unwrap(), output);
    }
}

#[test]
fn a_real_heic_loses_its_exif() {
    assert!(inspect_image(REAL.to_vec(), Format::Heic).unwrap().exif);
    let output = clean_image_lossless(REAL, Format::Heic).unwrap();
    assert!(output.len() < REAL.len());
    assert!(!inspect_image(output, Format::Heic).unwrap().exif);
}

#[test]
fn invalid_and_unsupported_containers_are_rejected() {
    assert!(matches!(
        clean_image(REAL, Format::Heic, 90),
        Err(CleanError::LosslessOnly)
    ));
    let input = heic(false);
    for length in [0, 7, 20, input.len() - 1] {
        assert!(
            clean_image_lossless(&input[..length], Format::Heic).is_err(),
            "{length}"
        );
    }
    let mut other_brand = input.clone();
    other_brand[8..12].copy_from_slice(b"isom");
    other_brand[16..24].copy_from_slice(b"isomisom");
    assert!(matches!(
        clean_image_lossless(&other_brand, Format::Heic),
        Err(CleanError::InvalidContainer)
    ));
    let mut with_movie = input;
    with_movie.extend(boxed(b"moov", &[]));
    assert!(matches!(
        clean_image_lossless(&with_movie, Format::Heic),
        Err(CleanError::UnsupportedContainer(_))
    ));
}
