use std::{
    ffi::OsString,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};

use clap::{CommandFactory, Parser, error::ErrorKind};
use metadata_cleaner::{
    CleanError, Format, GpsStatus, clean_image, clean_image_lossless, inspect_image,
};
use rayon::prelude::*;
use tempfile::NamedTempFile;

const DEFAULT_QUALITY: u8 = 95;

#[derive(Parser)]
#[command(
    name = "metaclean",
    version,
    about = "Limpia metadatos de imágenes JPEG, PNG, WebP y HEIC",
    after_help = "\
Ejemplos de uso
  metaclean --inspect foto.jpg
  metaclean foto.jpg
  metaclean foto.jpg salida.jpg -q 85
  metaclean foto.jpg --in-place
  metaclean foto.jpg --lossless
  metaclean ./fotos ./limpias --recursive
  metaclean ./fotos ./limpias -r --dry-run
  metaclean ./fotos ./limpias --json
  metaclean ./originales ./limpias --quality 85"
)]
struct Arguments {
    /// Imagen o carpeta con las imágenes originales.
    #[arg(value_name = "ENTRADA")]
    input: PathBuf,
    /// Archivo o carpeta de salida. Para un archivo se añade -limpia si se omite.
    #[arg(value_name = "SALIDA")]
    output: Option<PathBuf>,
    /// Prefijo de las copias por lote. Predeterminado: clean.
    #[arg(value_name = "PREFIJO", value_parser = parse_prefix)]
    prefix: Option<String>,
    /// Calidad posicional de JPEG y WebP para lotes, de 1 a 100.
    #[arg(value_name = "CALIDAD", value_parser = clap::value_parser!(u8).range(1..=100))]
    batch_quality: Option<u8>,
    /// Calidad de JPEG y WebP, de 1 a 100. Se usa 95 si se omite.
    #[arg(
        short = 'q',
        long,
        value_name = "CALIDAD",
        value_parser = clap::value_parser!(u8).range(1..=100),
        conflicts_with = "batch_quality"
    )]
    quality: Option<u8>,
    /// Reemplaza un archivo individual después de verificar la copia temporal.
    #[arg(short = 'i', long, conflicts_with = "output")]
    in_place: bool,
    /// Borra los metadatos sin recodificar los píxeles. Si la imagen necesita rotarse o
    /// convertir su perfil ICC, se recodifica y se avisa.
    #[arg(short = 'l', long, conflicts_with = "inspect")]
    lossless: bool,
    /// Procesa también las subcarpetas y reproduce su estructura en la salida.
    #[arg(short = 'r', long, conflicts_with_all = ["in_place", "inspect"])]
    recursive: bool,
    /// Muestra qué se procesaría y con qué nombre, sin leer imágenes ni escribir archivos.
    #[arg(short = 'n', long, conflicts_with = "inspect")]
    dry_run: bool,
    /// Imprime un objeto JSON por línea para cada archivo y uno final con el resumen.
    #[arg(long, conflicts_with = "inspect")]
    json: bool,
    /// Imágenes de un lote que se procesan a la vez. Predeterminado: los núcleos disponibles.
    #[arg(
        short = 'j',
        long,
        value_name = "N",
        value_parser = clap::value_parser!(u16).range(1..)
    )]
    jobs: Option<u16>,
    /// Muestra las categorías de metadatos de un archivo sin modificarlo.
    #[arg(long, conflicts_with_all = ["output", "in_place", "quality"])]
    inspect: bool,
}

struct Candidate {
    name: OsString,
    extension: String,
    format: Format,
}

#[derive(Clone, Copy)]
struct Options {
    quality: u8,
    lossless: bool,
    dry_run: bool,
}

#[derive(Default)]
struct Summary {
    dry_run: bool,
    json: bool,
    processed: usize,
    failed: usize,
}

impl Summary {
    fn record(&mut self, source: &Path, destination: &Path, result: Result<(), String>) {
        let ok = result.is_ok();
        if self.json {
            let status = match (&result, self.dry_run) {
                (Ok(()), false) => "ok",
                (Ok(()), true) => "dry-run",
                (Err(_), _) => "error",
            };
            let mut line = format!(
                "{{\"source\":{},\"destination\":{},\"status\":\"{status}\"",
                json_string(&source.to_string_lossy()),
                json_string(&destination.to_string_lossy()),
            );
            if let Err(error) = &result {
                line.push_str(&format!(",\"error\":{}", json_string(error)));
            }
            println!("{line}}}");
        } else {
            match &result {
                Ok(()) => {
                    let note = if self.dry_run { " (simulación)" } else { "" };
                    println!("{} → {}{note}", source.display(), destination.display());
                }
                Err(error) => eprintln!("Error en '{}': {error}", source.display()),
            }
        }
        if ok {
            self.processed += 1;
        } else {
            self.failed += 1;
        }
    }

