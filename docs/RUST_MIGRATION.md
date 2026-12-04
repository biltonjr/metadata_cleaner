# Contrato de migración del CLI a Rust

## Interfaz

```text
metaclean <carpeta_entrada> <carpeta_salida> [prefijo] [calidad]
metaclean --help
```

- `metadata-cleaner` es un alias que acepta los mismos argumentos posicionales.
- El prefijo predeterminado es `clean` y forma parte del nombre del archivo. Se rechazan los separadores de ruta en el prefijo. La calidad predeterminada es `95`. Se aceptan enteros de `1` a `100`. La calidad afecta a JPEG y WebP. PNG se escribe sin pérdida.
- Se procesan archivos directamente dentro de la carpeta de entrada, sin recorrer subcarpetas. Se reconocen `.jpg`, `.jpeg`, `.png` y `.webp` sin distinguir mayúsculas. Se conserva el formato.
- Se ordenan los candidatos por nombre y se numeran desde uno con un mínimo de tres dígitos. Se conserva la extensión en minúsculas. Si `a.jpg` falla y `b.PNG` se procesa, la salida de `b.PNG` es `clean002.png`.
- Las rutas relativas se resuelven desde el directorio de trabajo. La carpeta de salida se crea si hace falta. Se rechaza usar la misma carpeta para entrada y salida.

## Limpieza y conservación de la imagen

- Aplicar la orientación EXIF a los píxeles antes de retirar el EXIF. Las dimensiones y la posición del contenido deben coincidir con la orientación visible de la entrada.
- Conservar los colores y la transparencia de los PNG indexados. En las pruebas PNG se comparan los píxeles decodificados como RGBA. Para JPEG y WebP con pérdida se comprueban dimensiones, orientación y apariencia con tolerancia a la compresión. El canal alfa de WebP se conserva.
- Eliminar EXIF y GPS, IPTC, XMP, perfiles ICC de origen, comentarios y texto incrustado en los formatos que los admiten. La verificación admite los datos estructurales del formato, como la paleta y la transparencia del PNG.
- Convertir los perfiles ICC RGB o de escala de grises a sRGB antes de retirarlos. Si el perfil es incompatible con los píxeles decodificados o falla la conversión, se reporta un error. Los PNG sin ICC conservan las indicaciones de color de `gAMA`, `cHRM`, `sRGB` y `cICP`.
- En la primera versión, un PNG animado o WebP animado se reporta como formato sin soporte de animación y se omite. El lote continúa con los demás archivos.

## Archivos de salida y resultado del lote

- Verificar la salida antes de publicarla. Si la escritura o la verificación falla, no debe quedar un archivo parcial. Si el nombre de destino ya existe, se conserva ese archivo, se comunica el conflicto y se continúa con el lote.
- Código `0` para ayuda o lote sin errores. Una carpeta sin imágenes admitidas muestra un resumen de cero archivos.
- Código `1` si falla alguna imagen o hay un error de acceso a la entrada o salida. El resumen indica cuántas imágenes se procesaron y cuántas fallaron.
- Código `2` para argumentos inválidos. El CLI explica qué argumento debe corregirse.

Los [casos de prueba](../tests/fixtures/rust/README.md) concretan las comprobaciones de metadatos, imagen y comportamiento por lotes.

La [comparación de los CLI](RUST_BENCHMARK.md) recoge las mediciones de tiempo, memoria y tamaño, junto con el resultado del lote de referencia.
