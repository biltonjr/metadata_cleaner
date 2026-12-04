use std::{
    fs,
    path::Path,
    process::{Command, Output, Stdio},
};

use img_parts::{ImageEXIF, jpeg::Jpeg, png::Png};
use metadata_cleaner::{Format, clean_image};

const METACLEAN: &str = env!("CARGO_BIN_EXE_metaclean");
const ALIAS: &str = env!("CARGO_BIN_EXE_metadata-cleaner");
const PNG: &[u8] = include_bytes!("fixtures/rust/02-paleta-alfa.png");
const JPEG: &[u8] = include_bytes!("fixtures/rust/01-orientacion-gps.jpg");
const APNG: &[u8] = include_bytes!("fixtures/rust/03-animado.png");
const WEBP: &[u8] = include_bytes!("fixtures/rust/06-estatico.webp");

fn run(program: &str, directory: &Path, args: &[&str]) -> Output {
    Command::new(program)
        .current_dir(directory)
        .args(args)
        .output()
        .unwrap()
}

fn names(directory: &Path) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(directory)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort_unstable();
    names
}

fn assert_summary(output: &Output, code: i32, processed: usize, failed: usize) {
    assert_eq!(output.status.code(), Some(code), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stdout)
            .contains(&format!("Procesados: {processed} | Errores: {failed}")),
        "{output:?}"
    );
}

#[test]
fn mixed_batch_keeps_positions_and_reports_errors() {
    let work = tempfile::tempdir().unwrap();
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/rust");
    let output = run(
        METACLEAN,
        work.path(),
        &[fixtures.to_str().unwrap(), "limpias"],
    );
    assert_summary(&output, 1, 4, 3);
    let errors = String::from_utf8_lossy(&output.stderr);
    for file in ["03-animado.png", "04-animado.webp", "05-danado.jpg"] {
        assert!(errors.contains(file), "{errors}");
    }
    assert_eq!(
        names(&work.path().join("limpias")),
        [
            "clean001.jpg",
            "clean002.png",
            "clean006.webp",
            "clean007.heic"
        ]
    );
}

#[test]
fn alias_accepts_legacy_arguments_and_relative_paths() {
    let work = tempfile::tempdir().unwrap();
    let input = work.path().join("mis fotos");
    fs::create_dir_all(input.join("subcarpeta")).unwrap();
    fs::write(input.join("b.JPEG"), JPEG).unwrap();
    fs::write(input.join("a.PNG"), PNG).unwrap();
    fs::write(input.join("subcarpeta/ignorada.png"), PNG).unwrap();
    fs::write(input.join("ignorar.txt"), b"texto").unwrap();

    let output = run(ALIAS, work.path(), &["mis fotos", "limpias", "foto", "90"]);
    assert_summary(&output, 0, 2, 0);
    assert_eq!(
        names(&work.path().join("limpias")),
        ["foto001.png", "foto002.jpeg"]
    );
}

#[test]
fn version_flags_show_the_cargo_package_version() {
    let work = tempfile::tempdir().unwrap();
    for program in [METACLEAN, ALIAS] {
        for flag in ["--version", "-V"] {
            let output = run(program, work.path(), &[flag]);
            assert!(output.status.success(), "{output:?}");
            assert!(output.stderr.is_empty(), "{output:?}");
            let version = String::from_utf8(output.stdout).unwrap();
            assert_eq!(
                version.split_whitespace().last(),
                Some(env!("CARGO_PKG_VERSION"))
            );
        }
    }
    assert!(names(work.path()).is_empty());
}

#[test]
fn help_flags_show_examples_of_the_supported_modes() {
    let work = tempfile::tempdir().unwrap();
    for program in [METACLEAN, ALIAS] {
        for flag in ["--help", "-h"] {
            let output = run(program, work.path(), &[flag]);
            assert!(output.status.success(), "{output:?}");
            let help = String::from_utf8(output.stdout).unwrap();
            for example in [
                "metaclean --inspect foto.jpg",
                "metaclean foto.jpg",
                "metaclean foto.jpg salida.jpg -q 85",
                "metaclean foto.jpg --in-place",
                "metaclean ./originales ./limpias --quality 85",
            ] {
                assert!(help.lines().any(|line| line.trim() == example), "{help}");
            }
        }
    }
}

