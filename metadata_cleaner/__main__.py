#!/usr/bin/env python3
"""
Punto de entrada CLI para Metadata Cleaner
"""
import os
import sys
from .cleaner import eliminar_metadatos_forense


def main():
    """Función principal del CLI"""
    mostrar_ayuda = sys.argv[1:] in (["-h"], ["--help"])
    if mostrar_ayuda or len(sys.argv) < 3:
        print("═" * 60)
        print("🔒 LIMPIADOR FORENSE DE METADATOS")
        print("═" * 60)
        print("\nUso:")
        print("  metadata-cleaner <carpeta_entrada> <carpeta_salida> [prefijo] [calidad]")
        print("\nEjemplos:")
        print("  metadata-cleaner ./originales ./limpias")
        print("  metadata-cleaner ./fotos ./output foto 90")
        print("\nParámetros:")
        print("  carpeta_entrada : Carpeta con imágenes originales")
        print("  carpeta_salida  : Carpeta para imágenes limpias")
        print("  prefijo         : Prefijo para nombres (default: 'clean')")
        print("  calidad         : Calidad JPEG/WebP 1-100 (default: 95)")
        print("\nFormatos soportados:")
        print("  • JPEG/JPG")
        print("  • PNG")
        print("  • WebP")
        print("═" * 60)
        return 0 if mostrar_ayuda else 1

    carpeta_entrada = sys.argv[1]
    carpeta_salida = sys.argv[2]
    prefijo = sys.argv[3] if len(sys.argv) > 3 else "clean"
    calidad = int(sys.argv[4]) if len(sys.argv) > 4 else 95

    if not os.path.isdir(carpeta_entrada):
        print(f"❌ Error: '{carpeta_entrada}' no existe")
        sys.exit(1)

    if not 1 <= calidad <= 100:
        print("❌ Error: La calidad debe estar entre 1-100")
        sys.exit(1)

    eliminar_metadatos_forense(carpeta_entrada, carpeta_salida, prefijo, calidad)


if __name__ == "__main__":
    sys.exit(main())
