"""Compare the Python and Rust CLIs on Linux. Run after cargo build --release --locked."""

import json
import os
import random
import shutil
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageOps, PngImagePlugin

ROOT = Path(__file__).resolve().parents[1]
FORMATS = {"jpg": "JPEG", "png": "PNG", "webp": "WebP"}
SIZE = (1536, 1024)
REPETITIONS = 3
GNU_TIME = os.environ.get("GNU_TIME") or shutil.which("time")
COMMANDS = {
    "python": [sys.executable, "-B", "-m", "metadata_cleaner"],
    "rust": [str(ROOT / "target/release/metaclean")],
}


def create_corpus(corpus):
    rng = random.Random(42)
    exif = Image.Exif()
    exif[315] = "Synthetic benchmark"
    text = PngImagePlugin.PngInfo()
    text.add_text("Author", "Synthetic benchmark")

    for extension in FORMATS:
        (corpus / extension).mkdir(parents=True)

    palettes = [("#172640", "#edb28a"), ("#1c3523", "#d9f3d7"), ("#361976", "#f8d765")]
    for index, palette in enumerate(palettes):
        coarse = Image.frombytes("L", (48, 32), rng.randbytes(48 * 32)).resize(
            SIZE, Image.Resampling.BICUBIC
        )
        detail = Image.frombytes("L", SIZE, rng.randbytes(SIZE[0] * SIZE[1]))
        gradient = Image.linear_gradient("L").resize(SIZE)
        tones = Image.blend(Image.blend(gradient, coarse, 0.6), detail, 0.08 if index < 2 else 0)
        scene = ImageOps.colorize(tones, *palette)
        draw = ImageDraw.Draw(scene, "RGBA")
        draw.ellipse((480, 160, 1100, 780), fill=(243, 190, 112, 144))
        draw.polygon(
            [(0, 820), (460, 425), (900, 930), (1535, 650), (1535, 1023), (0, 1023)],
            fill=(24, 30, 49, 185),
        )

        stem = f"scene{index + 1}"
        scene.save(corpus / "jpg" / f"{stem}.jpg", quality=97, exif=exif)
        if index == 2:
            alpha = Image.new("L", SIZE)
            ImageDraw.Draw(alpha).ellipse((150, 80, 1386, 944), fill=160)
            ImageDraw.Draw(alpha).rectangle((550, 300, 980, 730), fill=255)
            scene.putalpha(alpha)
        scene.save(corpus / "png" / f"{stem}.png", pnginfo=text)
        scene.save(corpus / "webp" / f"{stem}.webp", lossless=True, exif=exif)


def run_cli(implementation, source, output):
    command = [*COMMANDS[implementation], str(source), str(output), "clean", "95"]
    env = {**os.environ, "PYTHONPATH": str(ROOT)}
    # GNU time measures each command from a lightweight process independent of Pillow.
    with tempfile.NamedTemporaryFile() as metrics:
        start = time.perf_counter()
        result = subprocess.run(
            [GNU_TIME, "-q", "-f", "%M", "-o", metrics.name, *command],
            cwd=output.parent,
            env=env,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            text=True,
            errors="replace",
            check=False,
        )
        elapsed = time.perf_counter() - start
        return {
            "exit_code": result.returncode,
            "seconds": elapsed,
            "peak_rss_mib": int(metrics.read()) / 1024,
            "log": result.stdout,
        }


