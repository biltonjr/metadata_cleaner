//! Clean a single image without reading or writing files.

mod verification;

use std::io::Cursor;

use image::{
    DynamicImage, ImageDecoder, ImageEncoder, Limits,
    codecs::{jpeg, png, webp},
};
use thiserror::Error;

/// Image container format, preserved during cleaning.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Format {
    Jpeg,
    Png,
    WebP,
}

#[derive(Debug, Error)]
pub enum CleanError {
    #[error("La calidad debe ser un entero entre 1 y 100")]
    InvalidQuality,
    #[error("La animación no está soportada")]
    UnsupportedAnimation,
    #[error("No se pudo procesar la imagen: {0}")]
    Image(#[from] image::ImageError),
    #[error("No se pudo codificar la imagen WebP: {0}")]
    WebPEncoding(#[from] webp_lossy::EncodeError),
    #[error("No se pudo verificar el archivo generado: {0}")]
    InvalidOutput(#[from] img_parts::Error),
    #[error("El archivo generado contiene datos inesperados o sus dimensiones no coinciden")]
    UnexpectedOutput,
}

/// Re-encode a still image without the original metadata and verify the result.
///
/// Quality must be between 1 and 100. PNG encoding is lossless.
pub fn clean_image(input: &[u8], format: Format, quality: u8) -> Result<Vec<u8>, CleanError> {
    if !(1..=100).contains(&quality) {
        return Err(CleanError::InvalidQuality);
    }

    let input = Cursor::new(input);
    let image = match format {
        Format::Jpeg => decode_still(jpeg::JpegDecoder::new(input)?)?,
        Format::Png => {
            let decoder = png::PngDecoder::with_limits(input, Limits::default())?;
            if decoder.is_apng()? {
                return Err(CleanError::UnsupportedAnimation);
            }
            decode_still(decoder)?
        }
        Format::WebP => {
            let decoder = webp::WebPDecoder::new(input)?;
            if decoder.has_animation() {
                return Err(CleanError::UnsupportedAnimation);
            }
            decode_still(decoder)?
        }
    };

    let (width, height) = (image.width(), image.height());
    let mut output = Vec::new();
    match format {
        Format::Jpeg => {
            jpeg::JpegEncoder::new_with_quality(&mut output, quality).encode_image(&image)?;
        }
        Format::Png => {
            png::PngEncoder::new(&mut output).write_image(
                image.as_bytes(),
                width,
                height,
                image.color().into(),
            )?;
        }
        Format::WebP => {
            let encoder = webp_lossy::Encoder::new(webp_lossy::Config::new(f32::from(quality)));
            output = if image.color().has_alpha() {
                encoder.encode_rgba(width, height, image.as_bytes())?
            } else {
                encoder.encode_rgb(width, height, image.as_bytes())?
            };
        }
    }

    verification::verify(output, format, (width, height))
}

fn decode_still(mut decoder: impl ImageDecoder) -> Result<DynamicImage, CleanError> {
    Limits::default().reserve(decoder.total_bytes())?;
    let orientation = decoder.orientation()?;
    let mut image = DynamicImage::from_decoder(decoder)?;
    image.apply_orientation(orientation);
    Ok(image)
}
