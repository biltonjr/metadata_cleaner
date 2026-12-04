# Documentación Técnica

## Arquitectura del proyecto

```
metadata-cleaner/
├── metadata_cleaner/          # Paquete principal
│   ├── __init__.py           # Inicialización del paquete
│   ├── __main__.py           # Punto de entrada CLI
│   └── cleaner.py            # Lógica principal de limpieza
├── examples/                  # Ejemplos de uso
│   ├── uso_biblioteca.py     # Ejemplos como biblioteca
│   └── README.md             # Guía de ejemplos
├── docs/                      # Documentación adicional
├── tests/                     # Tests (TODO)
├── README.md                  # Documentación principal
├── LICENSE                    # Licencia MIT
├── requirements.txt           # Dependencias
├── pyproject.toml             # Configuración de empaquetado y del comando
└── .gitignore                # Archivos ignorados por git
```

## Módulos

### `cleaner.py`

Contiene la lógica principal de limpieza de metadatos.

#### Función principal: `eliminar_metadatos_forense`

**Parámetros:**
- `carpeta_entrada` (str): Ruta a carpeta con imágenes originales
- `carpeta_salida` (str): Ruta donde guardar imágenes limpias
- `prefijo` (str): Prefijo para nombres de archivo (default: "clean")
- `calidad` (int): Calidad JPEG 1-100 (default: 95)

**Retorno:**
- `tuple[int, int]`: (archivos_procesados, archivos_con_error)

**Proceso:**
1. Valida carpetas y lista archivos soportados
2. Para cada imagen:
   - Extrae datos de píxeles
   - Crea imagen nueva vacía
   - Aplica píxeles sin metadatos
   - Convierte formato si es necesario
   - Guarda en buffer intermedio
   - Recarga sin metadatos
   - Guarda archivo final
   - Verifica limpieza
3. Reporta estadísticas

#### Función auxiliar: `verificar_limpieza`

**Parámetros:**
- `ruta_archivo` (str): Ruta al archivo a verificar

**Comportamiento:**
- Verifica presencia de tags EXIF
- Alerta sobre metadatos residuales
- Ignora metadatos estándar de formato

## Formatos soportados

### JPEG/JPG

- **Lectura**: Soporta todos los modos de color
- **Escritura**: RGB solamente
- **Metadatos eliminados**: EXIF, IPTC, XMP, ICC, comentarios
- **Configuración**:
  - `quality`: 1-100 (controla compresión)
  - `optimize`: True (mejor compresión)
  - `progressive`: False (carga secuencial)
  - `exif`: b'' (sin EXIF)
  - `icc_profile`: None (sin perfil ICC)

### PNG

- **Lectura**: Todos los modos
- **Escritura**: Preserva modo original
- **Metadatos eliminados**: tEXt, iTXt, zTXt chunks
- **Configuración**:
  - `optimize`: True
  - `compress_level`: 9 (máxima compresión)

### WebP

- **Lectura**: Todos los modos
- **Escritura**: RGB/RGBA
- **Metadatos eliminados**: EXIF, XMP, ICC
- **Configuración**:
  - `quality`: 1-100
  - `method`: 6 (mejor compresión)
  - `exif`: b'' (sin EXIF)
  - `icc_profile`: None

## Técnicas de limpieza

### 1. Reconstrucción pixel a pixel

```python
# Extraer solo píxeles
datos_pixeles = list(img.getdata())

# Crear imagen nueva vacía
img_limpia = Image.new(modo, tamaño)

# Aplicar píxeles sin metadatos
img_limpia.putdata(datos_pixeles)
```

### 2. Buffer intermedio

```python
# Guardar en memoria
buffer = BytesIO()
img_limpia.save(buffer, format='JPEG', exif=b'')

# Recargar para garantizar limpieza
buffer.seek(0)
img_final = Image.open(buffer)
```

### 3. Conversión de transparencias

Para JPEG (no soporta alpha):

```python
if img_limpia.mode == 'RGBA':
    # Crear fondo blanco
    fondo = Image.new('RGB', tamaño, (255, 255, 255))
    # Pegar con máscara de transparencia
    fondo.paste(img_limpia, mask=img_limpia.split()[3])
    img_limpia = fondo
```

