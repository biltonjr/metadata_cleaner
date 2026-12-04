# metaclean

CLI en Rust para limpiar metadatos de imágenes JPEG, PNG y WebP estáticas. Procesa carpetas en tu máquina y crea copias en una carpeta de salida. Retira EXIF, GPS, IPTC, XMP, perfiles ICC de origen, comentarios y texto almacenado como metadatos.

## Compilar y usar

Necesitas Rust 1.88 o superior y Cargo. Desde la raíz del repositorio:

```bash
cargo build --release --locked
./target/release/metaclean ./originales ./limpias
./target/release/metaclean ./originales ./limpias foto 90
./target/release/metaclean --help
```

Las carpetas de entrada y salida deben ser distintas. El CLI procesa los archivos directamente en la entrada y conserva los originales y las copias que ya existan en la salida. Las copias se numeran por orden de nombre de entrada, como `clean001.jpg`. El alias `metadata-cleaner` acepta los mismos argumentos.

El prefijo predeterminado es `clean`. La calidad predeterminada es `95` y se puede ajustar de `1` a `100` para JPEG y WebP. PNG se codifica sin pérdida.

El lote continúa si una imagen falla. Los archivos animados se omiten y cuentan como errores. El código de salida es `0` para un lote sin errores, `1` si falla el lote o algún archivo y `2` para argumentos inválidos.

## Pruebas

```bash
cargo test --locked
```

El [informe del benchmark](docs/RUST_BENCHMARK.md) documenta la comparación con la versión anterior.

[Licencia MIT](LICENSE)
