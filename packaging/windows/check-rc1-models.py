"""Run the candidate's offline worker with the newly installed Windows CPU stack."""
from pathlib import Path
import subprocess
import sys
import tempfile
import cv2
import numpy as np

root = Path(sys.executable).parents[2]
source = Path("rust/assets/studio/worker.py").read_text(encoding="utf-8")
with tempfile.TemporaryDirectory(prefix="Studio test ") as scratch:
    temp = Path(scratch)
    inputs = Path("rust/assets/template-previews/lesson-cover.png")
    img = cv2.imread(str(inputs), cv2.IMREAD_UNCHANGED)
    assert img is not None and img.shape[2] == 4
    results = {}
    for task in ["restore", "enlarge", "left", "right", "depth", "transcribe"]:
        speech = task == "transcribe"
        target = temp / ("review.srt" if speech else "preview.png")
        if target.exists():
            target.unlink()
        subprocess.run([sys.executable, "-I", "-c", source, root, task,
                        Path("speech.wav") if speech else inputs, target], check=True, timeout=150)
        if speech:
            text = target.read_text(encoding="utf-8")
            assert "-->" in text and "studio" in text.lower(), text
        else:
            output = cv2.imread(str(target), cv2.IMREAD_UNCHANGED)
            h, w = img.shape[:2]
            scale = 2 if task == "enlarge" else 1
            assert output.shape == (h * scale, w * scale, 4)
            if task == "depth":
                assert np.ptp(output[:, :, 0]) > 100
            results[task] = output
        print(task, "passed", flush=True)
    assert not np.array_equal(results["left"], results["right"])