    fn print_totals(&self) {
        if self.json {
            println!(
                "{{\"processed\":{},\"failed\":{},\"dry_run\":{}}}",
                self.processed, self.failed, self.dry_run
            );
            return;
        }
        if self.dry_run {
            println!("Simulación: no se escribió ningún archivo");
        }
        println!("Procesados: {} | Errores: {}", self.processed, self.failed);
    }
}

fn json_string(text: &str) -> String {
    let mut quoted = String::with_capacity(text.len() + 2);
    quoted.push('"');
    for character in text.chars() {
        match character {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            '\n' => quoted.push_str("\\n"),
            '\r' => quoted.push_str("\\r"),
            '\t' => quoted.push_str("\\t"),
            control if control < ' ' => quoted.push_str(&format!("\\u{:04x}", control as u32)),
            other => quoted.push(other),
        }
    }
    quoted.push('"');
    quoted
}

pub fn run() -> ExitCode {
    let arguments = Arguments::parse();
    if arguments.inspect {
        return match inspect_file(&arguments.input) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("Error en '{}': {error}", arguments.input.display());
                ExitCode::FAILURE
            }
        };
    }
    let mut summary = Summary {
        dry_run: arguments.dry_run,
        json: arguments.json,
        ..Summary::default()
    };
    let mut pool = rayon::ThreadPoolBuilder::new();
    if let Some(jobs) = arguments.jobs {
        pool = pool.num_threads(usize::from(jobs));
    }
    let pool = match pool.build() {
        Ok(pool) => pool,
        Err(error) => {
            eprintln!("Error: no se pudo crear el grupo de hilos: {error}");
            return ExitCode::FAILURE;
        }
    };
    let result = pool.install(|| process_input(&arguments, &mut summary));
    if let Err(error) = &result {
        eprintln!("Error: {error}");
    }
    summary.print_totals();

    if result.is_ok() && summary.failed == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn inspect_file(path: &Path) -> Result<(), String> {
    let metadata =
        fs::metadata(path).map_err(|error| format!("No se pudo acceder al archivo: {error}"))?;
    if !metadata.is_file() {
        argument_error("--inspect solo admite un archivo individual");
    }
    let Some((_, format)) = supported_extension(path) else {
        return Err("La entrada debe tener una extensión JPG, JPEG, PNG, WebP, HEIC o HEIF".into());
    };
    let bytes = fs::read(path).map_err(|error| format!("No se pudo leer el archivo: {error}"))?;
    let report = inspect_image(bytes, format).map_err(|error| error.to_string())?;
    let presence = |present: bool| if present { "sí" } else { "no" };
    let gps = match report.gps {
        GpsStatus::Present => "sí",
        GpsStatus::Absent => "no",
        GpsStatus::UnreadableExif => "indeterminado (EXIF ilegible)",
    };

    println!("Metadatos en '{}'", path.display());
    for (name, status) in [
        ("EXIF", presence(report.exif)),
        ("GPS (EXIF)", gps),
        ("IPTC/Photoshop", presence(report.iptc_or_photoshop)),
        ("XMP", presence(report.xmp)),
        ("Perfil ICC", presence(report.icc)),
        ("Comentarios", presence(report.comments)),
        ("Texto PNG", presence(report.png_text)),
    ] {
        println!("{name}: {status}");
    }
    Ok(())
}

fn parse_prefix(prefix: &str) -> Result<String, &'static str> {
    if prefix.contains(['/', '\\', ':']) {
        return Err("El prefijo debe ser parte del nombre y no una ruta");
    }
    Ok(prefix.to_owned())
}

fn argument_error(message: &str) -> ! {
    Arguments::command()
        .error(ErrorKind::InvalidValue, message)
        .exit()
}

fn process_input(arguments: &Arguments, summary: &mut Summary) -> Result<(), String> {
    let input = &arguments.input;
    let metadata = fs::metadata(input)
        .map_err(|error| format!("No se pudo acceder a '{}': {error}", input.display()))?;
    let options = Options {
        quality: arguments
            .quality
            .or(arguments.batch_quality)
            .unwrap_or(DEFAULT_QUALITY),
        lossless: arguments.lossless,
        dry_run: arguments.dry_run,
    };

    if metadata.is_dir() {
        if arguments.in_place {
            argument_error("--in-place solo admite un archivo individual");
        }
        let Some(output) = arguments.output.as_deref() else {
            argument_error("Indica una carpeta de salida para procesar un lote");
        };
        process_batch(
            input,
            output,
            arguments.prefix.as_deref().unwrap_or("clean"),
            options,
            arguments.recursive,
            summary,
        )
    } else if metadata.is_file() {
        if arguments.recursive {
            argument_error("--recursive solo admite carpetas");
        }
        if arguments.prefix.is_some() {
            argument_error("PREFIJO y CALIDAD posicionales solo se usan con carpetas");
        }
        process_single(arguments, options, summary);
        Ok(())
    } else {
        Err(format!(
            "'{}' debe ser un archivo o una carpeta",
            input.display()
        ))
    }
}

