# 🚀 Inicio Rápido - Metadata Cleaner

## Instalación

Con [uv](https://docs.astral.sh/uv/getting-started/installation/) instalado, ejecuta desde la raíz del repositorio:

```bash
uv tool install .
```

## Uso inmediato

Puedes ejecutar `metadata-cleaner` desde cualquier carpeta.

### Ejemplo 1: Limpieza básica

```bash
metadata-cleaner ./mis_fotos ./fotos_limpias
```

### Ejemplo 2: Con prefijo personalizado

```bash
metadata-cleaner ./vacaciones ./vacaciones_sin_gps foto
```

### Ejemplo 3: Ajustar calidad JPEG

```bash
metadata-cleaner ./originales ./optimizadas img 90
```

## Desde Python

Instala el paquete en el entorno de tu script con `python -m pip install /ruta/al/metadata_cleaner`.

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
metadata-cleaner --help
```

## ¿Problemas?

- **Comando no encontrado**: Ejecuta `uv tool update-shell` y abre una nueva terminal
- **Carpeta no existe**: Verifica las rutas de entrada
- **Error en imagen**: Revisa que sea un formato soportado (JPEG/PNG/WebP)

---

**¡Ya estás listo para proteger tu privacidad! 🔒**