def compare_outputs(source, output):
    originals = sorted(source.iterdir())
    cleaned = sorted(output.iterdir())
    if len(cleaned) != len(originals):
        raise ValueError(f"Expected {len(originals)} images, got {len(cleaned)} in {output}")

    color_errors = []
    alpha_changes = 0
    for original, result in zip(originals, cleaned, strict=True):
        with Image.open(original) as before, Image.open(result) as after:
            if after.size != before.size or before.format != after.format:
                raise ValueError(f"Unexpected dimensions or format in {result}")

            before_rgba, after_rgba = before.convert("RGBA"), after.convert("RGBA")
            alpha_difference = ImageChops.difference(
                before_rgba.getchannel("A"), after_rgba.getchannel("A")
            )
            if alpha_difference.getbbox():
                alpha_changes += 1
            white = Image.new("RGBA", before.size, "white")
            before_rgb = Image.alpha_composite(white, before_rgba).convert("RGB")
            after_rgb = Image.alpha_composite(white, after_rgba).convert("RGB")
            histogram = ImageChops.difference(before_rgb, after_rgb).histogram()
            absolute_error = sum((i % 256) * n for i, n in enumerate(histogram))
            color_errors.append(absolute_error / sum(histogram))
            if after.getexif() or {"icc_profile", "xmp", "comment", "photoshop"} & after.info.keys():
                raise ValueError(f"Residual metadata in {result}")
            if getattr(after, "text", {}):
                raise ValueError(f"Residual PNG text in {result}")

    return {
        "output_bytes": sum(path.stat().st_size for path in cleaned),
        "rgb_mae": statistics.mean(color_errors),
        "images_with_alpha_changes": alpha_changes,
    }


def benchmark_static(corpus, work, extension):
    trials = {implementation: [] for implementation in COMMANDS}
    last_outputs = {}
    for trial in range(REPETITIONS + 1):
        order = list(COMMANDS) if trial % 2 == 0 else list(reversed(COMMANDS))
        for implementation in order:
            output = work / f"{extension}-{implementation}-{trial}"
            result = run_cli(implementation, corpus / extension, output)
            if result["exit_code"] or len(list(output.iterdir())) != 3:
                raise RuntimeError(result["log"])
            if trial:
                trials[implementation].append(
                    {key: result[key] for key in ("seconds", "peak_rss_mib")}
                )
                last_outputs[implementation] = output

    return {
        implementation: {
            "runs": samples,
            **{key: statistics.median(sample[key] for sample in samples) for key in samples[0]},
            **compare_outputs(corpus / extension, last_outputs[implementation]),
        }
        for implementation, samples in trials.items()
    }


def inspect_reference_batch(work, implementation):
    fixtures = ROOT / "tests/fixtures/rust"
    output = work / f"references-{implementation}"
    result = run_cli(implementation, fixtures, output)
    with Image.open(output / "clean001.jpg") as jpeg, Image.open(output / "clean002.png") as png:
        rgba = png.convert("RGBA")
        observed = {
            "jpeg_dimensions": jpeg.size,
            "png_rgba": [
                rgba.getpixel((x, y)) for y in range(rgba.height) for x in range(rgba.width)
            ],
        }
    for index, extension in [(3, "png"), (4, "webp")]:
        animated = output / f"clean{index:03}.{extension}"
        if animated.exists():
            with Image.open(animated) as image:
                observed[f"{extension}_animation_frames"] = image.n_frames
        else:
            observed[f"{extension}_animation_frames"] = None
    return {
        "exit_code": result["exit_code"],
        "files": sorted(path.name for path in output.iterdir()),
        **observed,
        "log": result["log"],
    }


def main():
    if sys.platform != "linux":
        sys.exit("The benchmark needs Linux to report process RSS consistently.")
    if not GNU_TIME:
        sys.exit("Install GNU time or set GNU_TIME to its executable path.")
    if not Path(COMMANDS["rust"][0]).is_file():
        sys.exit("Run cargo build --release --locked first.")
    with tempfile.TemporaryDirectory(prefix="metaclean-bench-") as directory:
        work = Path(directory)
        corpus = work / "corpus"
        create_corpus(corpus)
        measurements = {}
        for extension, name in FORMATS.items():
            print(f"Measuring {name}...", file=sys.stderr)
            measurements[name] = benchmark_static(corpus, work, extension)
        references = {name: inspect_reference_batch(work, name) for name in COMMANDS}
        print(json.dumps({"static_images": measurements, "reference_batch": references}, indent=2))


if __name__ == "__main__":
    main()