fn process_single(arguments: &Arguments, options: Options, summary: &mut Summary) {
    let input = &arguments.input;
    let Some((_, format)) = supported_extension(input) else {
        summary.record(
            input,
            input,
            Err("La entrada debe tener una extensión JPG, JPEG, PNG, WebP, HEIC o HEIF".into()),
        );
        return;
    };
    let destination = if arguments.in_place {
        input.clone()
    } else if let Some(output) = &arguments.output {
        if output.extension().is_some()
            && !supported_extension(output).is_some_and(|(_, kind)| kind == format)
        {
            argument_error("La extensión de SALIDA debe corresponder al formato de ENTRADA");
        }
        output.clone()
    } else {
        let mut name = input.file_stem().unwrap_or_default().to_os_string();
        name.push("-limpia.");
        name.push(input.extension().unwrap_or_default());
        input.with_file_name(name)
    };
    summary.record(
        input,
        &destination,
        process_image(input, &destination, format, options, arguments.in_place),
    );
}

fn process_batch(
    input: &Path,
    output: &Path,
    prefix: &str,
    options: Options,
    recursive: bool,
    summary: &mut Summary,
) -> Result<(), String> {
    let input = fs::canonicalize(input).map_err(|error| {
        format!(
            "No se pudo acceder a la carpeta '{}': {error}",
            input.display()
        )
    })?;
    let candidates = list_candidates(&input)
        .map_err(|error| format!("No se pudo leer la carpeta '{}': {error}", input.display()))?;
    if !options.dry_run {
        fs::create_dir_all(output).map_err(|error| {
            format!(
                "No se pudo crear la carpeta '{}': {error}",
                output.display()
            )
        })?;
    }
    let output = match fs::canonicalize(output) {
        Ok(path) => path,
        // A simulation does not create the folder, so it may not exist yet.
        Err(_) if options.dry_run && !output.exists() => output.to_path_buf(),
        Err(error) => {
            return Err(format!(
                "No se pudo acceder a la carpeta '{}': {error}",
                output.display()
            ));
        }
    };
    if input == output {
        return Err("Las carpetas de entrada y salida deben ser distintas".into());
    }

    process_candidates(
        &input,
        &output,
        Path::new(""),
        prefix,
        candidates,
        options,
        summary,
    );
    if recursive {
        process_subdirectories(&input, &output, Path::new(""), prefix, options, summary);
    }
    Ok(())
}

/// Number the images of one folder and write them to the matching output folder.
fn process_candidates(
    input: &Path,
    output: &Path,
    relative: &Path,
    prefix: &str,
    candidates: Vec<Candidate>,
    options: Options,
    summary: &mut Summary,
) {
    // Images are cleaned in parallel, but results are reported in name order.
    let results: Vec<_> = candidates
        .par_iter()
        .enumerate()
        .map(|(position, candidate)| {
            let number = position + 1;
            let name = format!("{prefix}{number:03}.{}", candidate.extension);
            let result = process_image(
                &input.join(&candidate.name),
                &output.join(&name),
                candidate.format,
                options,
                false,
            );
            (name, result)
        })
        .collect();
    for (candidate, (name, result)) in candidates.iter().zip(results) {
        summary.record(
            &relative.join(&candidate.name),
            &relative.join(&name),
            result,
        );
    }
}

/// Visit the subfolders in name order. Symbolic links are skipped to avoid loops, and so is
/// the output folder when it lives inside the input.
fn process_subdirectories(
    input: &Path,
    output: &Path,
    relative: &Path,
    prefix: &str,
    options: Options,
    summary: &mut Summary,
) {
    let current = input.join(relative);
    let mut names = Vec::new();
    match fs::read_dir(&current) {
        Ok(entries) => {
            for entry in entries.flatten() {
                if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                    names.push(entry.file_name());
                }
            }
        }
        Err(error) => {
            summary.record(
                relative,
                relative,
                Err(format!("No se pudo leer la carpeta: {error}")),
            );
            return;
        }
    }
    names.sort_unstable();

    for name in names {
        let relative = relative.join(&name);
        let source = input.join(&relative);
        if fs::canonicalize(&source).is_ok_and(|path| path == output) {
            continue;
        }
        let candidates = match list_candidates(&source) {
            Ok(candidates) => candidates,
            Err(error) => {
                summary.record(
                    &relative,
                    &relative,
                    Err(format!("No se pudo leer la carpeta: {error}")),
                );
                continue;
            }
        };
        if !candidates.is_empty() {
            let destination = output.join(&relative);
            if let Err(error) = create_output_dir(&destination, options) {
                summary.record(
                    &relative,
                    &relative,
                    Err(format!("No se pudo crear la carpeta: {error}")),
                );
                continue;
            }
            process_candidates(
                &source,
                &destination,
                &relative,
                prefix,
                candidates,
                options,
                summary,
            );
        }
        process_subdirectories(input, output, &relative, prefix, options, summary);
    }
}

