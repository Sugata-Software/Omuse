"""Run against the isolated, optional CPU worker on the Windows runner."""
import hashlib
import os
from pathlib import Path
import subprocess
import sys
import urllib.request

import cv2 as cv
import numpy as np

root = Path("models").resolve()
worker = Path("rust/assets/studio/worker.py").read_text(encoding="utf8")
env = {k: os.environ[k] for k in (
    "PATH", "SystemRoot", "WINDIR", "TEMP", "TMP", "TMPDIR", "LANG",
    "LC_ALL", "HOME", "USERPROFILE") if k in os.environ}


def predict(task):
    out = root / (task + ".png")
    subprocess.run([sys.executable, "-I", "-c", worker, root, task, root / "source.png", out],
                   env=env, check=True, timeout=90)
    return cv.imread(str(out), cv.IMREAD_UNCHANGED)


url = "https://raw.githubusercontent.com/matplotlib/matplotlib/v3.10.0/lib/matplotlib/mpl-data/sample_data/grace_hopper.jpg"
with urllib.request.urlopen(url, timeout=60) as f:
    raw = f.read(100000)
assert hashlib.sha256(raw).hexdigest() == "a8ca6d734765703b09728ab47fe59f473d93ae3967fc24c7c0288c3c7adb7130"
img = cv.imdecode(np.frombuffer(raw, np.uint8), cv.IMREAD_COLOR)
photo = cv.cvtColor(img, cv.COLOR_BGR2BGRA)
h, w = photo.shape[:2]
assert cv.imwrite(str(root / "source.png"), photo)
for task, x, y in [("person", 140, 133), ("hair", 97, 151), ("face", 140, 133), ("clothes", 69, 235)]:
    a = predict(task)
    assert a.shape == (h, w) and a.dtype == np.uint8
    fg = int(a[round(h*y/320), round(w*x/273)])
    bg = int(a[round(h*57/320), round(w*222/273)])
    print(task, fg, bg)
    assert fg > bg + 40 and bg < 10 and a.max() > 200
mask = np.zeros((h, w), np.uint8)
cv.circle(mask, (int(.75*w), int(.37*h)), int(.052*min(h, w)), 255, -1, cv.LINE_AA)
photo[mask > 0, :3] = (0, 0, 255)
assert cv.imwrite(str(root / "source.png"), photo)
assert cv.imwrite(str(root / "mask.png"), mask)
patch = predict("erase")
assert np.array_equal(patch[:, :, 3], mask)
error = cv.absdiff(patch[:, :, :3], img)[mask == 255].mean()
print("Mean absolute channel error after repair", error)
assert error < 20
