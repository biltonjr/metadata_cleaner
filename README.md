# metaclean

CLI en Rust para limpiar metadatos de imágenes JPEG, PNG y WebP estáticas. Procesa archivos individuales o carpetas en tu máquina. Retira EXIF, GPS, IPTC, XMP, perfiles ICC de origen, comentarios y texto almacenado como metadatos.

## Compilar

Necesitas Rust 1.88 o superior y Cargo. Desde la raíz del repositorio:

```bash
cargo build --release --locked
./target/release/metaclean --help
```

El alias `metadata-cleaner` acepta los mismos argumentos.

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
./target/release/metaclean foto.jpg -i
```

Con un solo argumento, `metaclean` crea `foto-limpia.jpg` al lado del original. Si le das una salida, usa ese nombre y conserva el formato. Si el nombre de salida lleva extensión, debe corresponder al formato original.

Las copias conservan los archivos existentes en el destino. Para reemplazar un archivo individual, usa `-i` o `--in-place`. El CLI verifica los datos limpios, los escribe en un archivo temporal junto al original y después reemplaza el archivo. Este modo requiere un archivo regular.

## Limpiar una carpeta

```bash
./target/release/metaclean ./originales ./limpias
./target/release/metaclean ./originales ./limpias foto 90
```

Las carpetas deben ser distintas. El CLI procesa los archivos directamente en la entrada y numera las copias por nombre, como `clean001.jpg`. El prefijo predeterminado es `clean`.

La calidad predeterminada es `95` para JPEG y WebP. En lotes puedes ajustarla entre `1` y `100`. PNG se codifica sin pérdida.

El lote continúa si una imagen falla. Los archivos animados se omiten y cuentan como errores. El código de salida es `0` para una ejecución sin errores, `1` si falla algún archivo o el acceso a una ruta y `2` para argumentos inválidos.

## Pruebas

```bash
cargo test --locked
```

El [informe del benchmark](docs/RUST_BENCHMARK.md) documenta la comparación con la versión anterior.

[Licencia MIT](LICENSE)
