#!/usr/bin/env python3
"""Measure offline Studio fidelity on supplied, opaque 8-bit photographs.

Run with the Studio runtime's Python. Files are processed locally in temporary
storage. Results describe these particular inputs and controlled degradations.
"""

import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

import cv2 as cv
import numpy as np


WORKER = Path(__file__).resolve().parents[1] / "rust/assets/studio/worker.py"


def score(reference, sample):
    """Peak signal-to-noise ratio of 8-bit encoded luminance, in dB."""
    def luma(image):
        return cv.cvtColor(image[:, :, :3], cv.COLOR_BGR2YCrCb)[:, :, 0]

    return round(cv.PSNR(luma(reference), luma(sample)), 3)


def process(models, task, image):
    with tempfile.TemporaryDirectory() as scratch:
        source = Path(scratch) / "source.png"
        output = Path(scratch) / "result.png"
        if not cv.imwrite(str(source), image):
            raise RuntimeError("Could not write temporary image")
        subprocess.run(
            [sys.executable, "-I", "-c", WORKER.read_text(), models, task, source, output],
            check=True,
            timeout=1800,
        )
        result = cv.imread(str(output), cv.IMREAD_UNCHANGED)
        scale = 2 if task == "enlarge" else 1
        h, w = image.shape[:2]
        if result is None or result.shape != (h * scale, w * scale, 4):
            raise ValueError(f"Incorrect output dimensions for {task}")
        if not np.all(result[:, :, 3] == 255):
            raise ValueError(f"Unexpected transparency in {task}")
        return result


def check(models, path, rng):
    photo = cv.imread(str(path), cv.IMREAD_UNCHANGED)
    if photo is None or photo.dtype != np.uint8 or photo.ndim != 3:
        raise ValueError(f"{path} must contain an 8-bit colour image")
    if photo.shape[2] == 3:
        photo = cv.cvtColor(photo, cv.COLOR_BGR2BGRA)
    h, w = photo.shape[:2]
    if min(h, w) < 2 or max(h, w) > 8192 or h * w > 4000000 or not np.all(photo[:, :, 3] == 255):
        raise ValueError(f"{path} must be opaque and within the Studio restoration limits")

    noisy = photo.copy()
    noise = rng.normal(0, 5, (h, w, 1))
    noisy[:, :, :3] = np.clip(photo[:, :, :3] + noise, 0, 255).round().astype(np.uint8)
    restored = process(models, "restore", noisy)
    even = photo[:h // 2 * 2, :w // 2 * 2]
    half = cv.resize(even, (w // 2, h // 2), interpolation=cv.INTER_AREA)
    enlarged = process(models, "enlarge", half)
    bicubic = cv.resize(half, (even.shape[1], even.shape[0]), interpolation=cv.INTER_CUBIC)
    return {
        "file": path.name,
        "sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
        "noise_psnr": score(photo, noisy),
        "restored_psnr": score(photo, restored),
        "bicubic_psnr": score(even, bicubic),
        "learned_psnr": score(even, enlarged),
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("photos", type=Path, nargs="+")
    parser.add_argument("--models", type=Path, default=os.environ.get(
        "OMUSE_STUDIO_MODELS", Path.home() / ".local/share/omuse/studio-models-v1"
    ))
    args = parser.parse_args()
    generator = np.random.default_rng(20261229)
    print(json.dumps([check(args.models, photo, generator) for photo in args.photos], indent=2))