#[test]
fn help_and_argument_errors_have_distinct_exit_codes() {
    let work = tempfile::tempdir().unwrap();
    for (program, name) in [(METACLEAN, "metaclean"), (ALIAS, "metadata-cleaner")] {
        let help = run(program, work.path(), &["--help"]);
        assert_eq!(help.status.code(), Some(0));
        assert!(String::from_utf8_lossy(&help.stdout).contains(name));
    }

    let missing = run(METACLEAN, work.path(), &[]);
    assert_eq!(missing.status.code(), Some(2));
    for (prefix, quality, argument) in [
        ("foto", "0", "CALIDAD"),
        ("foto", "101", "CALIDAD"),
        ("foto", "alta", "CALIDAD"),
        ("../foto", "95", "PREFIJO"),
    ] {
        let invalid = run(
            METACLEAN,
            work.path(),
            &["originales", "limpias", prefix, quality],
        );
        assert_eq!(invalid.status.code(), Some(2), "{invalid:?}");
        assert!(String::from_utf8_lossy(&invalid.stderr).contains(argument));
    }
    assert!(!work.path().join("limpias").exists());
}

#[test]
fn existing_output_is_preserved_and_batch_continues() {
    let work = tempfile::tempdir().unwrap();
    let input = work.path().join("originales");
    let output_dir = work.path().join("limpias");
    fs::create_dir(&input).unwrap();
    fs::create_dir(&output_dir).unwrap();
    fs::write(input.join("a.png"), PNG).unwrap();
    fs::write(input.join("b.png"), PNG).unwrap();
    fs::write(output_dir.join("clean001.png"), b"contenido previo").unwrap();

    let output = run(METACLEAN, work.path(), &["originales", "limpias"]);
    assert_summary(&output, 1, 1, 1);
    assert!(String::from_utf8_lossy(&output.stderr).contains("Ya existe 'clean001.png'"));
    assert_eq!(
        fs::read(output_dir.join("clean001.png")).unwrap(),
        b"contenido previo"
    );
    assert_eq!(names(&output_dir), ["clean001.png", "clean002.png"]);
}

