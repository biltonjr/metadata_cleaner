#!/usr/bin/env python3
"""
Limpiador forense de metadatos - Elimina TODOS los rastros
"""
import os
from PIL import Image
from io import BytesIO


def eliminar_metadatos_forense(carpeta_entrada, carpeta_salida, prefijo="clean", calidad=95):
    """
    Elimina TODO metadato mediante reconstrucción pixel a pixel
    
    Args:
        carpeta_entrada (str): Ruta a la carpeta con imágenes originales
        carpeta_salida (str): Ruta donde se guardarán las imágenes limpias
        prefijo (str): Prefijo para los nombres de archivo (default: 'clean')
        calidad (int): Calidad de compresión JPEG 1-100 (default: 95)
    
    Returns:
        tuple: (archivos_procesados, archivos_con_error)
    """
    os.makedirs(carpeta_salida, exist_ok=True)
    extensiones = ('.jpg', '.jpeg', '.png', '.webp')
    archivos = sorted([f for f in os.listdir(carpeta_entrada) 
                      if f.lower().endswith(extensiones)])

    if not archivos:
        print("❌ No se encontraron imágenes.")
        return 0, 0

    print(f"🔒 Iniciando limpieza forense de {len(archivos)} archivos...\n")
    
    procesados = 0
    errores = 0

    for i, nombre_archivo in enumerate(archivos, start=1):
        ruta_entrada = os.path.join(carpeta_entrada, nombre_archivo)
        extension = os.path.splitext(nombre_archivo)[1].lower()
        nuevo_nombre = f"{prefijo}{i:03d}{extension}"
        ruta_salida = os.path.join(carpeta_salida, nuevo_nombre)

        try:
            # MÉTODO 1: Reconstrucción completa de imagen
            with Image.open(ruta_entrada) as img:
                # Extraer solo datos de píxeles (sin metadata)
                modo = img.mode
                tamaño = img.size
                datos_pixeles = list(img.getdata())

                # Crear imagen nueva desde cero
                img_limpia = Image.new(modo, tamaño)
                img_limpia.putdata(datos_pixeles)

                # Convertir a RGB si es necesario para JPEG
                if extension in ('.jpg', '.jpeg'):
                    if img_limpia.mode in ('RGBA', 'LA', 'P', '1'):
                        # Crear fondo blanco para transparencias
                        fondo = Image.new('RGB', tamaño, (255, 255, 255))
                        if img_limpia.mode == 'RGBA':
                            fondo.paste(img_limpia, mask=img_limpia.split()[3])
                        else:
                            fondo.paste(img_limpia)
                        img_limpia = fondo
                    elif img_limpia.mode != 'RGB':
                        img_limpia = img_limpia.convert('RGB')

                # MÉTODO 2: Guardar en memoria y recargar (doble limpieza)
                buffer = BytesIO()
                
                if extension in ('.jpg', '.jpeg'):
                    # JPEG: Sin EXIF, sin ICC, sin comentarios
                    img_limpia.save(buffer, 
                                   format='JPEG',
                                   quality=calidad,
                                   optimize=True,
                                   progressive=False,
                                   exif=b'',
                                   icc_profile=None)
                
                elif extension == '.png':
                    # PNG: Sin chunks de metadata
                    img_limpia.save(buffer,
                                   format='PNG',
                                   optimize=True,
                                   compress_level=9)
                
                elif extension == '.webp':
                    # WebP: Limpio
                    img_limpia.save(buffer,
                                   format='WEBP',
                                   quality=calidad,
                                   method=6,
                                   exif=b'',
                                   icc_profile=None)

                # Recargar desde buffer (asegura limpieza)
                buffer.seek(0)
                img_final = Image.open(buffer)
                
                # Guardar archivo final
                if extension in ('.jpg', '.jpeg'):
                    img_final.save(ruta_salida, 'JPEG', quality=calidad, 
                                  optimize=True, exif=b'', icc_profile=None)
                elif extension == '.png':
                    img_final.save(ruta_salida, 'PNG', optimize=True)
                elif extension == '.webp':
                    img_final.save(ruta_salida, 'WEBP', quality=calidad,
                                  exif=b'', icc_profile=None)

            # Verificación: comprobar que no hay EXIF
            verificar_limpieza(ruta_salida)
            
            print(f"✅ [{i:03d}/{len(archivos)}] {nombre_archivo} → {nuevo_nombre}")
            procesados += 1

        except Exception as e:
            print(f"❌ Error procesando {nombre_archivo}: {e}")
            errores += 1

    print(f"\n🔒 Limpieza forense completada")
    print(f"📁 Archivos guardados en: {carpeta_salida}")
    print(f"✅ Procesados: {procesados} | ❌ Errores: {errores}")
    
    return procesados, errores


def verificar_limpieza(ruta_archivo):
    """
    Verifica que el archivo esté completamente limpio
    
    Args:
        ruta_archivo (str): Ruta al archivo a verificar
    """
    try:
        with Image.open(ruta_archivo) as img:
            # Verificar EXIF
            if 'exif' in img.info and img.info['exif']:
                print(f"  ⚠️  ADVERTENCIA: {os.path.basename(ruta_archivo)} contiene EXIF residual")
            
            # Verificar otros metadatos
            metadata_keys = [k for k in img.info.keys() if k not in ['jfif', 'jfif_version', 'jfif_unit', 
                                                                       'jfif_density', 'dpi', 'aspect']]
            if metadata_keys:
                print(f"  ⚠️  Metadata encontrado: {metadata_keys}")
    except Exception:
        pass
