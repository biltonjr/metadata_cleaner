use img_parts::{Bytes, jpeg::markers, png::Png, webp::WebP};
use thiserror::Error;

use crate::Format;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum GpsStatus {
    #[default]
    Absent,
    Present,
    UnreadableExif,
}

/// Recognized metadata categories, without their embedded values.
#[derive(Debug, Default, Eq, PartialEq)]
pub struct Inspection {
    pub exif: bool,
    pub gps: GpsStatus,
    pub iptc_or_photoshop: bool,
    pub xmp: bool,
    pub icc: bool,
    pub comments: bool,
    pub png_text: bool,
}

#[derive(Debug, Error)]
pub enum InspectError {
    #[error("No se pudo leer el contenedor: {0}")]
    Container(#[from] img_parts::Error),
    #[error("El contenedor de la imagen está incompleto o tiene una estructura inválida")]
    InvalidStructure,
}

/// Inspect container metadata without decoding pixels, including animated images.
pub fn inspect_image(input: Vec<u8>, format: Format) -> Result<Inspection, InspectError> {
    match format {
        Format::Jpeg => inspect_jpeg(&input),
        Format::Png => inspect_png(input.into()),
        Format::WebP => inspect_webp(input.into()),
        Format::Heic => inspect_heic(&input),
    }
}

impl Inspection {
    fn read_exif(&mut self, payload: &[u8]) {
        self.exif = true;
        if self.gps == GpsStatus::Present {
            return;
        }
        let tiff = payload.strip_prefix(b"Exif\0\0").unwrap_or(payload);
        match exif::Reader::new().read_raw(tiff.to_vec()) {
            Ok(data) => {
                if data
                    .fields()
                    .any(|field| field.tag.context() == exif::Context::Gps)
                {
                    self.gps = GpsStatus::Present;
                }
            }
            Err(_) => self.gps = GpsStatus::UnreadableExif,
        }
    }
}

fn inspect_jpeg(input: &[u8]) -> Result<Inspection, InspectError> {
    let invalid = || InspectError::InvalidStructure;
    let mut bytes = input
        .strip_prefix(&[markers::P, markers::SOI])
        .ok_or_else(invalid)?;
    let mut report = Inspection::default();
    let mut has_frame = false;
    let mut has_scan = false;
    let mut in_scan = false;

    loop {
        // In a scan, unescaped FF bytes delimit markers. Metadata can follow a scan.
        if in_scan {
            let offset = bytes
                .iter()
                .position(|&byte| byte == markers::P)
                .ok_or_else(invalid)?;
            bytes = &bytes[offset..];
        }
        let remainder = bytes.strip_prefix(&[markers::P]).ok_or_else(invalid)?;
        let offset = remainder
            .iter()
            .position(|&byte| byte != markers::P)
            .ok_or_else(invalid)?;
        let (&marker, rest) = remainder[offset..].split_first().ok_or_else(invalid)?;
        bytes = rest;

        match marker {
            markers::EOI if has_frame && has_scan => return Ok(report),
            0x00 | markers::RST0..=markers::RST7 if in_scan => continue,
            0x01 => continue,
            0x00 | markers::RST0..=markers::RST7 | markers::SOI | markers::EOI => {
                return Err(invalid());
            }
            _ => {}
        }

        let length = usize::from(u16::from_be_bytes(
            *bytes.first_chunk::<2>().ok_or_else(invalid)?,
        ));
        if length < 2 {
            return Err(invalid());
        }
        let (segment, rest) = bytes.split_at_checked(length).ok_or_else(invalid)?;
        let payload = &segment[2..];
        bytes = rest;
        match marker {
            markers::APP1 if payload.starts_with(b"Exif\0\0") => report.read_exif(payload),
            markers::APP1 => {
                report.xmp |= payload.starts_with(b"http://ns.adobe.com/xap/1.0/\0")
                    || payload.starts_with(b"http://ns.adobe.com/xmp/extension/\0");
            }
            markers::APP2 => report.icc |= payload.starts_with(b"ICC_PROFILE\0"),
            markers::APP13 => report.iptc_or_photoshop |= payload.starts_with(b"Photoshop 3.0\0"),
            markers::COM => report.comments = true,
            markers::SOF0..=markers::SOF3
            | markers::SOF5..=markers::SOF7
            | markers::SOF9..=markers::SOF11
            | markers::SOF13..=markers::SOF15 => {
                has_frame = true;
            }
            markers::SOS => has_scan = true,
            _ => {}
        }
        in_scan = marker == markers::SOS || (in_scan && marker == markers::DNL);
    }
}

fn inspect_png(input: Bytes) -> Result<Inspection, InspectError> {
    let png = Png::from_bytes(input)?;
    if png.dimensions().is_none()
        || png.chunk_by_type(*b"IDAT").is_none()
        || png.chunk_by_type(*b"IEND").is_none()
    {
        return Err(InspectError::InvalidStructure);
    }

    let mut report = Inspection::default();
    for chunk in png.chunks() {
        match &chunk.kind() {
            b"eXIf" => report.read_exif(chunk.contents()),
            b"iCCP" => report.icc = true,
            b"tEXt" | b"zTXt" | b"iTXt" => {
                report.png_text = true;
                // PNG text keywords precede the first NUL even when the text is compressed.
                if let Some(end) = chunk.contents().iter().position(|&byte| byte == 0) {
                    let keyword = &chunk.contents()[..end];
                    report.xmp |= keyword.eq_ignore_ascii_case(b"XML:com.adobe.xmp");
                    report.iptc_or_photoshop |= keyword
                        .eq_ignore_ascii_case(b"Raw profile type iptc")
                        || keyword.eq_ignore_ascii_case(b"Raw profile type 8bim");
                    report.comments |= keyword.eq_ignore_ascii_case(b"Comment");
                }
            }
            _ => {}
        }
    }
    Ok(report)
}

fn inspect_heic(input: &[u8]) -> Result<Inspection, InspectError> {
    let heif = crate::heic::Heif::parse(input).map_err(|_| InspectError::InvalidStructure)?;
    let metadata = heif.metadata();
    let mut report = Inspection {
        xmp: metadata.xmp,
        icc: metadata.icc,
        ..Inspection::default()
    };
    for exif in &metadata.exif {
        match exif {
            Some(tiff) => report.read_exif(tiff),
            None => {
                report.exif = true;
                if report.gps != GpsStatus::Present {
                    report.gps = GpsStatus::UnreadableExif;
                }
            }
        }
    }
    Ok(report)
}

fn inspect_webp(input: Bytes) -> Result<Inspection, InspectError> {
    let webp = WebP::from_bytes(input)?;
    if webp.dimensions().is_none()
        || ![*b"VP8 ", *b"VP8L", *b"ANMF"]
            .into_iter()
            .any(|kind| webp.has_chunk(kind))
    {
        return Err(InspectError::InvalidStructure);
    }

    let mut report = Inspection {
        icc: webp.has_chunk(*b"ICCP"),
        xmp: webp.has_chunk(*b"XMP "),
        exif: webp.has_chunk(*b"EXIF"),
        ..Inspection::default()
    };
    for chunk in webp.chunks_by_id(*b"EXIF") {
        if let Some(payload) = chunk.content().data() {
            report.read_exif(payload);
        } else if report.gps != GpsStatus::Present {
            report.gps = GpsStatus::UnreadableExif;
        }
    }
    Ok(report)
}
