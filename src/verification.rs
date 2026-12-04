use img_parts::{
    Bytes,
    jpeg::{Jpeg, JpegSegment, markers},
    png::Png,
    webp::WebP,
};

use crate::{CleanError, Format, color::is_png_color_chunk};

/// Check the container and the allowed encoding data without decoding the pixels again.
pub(crate) fn verify(
    output: Vec<u8>,
    format: Format,
    dimensions: (u32, u32),
) -> Result<Vec<u8>, CleanError> {
    let output = Bytes::from(output);
    let valid = match format {
        Format::Jpeg => verify_jpeg(&output, dimensions)?,
        Format::Png => verify_png(&output, dimensions)?,
        Format::WebP => verify_webp(&output, dimensions)?,
        Format::Heic => return Err(CleanError::LosslessOnly),
    };
    if !valid {
        return Err(CleanError::UnexpectedOutput);
    }
    Ok(output.into())
}

fn verify_webp(output: &Bytes, dimensions: (u32, u32)) -> img_parts::Result<bool> {
    let webp = WebP::from_bytes(output.clone())?;
    Ok(webp.dimensions() == Some(dimensions)
        && usize::try_from(webp.len()) == Ok(output.len())
        && webp
            .chunks()
            .iter()
            .all(|chunk| matches!(&chunk.id(), b"VP8 " | b"VP8L" | b"VP8X" | b"ALPH"))
        && (webp.has_chunk(*b"VP8 ") || webp.has_chunk(*b"VP8L")))
}

fn verify_jpeg(output: &Bytes, dimensions: (u32, u32)) -> img_parts::Result<bool> {
    let jpeg = Jpeg::from_bytes(output.clone())?;
    if jpeg.dimensions().map(|(w, h)| (u32::from(w), u32::from(h))) != Some(dimensions) {
        return Ok(false);
    }
    let segments = jpeg.segments();
    if !segments.iter().all(|segment| match segment.marker() {
        markers::APP0 => {
            let data = segment.contents();
            data.len() == 14 && data.starts_with(b"JFIF\0") && data.ends_with(&[0, 0])
        }
        markers::SOF0 | markers::DHT | markers::DQT | markers::SOS => true,
        _ => false,
    }) || segments.last().map(JpegSegment::marker) != Some(markers::SOS)
    {
        return Ok(false);
    }

    // The encoder writes a single baseline scan. FF bytes in its entropy data are escaped.
    let header_len = 2 + segments.iter().map(JpegSegment::len).sum::<usize>();
    let Some(entropy) = output
        .get(header_len..)
        .and_then(|scan| scan.strip_suffix(&[0xff, markers::EOI]))
    else {
        return Ok(false);
    };
    Ok(!entropy.is_empty()
        && entropy.last() != Some(&0xff)
        && entropy
            .windows(2)
            .all(|pair| pair[0] != 0xff || pair[1] == 0))
}

fn verify_png(output: &Bytes, dimensions: (u32, u32)) -> img_parts::Result<bool> {
    let png = Png::from_bytes(output.clone())?;
    let chunks = png.chunks();
    Ok(png.dimensions() == Some(dimensions)
        && png.len() == output.len()
        && chunks.last().map(|chunk| chunk.kind()) == Some(*b"IEND")
        && png.chunk_by_type(*b"IDAT").is_some()
        && chunks.iter().all(|chunk| {
            matches!(
                &chunk.kind(),
                b"IHDR" | b"PLTE" | b"tRNS" | b"IDAT" | b"IEND"
            ) || is_png_color_chunk(&chunk.kind(), chunk.contents().len())
        }))
}
