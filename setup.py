from setuptools import setup, find_packages

with open("README.md", "r", encoding="utf-8") as fh:
    long_description = fh.read()

with open("requirements.txt", "r", encoding="utf-8") as fh:
    requirements = [line.strip() for line in fh if line.strip() and not line.startswith("#")]

setup(
    name="metadata-cleaner",
    version="1.0.0",
    author="Metadata Cleaner Contributors",
    description="Herramienta forense para eliminar completamente metadatos de imágenes",
    long_description=long_description,
    long_description_content_type="text/markdown",
    url="https://github.com/xBiltTom/metadata-cleaner",
    packages=find_packages(),
    classifiers=[
        "Development Status :: 5 - Production/Stable",
        "Intended Audience :: Developers",
        "Topic :: Multimedia :: Graphics :: Graphics Conversion",
        "Topic :: Security",
        "License :: OSI Approved :: MIT License",
        "Natural Language :: Spanish",
        "Environment :: Console",
        "Programming Language :: Python :: 3",
        "Programming Language :: Python :: 3.8",
        "Programming Language :: Python :: 3.9",
        "Programming Language :: Python :: 3.10",
        "Programming Language :: Python :: 3.11",
        "Programming Language :: Python :: 3.12",
        "Operating System :: OS Independent",
    ],
    python_requires=">=3.8",
    install_requires=requirements,
    entry_points={
        "console_scripts": [
            "metadata-cleaner=metadata_cleaner.__main__:main",
        ],
    },
    keywords="metadata exif privacy security forensic image cleaner",
)
