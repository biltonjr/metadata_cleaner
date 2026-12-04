use std::{
    ffi::OsString,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};

use clap::Parser;
use metadata_cleaner::{Format, clean_image};
use tempfile::NamedTempFile;

#[derive(Parser)]
#[command(
    name = "metaclean",
    about = "Limpia metadatos de imágenes JPEG, PNG y WebP"
)]
struct Arguments {
    /// Carpeta con las imágenes originales.
    #[arg(value_name = "CARPETA_ENTRADA")]
    input: PathBuf,
    /// Carpeta para las copias limpias.
    #[arg(value_name = "CARPETA_SALIDA")]
    output: PathBuf,
    /// Prefijo de los nombres de salida.
    #[arg(value_name = "PREFIJO", default_value = "clean", value_parser = parse_prefix)]
    prefix: String,
    /// Calidad de JPEG y WebP, de 1 a 100.
    #[arg(value_name = "CALIDAD", default_value_t = 95, value_parser = clap::value_parser!(u8).range(1..=100))]
    quality: u8,
}

struct Candidate {
    name: OsString,
    extension: String,
    format: Format,
}

#[derive(Default)]
struct Summary {
    processed: usize,
    failed: usize,
}

pub fn run() -> ExitCode {
    let arguments = Arguments::parse();
    let mut summary = Summary::default();
    let batch = process_batch(&arguments, &mut summary);
    if let Err(error) = &batch {
        eprintln!("Error: {error}");
    }
    println!(
        "Procesados: {} | Errores: {}",
        summary.processed, summary.failed
    );

    if batch.is_ok() && summary.failed == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn parse_prefix(prefix: &str) -> Result<String, &'static str> {
    if prefix.contains(['/', '\\', ':']) {
        return Err("El prefijo debe ser parte del nombre y no una ruta");
    }
    Ok(prefix.to_owned())
}

fn process_batch(arguments: &Arguments, summary: &mut Summary) -> Result<(), String> {
    let input = fs::canonicalize(&arguments.input).map_err(|error| {
        format!(
            "No se pudo acceder a la carpeta '{}': {error}",
            arguments.input.display()
        )
    })?;
    let candidates = list_candidates(&input).map_err(|error| {
        format!(
            "No se pudo leer la carpeta '{}': {error}",
            arguments.input.display()
        )
    })?;
    fs::create_dir_all(&arguments.output).map_err(|error| {
        format!(
            "No se pudo crear la carpeta '{}': {error}",
            arguments.output.display()
        )
    })?;
    let output = fs::canonicalize(&arguments.output).map_err(|error| {
        format!(
            "No se pudo acceder a la carpeta '{}': {error}",
            arguments.output.display()
        )
    })?;
    if input == output {
        return Err("Las carpetas de entrada y salida deben ser distintas".into());
    }

    for (position, candidate) in candidates.into_iter().enumerate() {
        let number = position + 1;
        let name = format!("{}{number:03}.{}", arguments.prefix, candidate.extension);
        let source = input.join(&candidate.name);
        match process_image(&source, &output, &name, candidate.format, arguments.quality) {
            Ok(()) => {
                println!("{} → {name}", candidate.name.to_string_lossy());
                summary.processed += 1;
            }
            Err(error) => {
                eprintln!("Error en '{}': {error}", candidate.name.to_string_lossy());
                summary.failed += 1;
            }
        }
    }
    Ok(())
}

fn list_candidates(input: &Path) -> io::Result<Vec<Candidate>> {
    let mut candidates = Vec::new();
    for entry in fs::read_dir(input)? {
        let entry = entry?;
        let name = entry.file_name();
        let Some(extension) = Path::new(&name)
            .extension()
            .and_then(|extension| extension.to_str())
            .map(str::to_ascii_lowercase)
        else {
            continue;
        };
        let format = match extension.as_str() {
            "jpg" | "jpeg" => Format::Jpeg,
            "png" => Format::Png,
            "webp" => Format::WebP,
            _ => continue,
        };
        let kind = entry.file_type()?;
        if kind.is_file()
            || (kind.is_symlink() && fs::metadata(entry.path()).is_ok_and(|info| info.is_file()))
        {
            candidates.push(Candidate {
                name,
                extension,
                format,
            });
        }
    }
    candidates.sort_unstable_by(|a, b| a.name.cmp(&b.name));
    Ok(candidates)
}

fn process_image(
    source: &Path,
    output: &Path,
    name: &str,
    format: Format,
    quality: u8,
) -> Result<(), String> {
    let original =
        fs::read(source).map_err(|error| format!("No se pudo leer el archivo: {error}"))?;
    let clean = clean_image(&original, format, quality).map_err(|error| error.to_string())?;

    let mut pending = NamedTempFile::new_in(output)
        .map_err(|error| format!("No se pudo crear el archivo temporal: {error}"))?;
    pending
        .write_all(&clean)
        .and_then(|()| pending.as_file().sync_all())
        .map_err(|error| format!("No se pudo escribir '{name}': {error}"))?;
    pending
        .persist_noclobber(output.join(name))
        .map_err(|error| {
            if error.error.kind() == io::ErrorKind::AlreadyExists {
                format!("Ya existe '{name}' en la carpeta de salida")
            } else {
                format!("No se pudo guardar '{name}': {}", error.error)
            }
        })?;
    Ok(())
}
