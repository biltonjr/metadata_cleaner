# metaclean

CLI en Rust para limpiar metadatos de imágenes JPEG, PNG, WebP estáticas y HEIC. Procesa archivos individuales o carpetas en tu máquina. Retira EXIF, GPS, IPTC, XMP, perfiles ICC de origen, comentarios y texto almacenado como metadatos.

## Compilar

Necesitas Rust 1.88 o superior y Cargo. Desde la raíz del repositorio:

```bash
cargo build --release --locked
./target/release/metaclean --version
./target/release/metaclean --help
```

`--version` (`-V`) imprime la versión del binario y `--help` (`-h`) incluye ejemplos de uso. El alias `metadata-cleaner` acepta los mismos argumentos.

## Inspeccionar metadatos

```bash
./target/release/metaclean --inspect foto.jpg
./target/release/metaclean --inspect foto-limpia.jpg
```

`--inspect` lee el contenedor de una imagen sin modificar el archivo. Indica la presencia de EXIF, GPS dentro de EXIF, IPTC/Photoshop, XMP, perfiles ICC, comentarios y texto PNG. El informe muestra categorías, sin imprimir coordenadas ni otros valores. Si el bloque EXIF es ilegible, el resultado para GPS aparece como indeterminado.

## Limpiar un archivo

```bash
./target/release/metaclean foto.jpg
./target/release/metaclean foto.jpg salida.jpg
./target/release/metaclean foto.jpg -q 85
./target/release/metaclean foto.jpg -i
```

Con un solo argumento, `metaclean` crea `foto-limpia.jpg` al lado del original. Si le das una salida, usa ese nombre y conserva el formato. Si el nombre de salida lleva extensión, debe corresponder al formato original.

Las copias conservan los archivos existentes en el destino. Para reemplazar un archivo individual, usa `-i` o `--in-place`. El CLI verifica los datos limpios, los escribe en un archivo temporal junto al original y después reemplaza el archivo. Este modo requiere un archivo regular.

## Limpiar una carpeta

```bash
./target/release/metaclean ./originales ./limpias
./target/release/metaclean ./originales ./limpias --quality 85
./target/release/metaclean ./originales ./limpias foto 90
```

Las carpetas deben ser distintas. El CLI procesa los archivos directamente en la entrada y numera las copias por nombre, como `clean001.jpg`. El prefijo predeterminado es `clean`.

El lote continúa si una imagen falla. Los archivos animados se omiten y cuentan como errores. El código de salida es `0` para una ejecución sin errores, `1` si falla algún archivo o el acceso a una ruta y `2` para argumentos inválidos.

## Limpieza sin pérdida

```bash
./target/release/metaclean foto.jpg --lossless
./target/release/metaclean ./originales ./limpias -l
```

`--lossless` (`-l`) elimina los metadatos editando el contenedor. Los datos comprimidos de la imagen se copian byte a byte, así que los píxeles no cambian, no hay degradación y el proceso es más rápido. También descarta los bytes añadidos tras el final del archivo.

Dos casos requieren tocar los píxeles: una orientación EXIF distinta de 1 y un perfil ICC, que se convierte a sRGB antes de borrarse. En esos archivos el CLI muestra un aviso y recodifica con el modo normal, usando `--quality`. Las animaciones siguen sin soporte.

## Subcarpetas, simulación y JSON

```bash
./target/release/metaclean ./fotos ./limpias --recursive
./target/release/metaclean ./fotos ./limpias -r --dry-run
./target/release/metaclean ./fotos ./limpias --json
```

- `--recursive` (`-r`) procesa también las subcarpetas y reproduce su estructura en la salida. Cada carpeta numera sus imágenes por separado. No sigue enlaces simbólicos a carpetas, y omite la carpeta de salida si está dentro de la entrada.
- `--dry-run` (`-n`) muestra qué se procesaría y con qué nombre, sin escribir archivos ni crear carpetas. No lee las imágenes, así que no detecta archivos dañados. Sí avisa si el destino ya existe.
- `--json` imprime un objeto por línea con `source`, `destination`, `status` (`ok`, `dry-run` o `error`) y `error` si falla. La última línea es el resumen: `{"processed":2,"failed":0,"dry_run":false}`. Los errores por archivo van en el JSON y no en stderr.

## Procesamiento en paralelo

Los lotes limpian varias imágenes a la vez, una por núcleo disponible. El resumen y la salida `--json` siguen el orden por nombre, igual que con un solo hilo. `--jobs N` (`-j N`) limita cuántas imágenes se procesan a la vez. Úsalo si las imágenes son muy grandes y quieres consumir menos memoria: `-j 1` equivale al proceso secuencial.

## HEIC y HEIF

```bash
./target/release/metaclean --inspect foto.heic
./target/release/metaclean foto.heic
```

Los archivos `.heic` y `.heif` (fotos de iPhone) se limpian siempre sin pérdida: `metaclean` no decodifica HEVC, así que no hay `--lossless` ni `--quality` que aplicar. El CLI elimina los elementos EXIF (incluido el GPS), XMP y otros metadatos del contenedor, recorta sus bytes de `mdat` y recalcula los desplazamientos del resto. Antes de guardar comprueba que los datos de cada imagen restante, miniaturas incluidas, son idénticos a los del original.

Se conservan la rotación (`irot`, `imir`) y el espacio de color, incluido su perfil ICC, porque forman parte de cómo se muestra la imagen. Las secuencias HEIF y los archivos con metadatos fuera de `mdat` se rechazan con un error.

## Calidad

`-q` y `--quality` aceptan un entero de `1` a `100` para JPEG y WebP, tanto en archivos individuales como en lotes. El valor predeterminado es `95`. JPEG y WebP usan compresión con pérdida incluso a `100`. PNG usa compresión sin pérdida.

Por compatibilidad, un lote también puede indicar la calidad como cuarto argumento posicional. Usa una sola forma de indicar la calidad en cada llamada.

## Pruebas

```bash
cargo test --locked
```

El [informe del benchmark](docs/RUST_BENCHMARK.md) documenta la comparación con la versión anterior.

## Integración continua y versiones

[`ci.yml`](.github/workflows/ci.yml) se ejecuta en cada push a `main` y en cada pull request. Comprueba el formato (`cargo fmt --check`), `clippy` sin avisos, las pruebas en Linux, macOS y Windows, y que el proyecto compile con Rust 1.88.

Para publicar una versión, sube la misma versión de `Cargo.toml` como etiqueta:

```bash
git tag v0.2.0
git push origin v0.2.0
```

[`release.yml`](.github/workflows/release.yml) comprueba que la etiqueta coincida con `Cargo.toml`, compila `metaclean` y `metadata-cleaner` para Linux x86_64, macOS (Apple Silicon e Intel) y Windows x86_64, y los adjunta a un release de GitHub junto con `SHA256SUMS`.

[Licencia MIT](LICENSE)
