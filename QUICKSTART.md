# 🚀 Inicio Rápido - Metadata Cleaner

## Instalación en 30 segundos

```bash
# 1. Clonar o descargar el proyecto
cd metadata-cleaner

# 2. Crear entorno virtual
python -m venv venv

# 3. Activar entorno virtual
# Windows:
venv\Scripts\activate
# Linux/Mac:
source venv/bin/activate

# 4. Instalar dependencias
pip install -e .

# 5. ¡Listo! Verificar instalación
python verificar_instalacion.py
```

## Uso inmediato

### Ejemplo 1: Limpieza básica

```bash
python -m metadata_cleaner ./mis_fotos ./fotos_limpias
```

### Ejemplo 2: Con prefijo personalizado

```bash
python -m metadata_cleaner ./vacaciones ./vacaciones_sin_gps foto
```

### Ejemplo 3: Ajustar calidad JPEG

```bash
python -m metadata_cleaner ./originales ./optimizadas img 90
```

## Desde Python

```python
from metadata_cleaner import eliminar_metadatos_forense

procesados, errores = eliminar_metadatos_forense(
    carpeta_entrada="./originales",
    carpeta_salida="./limpias",
    prefijo="clean",
    calidad=95
)

print(f"✅ {procesados} archivos procesados")
```

## Próximos pasos

1. 📖 Lee el [README.md](README.md) completo
2. 💡 Revisa los [ejemplos](examples/)
3. 🔧 Consulta la [documentación técnica](docs/TECHNICAL.md)
4. 🤝 Lee la [guía de contribución](CONTRIBUTING.md)

## Ayuda

```bash
# Ver todas las opciones
python -m metadata_cleaner

# Verificar que todo funciona
python verificar_instalacion.py
```

## ¿Problemas?

- **ImportError**: Asegúrate de haber activado el entorno virtual
- **Carpeta no existe**: Verifica las rutas de entrada
- **Error en imagen**: Revisa que sea un formato soportado (JPEG/PNG/WebP)

---

**¡Ya estás listo para proteger tu privacidad! 🔒**
