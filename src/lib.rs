//! Clean a single image without reading or writing files.

mod color;
mod heic;
mod inspection;
mod lossless;
mod verification;

pub use inspection::{GpsStatus, InspectError, Inspection, inspect_image};
pub use lossless::LosslessLimit;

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
    /// HEIC/HEIF. It is only cleaned without loss, because pixels are never decoded.
    Heic,
}

#[derive(Debug, Error)]
pub enum CleanError {
    #[error("La calidad debe ser un entero entre 1 y 100")]
    InvalidQuality,
    #[error("La animación no está soportada")]
    UnsupportedAnimation,
    #[error("{}", match .0 {
        LosslessLimit::Orientation => "La imagen necesita rotarse; no se puede limpiar sin pérdida",
        LosslessLimit::ColorProfile => "La imagen tiene un perfil ICC; no se puede limpiar sin pérdida",
    })]
    LosslessUnavailable(LosslessLimit),
    #[error("HEIC solo admite limpieza sin pérdida")]
    LosslessOnly,
    #[error("El contenedor HEIC está incompleto o tiene una estructura inválida")]
    InvalidContainer,
    #[error("El contenedor HEIC no está soportado: {0}")]
    UnsupportedContainer(&'static str),
    #[error("No se pudo procesar la imagen: {0}")]
    Image(#[from] image::ImageError),
    #[error("No se pudo codificar la imagen WebP: {0}")]
    WebPEncoding(#[from] webp_lossy::EncodeError),
    #[error("No se pudo convertir el perfil de color a sRGB: {0}")]
    ColorProfile(#[from] moxcms::CmsError),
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

    let reader = Cursor::new(input);
    let (image, converted_profile) = match format {
        Format::Heic => return Err(CleanError::LosslessOnly),
        Format::Jpeg => decode_still(jpeg::JpegDecoder::new(reader)?)?,
        Format::Png => {
            let decoder = png::PngDecoder::with_limits(reader, Limits::default())?;
            if decoder.is_apng()? {
                return Err(CleanError::UnsupportedAnimation);
            }
            decode_still(decoder)?
        }
        Format::WebP => {
            let decoder = webp::WebPDecoder::new(reader)?;
            if decoder.has_animation() {
                return Err(CleanError::UnsupportedAnimation);
            }
            decode_still(decoder)?
        }
    };

    let (width, height) = (image.width(), image.height());
    let mut output = Vec::new();
    match format {
        Format::Heic => return Err(CleanError::LosslessOnly),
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
            if !converted_profile {
                color::copy_png_color_chunks(input, &mut output);
            }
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

/// Remove metadata by editing the container, without decoding or re-encoding pixels.
///
/// The compressed image data is copied byte for byte. Images that need a rotation or a
/// color conversion first fail with [`CleanError::LosslessUnavailable`]; use [`clean_image`]
/// for them.
pub fn clean_image_lossless(input: &[u8], format: Format) -> Result<Vec<u8>, CleanError> {
    lossless::clean(input, format)
}

fn decode_still(mut decoder: impl ImageDecoder) -> Result<(DynamicImage, bool), CleanError> {
    Limits::default().reserve(decoder.total_bytes())?;
    let orientation = decoder.orientation()?;
    let profile = decoder.icc_profile()?;
    let mut image = DynamicImage::from_decoder(decoder)?;
    if let Some(profile) = &profile {
        image = color::to_srgb(image, profile)?;
    }
    image.apply_orientation(orientation);
    Ok((image, profile.is_some()))
}