#[test]
fn concurrent_commands_publish_at_most_one_copy() {
    let work = tempfile::tempdir().unwrap();
    let input = work.path().join("originales");
    fs::create_dir(&input).unwrap();
    fs::write(input.join("a.png"), PNG).unwrap();

    let first = Command::new(METACLEAN)
        .current_dir(work.path())
        .args(["originales", "limpias"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let second = run(ALIAS, work.path(), &["originales", "limpias"]);
    let first = first.wait_with_output().unwrap();
    let (winner, loser) = if first.status.success() {
        (first, second)
    } else {
        (second, first)
    };

    assert_summary(&winner, 0, 1, 0);
    assert_summary(&loser, 1, 0, 1);
    let output = work.path().join("limpias");
    assert_eq!(names(&output), ["clean001.png"]);
    assert!(image::open(output.join("clean001.png")).is_ok());
}

#[test]
fn directory_errors_and_empty_batches_have_a_summary() {
    let work = tempfile::tempdir().unwrap();
    let input = work.path().join("originales");
    fs::create_dir(&input).unwrap();
    fs::write(work.path().join("archivo"), b"texto").unwrap();

    for args in [
        ["inexistente", "limpias"],
        ["originales", "archivo"],
        ["originales", "originales/."],
    ] {
        let output = run(METACLEAN, work.path(), &args);
        assert_summary(&output, 1, 0, 0);
        assert!(!output.stderr.is_empty());
    }
    assert_summary(
        &run(METACLEAN, work.path(), &["originales", "limpias"]),
        0,
        0,
        0,
    );
}

#[test]
fn single_file_defaults_to_a_clean_sibling_and_keeps_the_original() {
    let work = tempfile::tempdir().unwrap();
    let folder = work.path().join("mis fotos");
    fs::create_dir(&folder).unwrap();
    let original = folder.join("viaje.2026.PNG");
    fs::write(&original, PNG).unwrap();

    let output = run(METACLEAN, work.path(), &["mis fotos/viaje.2026.PNG"]);
    assert_summary(&output, 0, 1, 0);
    assert_eq!(fs::read(&original).unwrap(), PNG);
    let copy = folder.join("viaje.2026-limpia.PNG");
    let cleaned = image::open(&copy).unwrap().into_rgba8();
    let expected = image::load_from_memory(PNG).unwrap().into_rgba8();
    assert_eq!(cleaned, expected);
    let png = Png::from_bytes(fs::read(copy).unwrap().into()).unwrap();
    assert!(png.chunk_by_type(*b"tEXt").is_none());
    assert!(png.chunk_by_type(*b"iTXt").is_none());
}

#[test]
fn single_file_uses_the_explicit_name_and_preserves_the_format() {
    let work = tempfile::tempdir().unwrap();
    let original = work.path().join("foto.jpg");
    fs::write(&original, JPEG).unwrap();
    fs::create_dir(work.path().join("salidas")).unwrap();

    for destination in ["salidas/foto.jpeg", "salidas/foto-limpia"] {
        let output = run(ALIAS, work.path(), &["foto.jpg", destination]);
        assert_summary(&output, 0, 1, 0);
        let bytes = fs::read(work.path().join(destination)).unwrap();
        let jpeg = Jpeg::from_bytes(bytes.into()).unwrap();
        assert_eq!(jpeg.dimensions(), Some((32, 48)));
        assert!(jpeg.exif().is_none());
    }
    assert_eq!(fs::read(original).unwrap(), JPEG);
    assert_eq!(
        names(&work.path().join("salidas")),
        ["foto-limpia", "foto.jpeg"]
    );
}

#[test]
fn single_file_copies_protect_existing_files() {
    let work = tempfile::tempdir().unwrap();
    fs::write(work.path().join("foto.png"), PNG).unwrap();
    fs::write(work.path().join("foto-limpia.png"), b"contenido anterior").unwrap();

    for args in [
        &["foto.png"][..],
        &["foto.png", "foto-limpia.png"],
        &["foto.png", "./foto.png"],
    ] {
        let output = run(METACLEAN, work.path(), args);
        assert_summary(&output, 1, 0, 1);
        assert!(String::from_utf8_lossy(&output.stderr).contains("Ya existe"));
    }
    assert_eq!(fs::read(work.path().join("foto.png")).unwrap(), PNG);
    assert_eq!(
        fs::read(work.path().join("foto-limpia.png")).unwrap(),
        b"contenido anterior"
    );
    assert_eq!(names(work.path()), ["foto-limpia.png", "foto.png"]);
}

#[test]
fn in_place_replaces_only_the_original_path() {
    let work = tempfile::tempdir().unwrap();
    for (name, flag) in [("foto.jpg", "-i"), ("otra.jpg", "--in-place")] {
        let original = work.path().join(name);
        fs::write(&original, JPEG).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&original, fs::Permissions::from_mode(0o640)).unwrap();
        }

        let output = run(METACLEAN, work.path(), &[flag, name]);
        assert_summary(&output, 0, 1, 0);
        let jpeg = Jpeg::from_bytes(fs::read(&original).unwrap().into()).unwrap();
        assert_eq!(jpeg.dimensions(), Some((32, 48)));
        assert!(jpeg.exif().is_none());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&original).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o640);
        }
    }
    assert_eq!(names(work.path()), ["foto.jpg", "otra.jpg"]);
}

#[test]
fn failed_in_place_cleaning_preserves_original_bytes() {
    let work = tempfile::tempdir().unwrap();
    for (name, bytes) in [("danada.jpg", &b"jpeg invalido"[..]), ("animada.png", APNG)] {
        let original = work.path().join(name);
        fs::write(&original, bytes).unwrap();
        let output = run(METACLEAN, work.path(), &[name, "-i"]);
        assert_summary(&output, 1, 0, 1);
        assert_eq!(fs::read(original).unwrap(), bytes);
    }
    assert_eq!(names(work.path()), ["animada.png", "danada.jpg"]);
}

