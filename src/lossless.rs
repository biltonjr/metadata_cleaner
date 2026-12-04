//! Remove metadata by editing the container, leaving the compressed image data untouched.

use img_parts::{
    Bytes, ImageEXIF, ImageICC, jpeg::markers, png::Png, riff::RiffContent, webp::WebP,
};

use crate::{CleanError, Format, color::is_png_color_chunk};

/// Reasons why the container cannot be cleaned without touching the pixels.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LosslessLimit {
    /// The EXIF orientation must be applied to the pixels before the EXIF block is removed.
    Orientation,
    /// The ICC profile must be converted to sRGB before it is removed.
    ColorProfile,
}

pub(crate) fn clean(input: &[u8], format: Format) -> Result<Vec<u8>, CleanError> {
    if format == Format::Heic {
        return crate::heic::clean(input);
    }
    let input = Bytes::copy_from_slice(input);
    let (output, dimensions) = match format {
        Format::Jpeg => clean_jpeg(input)?,
        Format::Png => clean_png(input)?,
        Format::WebP => clean_webp(input)?,
        Format::Heic => unreachable!(),
    };
    if dimensions.is_none() || output.is_empty() {
        return Err(CleanError::UnexpectedOutput);
    }
    Ok(output)
}

const ALPHA_FLAG: u8 = 0x10;

type Cleaned = (Vec<u8>, Option<(u32, u32)>);

fn needs_rotation(exif: &[u8]) -> bool {
    let tiff = exif.strip_prefix(b"Exif\0\0").unwrap_or(exif);
    exif::Reader::new()
        .read_raw(tiff.to_vec())
        .ok()
        .and_then(|data| {
            data.get_field(exif::Tag::Orientation, exif::In::PRIMARY)
                .and_then(|field| field.value.get_uint(0))
        })
        .is_some_and(|orientation| orientation != 1)
}

fn clean_jpeg(input: Bytes) -> Result<Cleaned, CleanError> {
    let invalid = || CleanError::UnexpectedOutput;
    let data: &[u8] = &input;
    let mut output = vec![markers::P, markers::SOI];
    let mut position = data
        .strip_prefix(&[markers::P, markers::SOI])
        .map(|_| 2)
        .ok_or_else(invalid)?;
    let mut dimensions = None;
    let mut has_scan = false;

    loop {
        // Skip fill bytes before the marker code.
        if data.get(position) != Some(&markers::P) {
            return Err(invalid());
        }
        while data.get(position + 1) == Some(&markers::P) {
            position += 1;
        }
        let marker = *data.get(position + 1).ok_or_else(invalid)?;
        position += 2;

        match marker {
            markers::EOI if dimensions.is_some() && has_scan => {
                output.extend_from_slice(&[markers::P, markers::EOI]);
                return Ok((output, dimensions));
            }
            0x01 => {
                output.extend_from_slice(&[markers::P, marker]);
                continue;
            }
            0x00 | markers::RST0..=markers::RST7 | markers::SOI | markers::EOI => {
                return Err(invalid());
            }
            _ => {}
        }

        let length = usize::from(u16::from_be_bytes(
            *data
                .get(position..)
                .and_then(<[u8]>::first_chunk::<2>)
                .ok_or_else(invalid)?,
        ));
        let end = position
            .checked_add(length)
            .filter(|&end| length >= 2 && end <= data.len())
            .ok_or_else(invalid)?;
        let payload = &data[position + 2..end];
        let keep = match marker {
            markers::APP1 if payload.starts_with(b"Exif\0\0") && needs_rotation(payload) => {
                return Err(CleanError::LosslessUnavailable(LosslessLimit::Orientation));
            }
            markers::APP2 if payload.starts_with(b"ICC_PROFILE\0") => {
                return Err(CleanError::LosslessUnavailable(LosslessLimit::ColorProfile));
            }
            // JFIF carries only the pixel density. JFXX can hold a thumbnail.
            markers::APP0 => payload.starts_with(b"JFIF\0"),
            // Adobe APP14 tells decoders how to interpret the color components.
            markers::APP14 => payload.starts_with(b"Adobe") && payload.len() == 12,
            markers::APP1..=markers::APP15 | markers::COM => false,
            _ => true,
        };
        if matches!(marker, markers::SOF0..=markers::SOF3 | markers::SOF5..=markers::SOF7
            | markers::SOF9..=markers::SOF11 | markers::SOF13..=markers::SOF15)
        {
            let size = payload.get(1..5).ok_or_else(invalid)?;
            dimensions = Some((
                u32::from(u16::from_be_bytes([size[2], size[3]])),
                u32::from(u16::from_be_bytes([size[0], size[1]])),
            ));
        }
        if keep {
            output.extend_from_slice(&[markers::P, marker]);
            output.extend_from_slice(&data[position..end]);
        }
        position = end;

        if marker == markers::SOS {
            has_scan = true;
            // Entropy-coded data ends at the next marker that is not a stuffed byte or restart.
            let start = position;
            loop {
                let offset = data[position..]
                    .iter()
                    .position(|&byte| byte == markers::P)
                    .ok_or_else(invalid)?;
                position += offset;
                match *data.get(position + 1).ok_or_else(invalid)? {
                    0x00 | markers::RST0..=markers::RST7 => position += 2,
                    markers::P => position += 1,
                    _ => break,
                }
            }
            output.extend_from_slice(&data[start..position]);
        }
    }
}

