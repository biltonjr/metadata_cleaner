use std::{
    fs,
    path::Path,
    process::{Command, Output, Stdio},
};

const METACLEAN: &str = env!("CARGO_BIN_EXE_metaclean");
const ALIAS: &str = env!("CARGO_BIN_EXE_metadata-cleaner");
const PNG: &[u8] = include_bytes!("fixtures/rust/02-paleta-alfa.png");
const JPEG: &[u8] = include_bytes!("fixtures/rust/01-orientacion-gps.jpg");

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
    assert_summary(&output, 1, 3, 3);
    let errors = String::from_utf8_lossy(&output.stderr);
    for file in ["03-animado.png", "04-animado.webp", "05-danado.jpg"] {
        assert!(errors.contains(file), "{errors}");
    }
    assert_eq!(
        names(&work.path().join("limpias")),
        ["clean001.jpg", "clean002.png", "clean006.webp"]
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