#[test]
fn incompatible_modes_fail_before_creating_an_output() {
    let work = tempfile::tempdir().unwrap();
    fs::create_dir(work.path().join("originales")).unwrap();
    fs::write(work.path().join("foto.jpg"), JPEG).unwrap();

    for args in [
        &["foto.jpg", "salida.jpg", "-i"][..],
        &["foto.jpg", "salida.png"],
        &["foto.jpg", "salida.jpg", "prefijo"],
        &["originales", "--in-place"],
        &["originales"],
    ] {
        let output = run(METACLEAN, work.path(), args);
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        assert!(!output.stderr.is_empty());
    }
    assert_eq!(fs::read(work.path().join("foto.jpg")).unwrap(), JPEG);
    assert_eq!(names(work.path()), ["foto.jpg", "originales"]);
}

#[cfg(unix)]
#[test]
fn in_place_rejects_a_symlink_and_keeps_the_target() {
    let work = tempfile::tempdir().unwrap();
    let original = work.path().join("original.jpg");
    let link = work.path().join("enlace.jpg");
    fs::write(&original, JPEG).unwrap();
    std::os::unix::fs::symlink(&original, &link).unwrap();

    let output = run(METACLEAN, work.path(), &["enlace.jpg", "-i"]);
    assert_summary(&output, 1, 0, 1);
    assert_eq!(fs::read_link(link).unwrap(), original);
    assert_eq!(fs::read(original).unwrap(), JPEG);
}

#[test]
fn inspect_reports_categories_without_writing_or_showing_values() {
    let work = tempfile::tempdir().unwrap();
    let image = work.path().join("foto.jpg");
    fs::write(&image, JPEG).unwrap();

    let result = run(METACLEAN, work.path(), &["--inspect", "foto.jpg"]);
    assert_eq!(result.status.code(), Some(0), "{result:?}");
    let report = String::from_utf8(result.stdout).unwrap();
    for category in [
        "EXIF: sí",
        "GPS (EXIF): sí",
        "XMP: sí",
        "Perfil ICC: sí",
        "Comentarios: sí",
    ] {
        assert!(report.lines().any(|line| line == category), "{report}");
    }
    assert!(!report.contains("Synthetic author"));
    assert!(result.stderr.is_empty());
    assert_eq!(fs::read(&image).unwrap(), JPEG);
    assert_eq!(names(work.path()), ["foto.jpg"]);

    let cleaned = run(METACLEAN, work.path(), &["foto.jpg"]);
    assert_summary(&cleaned, 0, 1, 0);
    let report = run(ALIAS, work.path(), &["foto-limpia.jpg", "--inspect"]);
    assert_eq!(report.status.code(), Some(0), "{report:?}");
    let report = String::from_utf8(report.stdout).unwrap();
    let categories = report.lines().skip(1);
    assert_eq!(categories.clone().count(), 7);
    assert!(categories.into_iter().all(|line| line.ends_with(": no")));
    assert_eq!(names(work.path()), ["foto-limpia.jpg", "foto.jpg"]);
}

#[test]
fn inspect_handles_animated_inputs_and_rejects_invalid_combinations() {
    let work = tempfile::tempdir().unwrap();
    fs::write(work.path().join("animada.png"), APNG).unwrap();
    fs::write(work.path().join("truncada.jpg"), &JPEG[..JPEG.len() - 2]).unwrap();

    let animated = run(METACLEAN, work.path(), &["--inspect", "animada.png"]);
    assert!(animated.status.success(), "{animated:?}");
    assert_eq!(fs::read(work.path().join("animada.png")).unwrap(), APNG);

    let truncated = run(METACLEAN, work.path(), &["--inspect", "truncada.jpg"]);
    assert_eq!(truncated.status.code(), Some(1), "{truncated:?}");
    assert!(truncated.stdout.is_empty());
    assert!(!truncated.stderr.is_empty());

    for args in [
        &["--inspect", "."][..],
        &["--inspect", "animada.png", "-i"],
        &["--inspect", "animada.png", "salida.png"],
    ] {
        let result = run(METACLEAN, work.path(), args);
        assert_eq!(result.status.code(), Some(2), "{result:?}");
    }
    assert_eq!(names(work.path()), ["animada.png", "truncada.jpg"]);
}

