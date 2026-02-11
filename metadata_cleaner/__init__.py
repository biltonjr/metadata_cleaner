"""
Metadata Cleaner - Limpiador forense de metadatos de imágenes

Este paquete proporciona herramientas para eliminar completamente todos los
metadatos de archivos de imagen (EXIF, IPTC, XMP, etc.) mediante 
reconstrucción pixel a pixel.
"""

__version__ = "1.0.0"
__author__ = "Metadata Cleaner Contributors"
__license__ = "MIT"

from .cleaner import eliminar_metadatos_forense, verificar_limpieza

__all__ = ['eliminar_metadatos_forense', 'verificar_limpieza']