fn clean_png(input: Bytes) -> Result<Cleaned, CleanError> {
    let mut png = Png::from_bytes(input)?;
    if png.chunk_by_type(*b"acTL").is_some() {
        return Err(CleanError::UnsupportedAnimation);
    }
    if png.icc_profile().is_some() || png.chunk_by_type(*b"iCCP").is_some() {
        return Err(CleanError::LosslessUnavailable(LosslessLimit::ColorProfile));
    }
    if png.exif().is_some_and(|exif| needs_rotation(&exif)) {
        return Err(CleanError::LosslessUnavailable(LosslessLimit::Orientation));
    }
    let dimensions = png.dimensions();
    png.chunks_mut().retain(|chunk| {
        matches!(
            &chunk.kind(),
            b"IHDR" | b"PLTE" | b"tRNS" | b"IDAT" | b"IEND"
        ) || is_png_color_chunk(&chunk.kind(), chunk.contents().len())
    });
    Ok((png.encoder().bytes().to_vec(), dimensions))
}

fn clean_webp(input: Bytes) -> Result<Cleaned, CleanError> {
    let mut webp = WebP::from_bytes(input)?;
    if webp.has_chunk(*b"ANIM") || webp.has_chunk(*b"ANMF") {
        return Err(CleanError::UnsupportedAnimation);
    }
    if webp.has_chunk(*b"ICCP") {
        return Err(CleanError::LosslessUnavailable(LosslessLimit::ColorProfile));
    }
    if webp.chunks_by_id(*b"EXIF").any(|chunk| {
        chunk
            .content()
            .data()
            .is_some_and(|data| needs_rotation(data))
    }) {
        return Err(CleanError::LosslessUnavailable(LosslessLimit::Orientation));
    }
    let dimensions = webp.dimensions();
    webp.chunks_mut().retain(|chunk| {
        matches!(&chunk.id(), b"VP8X" | b"VP8 " | b"VP8L" | b"ALPH")
            && !matches!(chunk.content(), RiffContent::List { .. })
    });
    // The extended header flags announce chunks that were just removed. Keep only alpha.
    for chunk in webp.chunks_mut() {
        if chunk.id() == *b"VP8X"
            && let RiffContent::Data(data) = chunk.content_mut()
            && !data.is_empty()
        {
            let mut header = data.to_vec();
            header[0] &= ALPHA_FLAG;
            *data = header.into();
        }
    }
    Ok((webp.encoder().bytes().to_vec(), dimensions))
}