#[test]
fn individual_quality_reaches_jpeg_and_webp_including_in_place() {
    let work = tempfile::tempdir().unwrap();
    for (extension, source, format) in [("jpg", JPEG, Format::Jpeg), ("webp", WEBP, Format::WebP)] {
        let name = format!("foto.{extension}");
        let default_copy = format!("foto-limpia.{extension}");
        let low_copy = format!("baja.{extension}");
        let original = work.path().join(&name);
        fs::write(&original, source).unwrap();

        let default = run(METACLEAN, work.path(), &[&name]);
        assert_summary(&default, 0, 1, 0);
        let default_bytes = fs::read(work.path().join(default_copy)).unwrap();
        assert_eq!(default_bytes, clean_image(source, format, 95).unwrap());

        let low = run(ALIAS, work.path(), &[&name, &low_copy, "-q", "25"]);
        assert_summary(&low, 0, 1, 0);
        let low_bytes = fs::read(work.path().join(low_copy)).unwrap();
        assert_eq!(low_bytes, clean_image(source, format, 25).unwrap());
        assert_ne!(low_bytes, default_bytes);
        assert_eq!(fs::read(&original).unwrap(), source);

        let in_place = run(METACLEAN, work.path(), &[&name, "-i", "--quality=25"]);
        assert_summary(&in_place, 0, 1, 0);
        assert_eq!(fs::read(original).unwrap(), low_bytes);
    }
}

#[test]
fn batch_quality_flag_matches_the_legacy_position() {
    let work = tempfile::tempdir().unwrap();
    let input = work.path().join("originales");
    fs::create_dir(&input).unwrap();
    fs::write(input.join("a.jpg"), JPEG).unwrap();
    fs::write(input.join("b.png"), PNG).unwrap();

    let flag = run(
        METACLEAN,
        work.path(),
        &["originales", "flag", "--quality", "40"],
    );
    assert_summary(&flag, 0, 2, 0);
    let positional = run(
        ALIAS,
        work.path(),
        &["originales", "posicional", "clean", "40"],
    );
    assert_summary(&positional, 0, 2, 0);

    for (name, source, format, expected_quality) in [
        ("clean001.jpg", JPEG, Format::Jpeg, 40),
        ("clean002.png", PNG, Format::Png, 95),
    ] {
        let bytes = fs::read(work.path().join("flag").join(name)).unwrap();
        assert_eq!(
            bytes,
            fs::read(work.path().join("posicional").join(name)).unwrap()
        );
        assert_eq!(
            bytes,
            clean_image(source, format, expected_quality).unwrap()
        );
    }
}

#[test]
fn invalid_or_conflicting_quality_does_not_write() {
    let work = tempfile::tempdir().unwrap();
    fs::create_dir(work.path().join("originales")).unwrap();
    fs::write(work.path().join("foto.jpg"), JPEG).unwrap();

    for args in [
        &["foto.jpg", "-q", "0"][..],
        &["foto.jpg", "--quality", "101"],
        &["foto.jpg", "--quality", "alta"],
        &["foto.jpg", "--quality"],
        &["originales", "limpias", "foto", "90", "-q", "75"],
        &["--inspect", "foto.jpg", "-q", "85"],
    ] {
        let result = run(METACLEAN, work.path(), args);
        assert_eq!(result.status.code(), Some(2), "{result:?}");
        assert!(!result.stderr.is_empty());
    }
    assert_eq!(fs::read(work.path().join("foto.jpg")).unwrap(), JPEG);
    assert_eq!(names(work.path()), ["foto.jpg", "originales"]);
}