## Dependencias

### Pillow (PIL Fork)

- **Versión**: >= 10.0.0
- **Uso**: Procesamiento de imágenes
- **Funcionalidades usadas**:
  - `Image.open()`: Lectura de imágenes
  - `Image.new()`: Creación de imágenes vacías
  - `Image.save()`: Escritura con configuración
  - `getdata()`: Extracción de píxeles
  - `putdata()`: Aplicación de píxeles

### piexif

- **Versión**: >= 1.1.3
- **Uso**: Manejo de datos EXIF (importado pero no usado activamente)
- **Nota**: Disponible para expansión futura

## Rendimiento

### Factores que afectan el tiempo de procesamiento

1. **Tamaño de imagen**: Mayor resolución = más tiempo
2. **Formato**: PNG es más lento que JPEG
3. **Calidad JPEG**: Mayor calidad = archivos más grandes
4. **Disco I/O**: SSD vs HDD

### Optimizaciones implementadas

- Procesamiento secuencial (memoria constante)
- Uso de buffers en memoria
- Optimización de compresión activada
- Listado ordenado de archivos

### Mejoras futuras posibles

- [ ] Procesamiento paralelo con multiprocessing
- [ ] Modo streaming para imágenes muy grandes
- [ ] Caché de configuraciones
- [ ] Barra de progreso detallada

## Testing

### Casos de prueba recomendados

1. **Formatos básicos**:
   - JPEG RGB
   - PNG RGB/RGBA
   - WebP RGB/RGBA

2. **Modos de color especiales**:
   - Escala de grises
   - Paleta de colores
   - CMYK (conversión a RGB)

3. **Casos extremos**:
   - Imágenes muy grandes (>10MB)
   - Imágenes muy pequeñas (1x1 px)
   - Nombres de archivo especiales
   - Carpetas vacías

4. **Metadatos complejos**:
   - GPS completo
   - Múltiples tags EXIF
   - XMP extendido
   - Perfiles ICC personalizados

## Seguridad

### Consideraciones de privacidad

- ✅ No se mantienen copias intermedias
- ✅ No se registran nombres de archivos originales
- ✅ Nombres secuenciales evitan identificación
- ✅ Proceso local (no envía datos a internet)

### Validaciones implementadas

- Verificación de existencia de carpetas
- Validación de rango de calidad (1-100)
- Manejo de errores por archivo individual
- Try-catch para evitar crashes

## API Reference

### Importación

```python
from metadata_cleaner import eliminar_metadatos_forense, verificar_limpieza
```

### Uso programático completo

```python
import os
from metadata_cleaner import eliminar_metadatos_forense

def limpiar_mis_fotos():
    # Configuración
    entrada = "./mis_fotos"
    salida = "./fotos_limpias"
    
    # Validar entrada
    if not os.path.exists(entrada):
        raise ValueError(f"Carpeta no encontrada: {entrada}")
    
    # Ejecutar limpieza
    try:
        procesados, errores = eliminar_metadatos_forense(
            carpeta_entrada=entrada,
            carpeta_salida=salida,
            prefijo="foto_limpia",
            calidad=95
        )
        
        # Verificar resultados
        if errores > 0:
            print(f"⚠️ Hubo {errores} errores")
        
        if procesados == 0:
            print("⚠️ No se procesaron archivos")
        
        return procesados > 0 and errores == 0
        
    except Exception as e:
        print(f"❌ Error: {e}")
        return False
```

## FAQ Técnicas

**Q: ¿Por qué no simplemente eliminar los tags EXIF?**

A: Los metadatos pueden estar en múltiples lugares (EXIF, IPTC, XMP, comentarios, chunks custom). La reconstrucción pixel a pixel garantiza eliminarlos todos.

**Q: ¿Se pierde calidad en el proceso?**

A: Para JPEG sí hay recompresión (configurable 1-100). PNG es sin pérdida si no se cambia el formato.

**Q: ¿Por qué usar un buffer intermedio?**

A: Garantiza que Pillow no copie metadatos residuales durante el guardado final.

**Q: ¿Soportará RAW en el futuro?**

A: Posiblemente, pero requeriría dependencias adicionales (rawpy, imageio).
