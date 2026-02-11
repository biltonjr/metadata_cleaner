# Ejemplos de Uso

Esta carpeta contiene ejemplos prácticos de cómo usar Metadata Cleaner.

## Archivos de ejemplo

### `uso_biblioteca.py`

Muestra diferentes formas de usar Metadata Cleaner como biblioteca Python:

- **Ejemplo 1**: Limpieza básica con parámetros por defecto
- **Ejemplo 2**: Limpieza con prefijo y calidad personalizados
- **Ejemplo 3**: Procesamiento de alta calidad para uso profesional
- **Ejemplo 4**: Procesamiento batch de múltiples carpetas

## Cómo ejecutar los ejemplos

```bash
# Desde el directorio raíz del proyecto
cd examples

# Ejecutar el script de ejemplos
python uso_biblioteca.py
```

## Estructura de carpetas para pruebas

Para probar los ejemplos, crea las siguientes carpetas y añade imágenes:

```
examples/
├── imagenes_originales/     # Para ejemplo 1
├── fotos_vacaciones/        # Para ejemplo 2
├── portfolio_original/      # Para ejemplo 3
└── eventos/                 # Para ejemplo 4
    ├── boda/
    ├── cumpleanos/
    └── graduacion/
```

## Notas

- Los ejemplos crearán automáticamente las carpetas de salida
- Las carpetas de salida contendrán las imágenes limpias
- Puedes modificar los ejemplos según tus necesidades

## Ejemplo visual

**Antes de ejecutar:**
```
examples/
└── imagenes_originales/
    ├── foto1.jpg  [GPS: -12.0464, -77.0428]
    ├── foto2.jpg  [Camera: Canon EOS R5]
    └── foto3.png  [Software: Photoshop]
```

**Después de ejecutar:**
```
examples/
└── imagenes_limpias/
    ├── clean001.jpg  [Sin metadatos ✅]
    ├── clean002.jpg  [Sin metadatos ✅]
    └── clean003.png  [Sin metadatos ✅]
```

### Verificar que los metadatos se eliminaron

```bash
# Usando exiftool (si lo tienes instalado)
exiftool imagenes_limpias/clean001.jpg

# Usando Python
python -c "from PIL import Image; img = Image.open('imagenes_limpias/clean001.jpg'); print(img.info)"
```