#[test]
fn lossless_flag_keeps_the_image_data_and_falls_back_with_a_warning() {
    let work = tempfile::tempdir().unwrap();
    fs::write(work.path().join("a.png"), PNG).unwrap();
    fs::write(work.path().join("b.jpg"), JPEG).unwrap();

    let output = run(METACLEAN, work.path(), &["a.png", "--lossless"]);
    assert_summary(&output, 0, 1, 0);
    let expected = metadata_cleaner::clean_image_lossless(PNG, Format::Png).unwrap();
    assert_eq!(
        fs::read(work.path().join("a-limpia.png")).unwrap(),
        expected
    );
    assert!(output.stderr.is_empty(), "{output:?}");

    // The fixture is rotated by EXIF, so the pixels must be re-encoded.
    let output = run(METACLEAN, work.path(), &["b.jpg", "-l", "-q", "90"]);
    assert_summary(&output, 0, 1, 0);
    assert!(String::from_utf8_lossy(&output.stderr).contains("Se recodifica"));
    assert_eq!(
        fs::read(work.path().join("b-limpia.jpg")).unwrap(),
        clean_image(JPEG, Format::Jpeg, 90).unwrap()
    );

    let output = run(
        METACLEAN,
        work.path(),
        &["--inspect", "a.png", "--lossless"],
    );
    assert_eq!(output.status.code(), Some(2), "{output:?}");
}

#[test]
fn recursive_batch_mirrors_subfolders_and_skips_the_nested_output() {
    let work = tempfile::tempdir().unwrap();
    let input = work.path().join("fotos");
    fs::create_dir_all(input.join("viaje/dia1")).unwrap();
    fs::create_dir_all(input.join("vacia")).unwrap();
    fs::write(input.join("a.png"), PNG).unwrap();
    fs::write(input.join("viaje/b.webp"), WEBP).unwrap();
    fs::write(input.join("viaje/dia1/c.png"), PNG).unwrap();
    fs::write(input.join("viaje/dia1/d.png"), PNG).unwrap();

    // Without --recursive only the top folder is processed.
    let output = run(METACLEAN, work.path(), &["fotos", "plano"]);
    assert_summary(&output, 0, 1, 0);

    // The output folder lives inside the input and must not be read again.
    let output = run(METACLEAN, work.path(), &["fotos", "fotos/limpias", "-r"]);
    assert_summary(&output, 0, 4, 0);
    let out = input.join("limpias");
    assert_eq!(names(&out), ["clean001.png", "viaje"]);
    assert_eq!(names(&out.join("viaje")), ["clean001.webp", "dia1"]);
    assert_eq!(
        names(&out.join("viaje/dia1")),
        ["clean001.png", "clean002.png"]
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("viaje/dia1/c.png"), "{stdout}");

    let single = run(METACLEAN, work.path(), &["fotos/a.png", "-r"]);
    assert_eq!(single.status.code(), Some(2), "{single:?}");
}

#[test]
fn dry_run_lists_the_plan_without_creating_or_reading_anything() {
    let work = tempfile::tempdir().unwrap();
    let input = work.path().join("fotos");
    fs::create_dir_all(input.join("sub")).unwrap();
    fs::write(input.join("a.png"), PNG).unwrap();
    fs::write(input.join("sub/roto.jpg"), b"no es una imagen").unwrap();

    let output = run(
        METACLEAN,
        work.path(),
        &["fotos", "salida", "-r", "--dry-run"],
    );
    assert_summary(&output, 0, 2, 0);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("a.png → clean001.png (simulación)"),
        "{stdout}"
    );
    assert!(
        stdout.contains("sub/roto.jpg → sub/clean001.jpg"),
        "{stdout}"
    );
    assert!(!work.path().join("salida").exists());

    // A real run would not overwrite, and the simulation says so.
    fs::create_dir_all(work.path().join("salida")).unwrap();
    fs::write(work.path().join("salida/clean001.png"), b"previo").unwrap();
    let output = run(METACLEAN, work.path(), &["fotos", "salida", "-n"]);
    assert_summary(&output, 1, 0, 1);
    assert_eq!(
        fs::read(work.path().join("salida/clean001.png")).unwrap(),
        b"previo"
    );

    let output = run(METACLEAN, work.path(), &["fotos/a.png", "--dry-run"]);
    assert_summary(&output, 0, 1, 0);
    assert_eq!(names(&input), ["a.png", "sub"]);

    let output = run(METACLEAN, work.path(), &["--inspect", "fotos/a.png", "-n"]);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
}