fn create_output_dir(path: &Path, options: Options) -> io::Result<()> {
    if options.dry_run {
        Ok(())
    } else {
        fs::create_dir_all(path)
    }
}

fn supported_extension(path: &Path) -> Option<(String, Format)> {
    let extension = path.extension()?.to_str()?.to_ascii_lowercase();
    let format = match extension.as_str() {
        "jpg" | "jpeg" => Format::Jpeg,
        "png" => Format::Png,
        "webp" => Format::WebP,
        "heic" | "heif" => Format::Heic,
        _ => return None,
    };
    Some((extension, format))
}

fn list_candidates(input: &Path) -> io::Result<Vec<Candidate>> {
    let mut candidates = Vec::new();
    for entry in fs::read_dir(input)? {
        let entry = entry?;
        let name = entry.file_name();
        let Some((extension, format)) = supported_extension(Path::new(&name)) else {
            continue;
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
    destination: &Path,
    format: Format,
    options: Options,
    in_place: bool,
) -> Result<(), String> {
    if options.dry_run {
        // Report the same collision a real run would hit, without touching any file.
        return if !in_place && destination.symlink_metadata().is_ok() {
            Err(format!("Ya existe '{}'", destination.display()))
        } else {
            Ok(())
        };
    }
    let original_metadata = if in_place {
        let metadata = fs::symlink_metadata(source)
            .map_err(|error| format!("No se pudo revisar el archivo original: {error}"))?;
        if !metadata.is_file() {
            return Err("--in-place requiere un archivo regular, sin enlaces simbólicos".into());
        }
        Some(metadata)
    } else {
        None
    };
    let original =
        fs::read(source).map_err(|error| format!("No se pudo leer el archivo: {error}"))?;
    let clean = clean_bytes(&original, format, options, source)?;

    let output = destination
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let name = destination
        .file_name()
        .unwrap_or(destination.as_os_str())
        .to_string_lossy();
    let mut pending = NamedTempFile::new_in(output)
        .map_err(|error| format!("No se pudo crear el archivo temporal: {error}"))?;
    pending
        .write_all(&clean)
        .and_then(|()| pending.as_file().sync_all())
        .map_err(|error| format!("No se pudo escribir '{name}': {error}"))?;

    if let Some(original_metadata) = original_metadata {
        pending
            .as_file()
            .set_permissions(original_metadata.permissions())
            .map_err(|error| {
                format!("No se pudieron conservar los permisos de '{name}': {error}")
            })?;
        let current = fs::symlink_metadata(source)
            .map_err(|error| format!("No se pudo volver a revisar el original: {error}"))?;
        if !same_snapshot(&original_metadata, &current) {
            return Err("El archivo original cambió durante la limpieza".into());
        }
        pending.persist(destination)
    } else {
        pending.persist_noclobber(destination)
    }
    .map_err(|error| {
        if error.error.kind() == io::ErrorKind::AlreadyExists {
            format!("Ya existe '{name}' en la carpeta de salida")
        } else {
            format!("No se pudo guardar '{name}': {}", error.error)
        }
    })?;
    Ok(())
}

fn clean_bytes(
    original: &[u8],
    format: Format,
    options: Options,
    source: &Path,
) -> Result<Vec<u8>, String> {
    // HEIC pixels are never decoded, so its only mode is the lossless one.
    if options.lossless || format == Format::Heic {
        match clean_image_lossless(original, format) {
            Err(error @ CleanError::LosslessUnavailable(_)) => {
                eprintln!("Aviso en '{}': {error}. Se recodifica.", source.display());
            }
            result => return result.map_err(|error| error.to_string()),
        }
    }
    clean_image(original, format, options.quality).map_err(|error| error.to_string())
}

fn same_snapshot(original: &fs::Metadata, current: &fs::Metadata) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if (
            original.dev(),
            original.ino(),
            original.ctime(),
            original.ctime_nsec(),
        ) != (
            current.dev(),
            current.ino(),
            current.ctime(),
            current.ctime_nsec(),
        ) {
            return false;
        }
    }
    current.is_file()
        && original.len() == current.len()
        && original.modified().ok() == current.modified().ok()
}
