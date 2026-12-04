use image::{ColorType, DynamicImage, ImageBuffer, Limits};
use moxcms::{CmsError, ColorProfile, DataColorSpace, Layout};

use crate::CleanError;

// PNG signature, plus the IHDR length, type, 13-byte payload and CRC.
const PNG_HEADER_END: usize = 8 + 4 + 4 + 13 + 4;

/// Preserve the fixed-size color signaling used by PNGs without an ICC profile.
pub(crate) fn copy_png_color_chunks(input: &[u8], output: &mut Vec<u8>) {
    let Some(mut remaining) = input.get(PNG_HEADER_END..) else {
        return;
    };
    let mut color_chunks = Vec::new();
    while let Some(header) = remaining.first_chunk::<8>() {
        let (length, kind) = header.split_at(4);
        if kind == b"IDAT" || kind == b"IEND" {
            break;
        }
        let length = u32::from_be_bytes(length.try_into().unwrap()) as usize;
        let Some(chunk_size) = length.checked_add(12) else {
            break;
        };
        let Some((chunk, rest)) = remaining.split_at_checked(chunk_size) else {
            break;
        };
        if is_png_color_chunk(kind, length) {
            color_chunks.extend_from_slice(chunk);
        }
        remaining = rest;
    }
    output.splice(PNG_HEADER_END..PNG_HEADER_END, color_chunks);
}

pub(crate) fn is_png_color_chunk(kind: &[u8], length: usize) -> bool {
    matches!(
        (kind, length),
        (b"gAMA" | b"cICP", 4) | (b"cHRM", 32) | (b"sRGB", 1)
    )
}

/// Interpret the original pixel values before discarding the embedded profile.
pub(crate) fn to_srgb(image: DynamicImage, profile: &[u8]) -> Result<DynamicImage, CleanError> {
    let source = ColorProfile::new_from_slice(profile)?;
    let (source_space, source_layout) = match image.color() {
        ColorType::L8 | ColorType::L16 => (DataColorSpace::Gray, Layout::Gray),
        ColorType::La8 | ColorType::La16 => (DataColorSpace::Gray, Layout::GrayAlpha),
        ColorType::Rgb8 | ColorType::Rgb16 => (DataColorSpace::Rgb, Layout::Rgb),
        ColorType::Rgba8 | ColorType::Rgba16 => (DataColorSpace::Rgb, Layout::Rgba),
        _ => return Err(CmsError::InvalidLayout.into()),
    };
    if source.color_space != source_space {
        return Err(CmsError::InvalidLayout.into());
    }

    let has_alpha = source_layout.has_alpha();
    let target_layout = if has_alpha { Layout::Rgba } else { Layout::Rgb };
    let target = ColorProfile::new_srgb();
    let (width, height) = (image.width(), image.height());
    let count = u64::from(width) * u64::from(height) * target_layout.channels() as u64;

    if let Some(input) = image.as_flat_samples_u16() {
        Limits::default().reserve(count * 2)?;
        let transform = source.create_transform_16bit(
            source_layout,
            &target,
            target_layout,
            Default::default(),
        )?;
        let mut samples = vec![0u16; count as usize];
        transform.transform(input.samples, &mut samples)?;
        return Ok(if has_alpha {
            DynamicImage::ImageRgba16(ImageBuffer::from_vec(width, height, samples).unwrap())
        } else {
            DynamicImage::ImageRgb16(ImageBuffer::from_vec(width, height, samples).unwrap())
        });
    }

    Limits::default().reserve(count)?;
    let transform =
        source.create_transform_8bit(source_layout, &target, target_layout, Default::default())?;
    let mut samples = vec![0u8; count as usize];
    transform.transform(image.as_bytes(), &mut samples)?;
    Ok(if has_alpha {
        DynamicImage::ImageRgba8(ImageBuffer::from_vec(width, height, samples).unwrap())
    } else {
        DynamicImage::ImageRgb8(ImageBuffer::from_vec(width, height, samples).unwrap())
    })
}