#[test]
fn json_prints_one_escaped_object_per_file_and_a_summary() {
    let work = tempfile::tempdir().unwrap();
    let input = work.path().join("fotos");
    fs::create_dir_all(&input).unwrap();
    fs::write(input.join("a\"b.png"), PNG).unwrap();
    fs::write(input.join("roto.jpg"), b"no es una imagen").unwrap();

    let output = run(METACLEAN, work.path(), &["fotos", "salida", "--json"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    let lines: Vec<_> = stdout.lines().collect();
    assert_eq!(
        lines[0],
        r#"{"source":"a\"b.png","destination":"clean001.png","status":"ok"}"#
    );
    assert!(lines[1].starts_with(
        r#"{"source":"roto.jpg","destination":"clean002.jpg","status":"error","error":"#
    ));
    assert_eq!(lines[2], r#"{"processed":1,"failed":1,"dry_run":false}"#);
    assert_eq!(lines.len(), 3);
    // Per-file failures live in the JSON stream, not in stderr.
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);

    let output = run(METACLEAN, work.path(), &["fotos", "otra", "--json", "-n"]);
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains(r#""status":"dry-run""#), "{stdout}");
    assert!(stdout.ends_with("{\"processed\":2,\"failed\":0,\"dry_run\":true}\n"));
    assert!(!work.path().join("otra").exists());
}

#[test]
fn parallel_batch_reports_in_name_order_and_validates_jobs() {
    let work = tempfile::tempdir().unwrap();
    let input = work.path().join("fotos");
    fs::create_dir_all(&input).unwrap();
    for number in 0..24 {
        let (name, bytes): (_, &[u8]) = if number == 7 {
            (format!("f{number:02}.jpg"), b"no es una imagen")
        } else {
            (format!("f{number:02}.png"), PNG)
        };
        fs::write(input.join(name), bytes).unwrap();
    }

    let sequential = run(
        METACLEAN,
        work.path(),
        &["fotos", "uno", "-j", "1", "--json"],
    );
    let parallel = run(
        METACLEAN,
        work.path(),
        &["fotos", "varios", "-j", "8", "--json"],
    );
    assert_eq!(sequential.status.code(), Some(1));
    assert_eq!(sequential.stdout, parallel.stdout);
    let stdout = String::from_utf8(parallel.stdout).unwrap();
    assert!(
        stdout
            .lines()
            .nth(7)
            .unwrap()
            .contains(r#""status":"error""#)
    );
    assert!(stdout.ends_with("{\"processed\":23,\"failed\":1,\"dry_run\":false}\n"));
    assert_eq!(
        names(&work.path().join("uno")),
        names(&work.path().join("varios"))
    );

    for bad in ["0", "-1", "x"] {
        let output = run(METACLEAN, work.path(), &["fotos", "otra", "--jobs", bad]);
        assert_eq!(output.status.code(), Some(2), "{bad}: {output:?}");
    }
    assert!(!work.path().join("otra").exists());
}

#[test]
fn heic_is_cleaned_without_loss_even_without_the_flag() {
    let work = tempfile::tempdir().unwrap();
    let heic = include_bytes!("fixtures/rust/07-exif.heic");
    fs::write(work.path().join("foto.HEIC"), heic).unwrap();

    let output = run(METACLEAN, work.path(), &["--inspect", "foto.HEIC"]);
    assert!(String::from_utf8_lossy(&output.stdout).contains("EXIF: sí"));

    let output = run(METACLEAN, work.path(), &["foto.HEIC", "-q", "50"]);
    assert_summary(&output, 0, 1, 0);
    assert!(output.stderr.is_empty(), "{output:?}");
    let clean = fs::read(work.path().join("foto-limpia.HEIC")).unwrap();
    assert_eq!(
        clean,
        metadata_cleaner::clean_image_lossless(heic, Format::Heic).unwrap()
    );

    let output = run(METACLEAN, work.path(), &["--inspect", "foto-limpia.HEIC"]);
    assert!(String::from_utf8_lossy(&output.stdout).contains("EXIF: no"));

    // A batch picks up .heic and .heif files by extension.
    fs::create_dir_all(work.path().join("lote")).unwrap();
    fs::write(work.path().join("lote/a.heif"), heic).unwrap();
    let output = run(METACLEAN, work.path(), &["lote", "salida"]);
    assert_summary(&output, 0, 1, 0);
    assert_eq!(names(&work.path().join("salida")), ["clean001.heif"]);
}
