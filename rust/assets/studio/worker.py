"""Offline CPU worker. No network, project writes or provider credentials."""
import os
import sys
from pathlib import Path

root, task, source, output = sys.argv[1:]
root = Path(root)
os.environ["HF_HUB_OFFLINE"] = "1"
os.environ["HF_HUB_DISABLE_TELEMETRY"] = "1"


def transcribe():
    from faster_whisper import WhisperModel
    import av
    import numpy as np

    # Use presentation time relative to the container, just like the clip
    # trim. Concatenating frames alone loses delayed starts and silent gaps.
    rate = 16000
    limit = rate * 1800
    decoded = cursor = 0
    first = None
    chunks = []

    def append(chunk):
        nonlocal decoded, cursor, first
        decoded += chunk.samples
        at = cursor if chunk.time is None else round((chunk.time - origin) * rate)
        # Timestamps in e.g. Matroska are often rounded to milliseconds.
        if abs(at - cursor) <= rate // 500:
            at = cursor
        if decoded > limit or at + chunk.samples > limit:
            raise ValueError("Choose a recording of 30 minutes or less")
        if first is None:
            first = cursor = max(0, at)
        if at > cursor:
            chunks.append(np.zeros(at - cursor, dtype=np.float32))
        data = chunk.to_ndarray().reshape(-1)[max(0, cursor - at):]
        if data.size:
            chunks.append(data)
        cursor = max(cursor, at + chunk.samples)

    with open(source, "rb") as stream, av.open(stream, options={"protocol_whitelist": "file"}) as media:
        if not media.streams.audio:
            raise ValueError("No audio found")
        origin = (media.start_time or 0) / av.time_base
        convert = av.AudioResampler(format="fltp", layout="mono", rate=rate)
        for frame in media.decode(audio=0):
            for chunk in convert.resample(frame):
                append(chunk)
        for chunk in convert.resample(None):
            append(chunk)
    if not chunks:
        raise ValueError("No audio found")
    model = WhisperModel(str(root / "whisper"), device="cpu", compute_type="int8",
                         cpu_threads=4, local_files_only=True)
    segments, _ = model.transcribe(np.concatenate(chunks), beam_size=4,
                                   vad_filter=True, condition_on_previous_text=False)

    def stamp(ms):
        return f"{ms//3600000:02}:{ms//60000%60:02}:{ms//1000%60:02},{ms%1000:03}"

    offset = round(1000 * first / rate)
    duration = round(1000 * cursor / rate)
    previous = offset
    cues = []
    for seg in segments:
        start = max(previous, offset + round(1000 * seg.start))
        end = min(duration, offset + round(1000 * seg.end))
        text = " ".join(seg.text.split())
        if end > start and text:
            cues.append(f"{len(cues)+1}\n{stamp(start)} --> {stamp(end)}\n{text}\n")
            previous = end
    if not cues:
        raise ValueError("No speech detected")
    Path(output).write_text("\n".join(cues), encoding="utf8")


def local_edit():
    import hashlib
    import cv2 as cv
    import numpy as np
    import onnxruntime as ort

    cv.setNumThreads(2)
    erase = task == "erase"
    model = root / ("lama.onnx" if erase else "portrait.onnx")
    expected = ("1faef5301d78db7dda502fe59966957ec4b79dd64e16f03ed96913c7a4eb68d6" if erase
                else "35ec1ecd9ee7f85073c99c00020b7f6751b69506eeacf683bc8665f6117f85b0")
    if not model.is_file():
        raise ValueError("Run scripts/install-studio-models.sh --portrait-tools")
    with model.open("rb") as f:
        if hashlib.file_digest(f, "sha256").hexdigest() != expected:
            raise ValueError("Unexpected model checksum. Reinstall portrait tools.")
    options = ort.SessionOptions()
    options.intra_op_num_threads = 4
    options.log_severity_level = 3
    session = ort.InferenceSession(str(model), options, providers=["CPUExecutionProvider"])
    photo = cv.imread(source, cv.IMREAD_UNCHANGED)
    h, w, channels = photo.shape
    if channels != 4 or h*w > 16000000:
        raise ValueError("Use an RGBA image up to 16 MP")
    rgb = cv.cvtColor(photo, cv.COLOR_BGRA2RGB)
    rgb[photo[:, :, 3] == 0] = 0
    if not erase:
        small = cv.resize(rgb, (256, 256), interpolation=cv.INTER_AREA)
        logits = session.run(None, {"input_29": small[None].astype(np.float32)/255})[0][0]
        p = np.exp(logits - logits.max(axis=2, keepdims=True))
        p /= p.sum(axis=2, keepdims=True)
        coverage = (1-p[:, :, 0] if task == "person"
                    else p[:, :, {"hair": 1, "face": 3, "clothes": 4}[task]])
        if not np.isfinite(coverage).all() or coverage.max() < .4:
            raise ValueError("No confident match. Try a closer portrait.")
        # The six-way classifier leaves a probability floor even in solid
        # background. Map confident areas to exact black/white for reuse.
        coverage = np.clip((coverage - .12) / .74, 0, 1)
        result = cv.resize(np.rint(coverage * 255).astype(np.uint8), (w, h))
        result[photo[:, :, 3] == 0] = 0
    else:
        mask = cv.imread(str(Path(source).with_name("mask.png")), cv.IMREAD_GRAYSCALE)
        if mask is None or mask.shape != (h, w) or not mask.any() or mask.all():
            raise ValueError("Select an object and leave some background")
        x, y, mw, mh = cv.boundingRect(mask)
        # Keep local context at model resolution even on a large canvas.
        side = min(max(w, h), max(128, 2*max(mw, mh)))
        if side > 4096:
            raise ValueError("Select a smaller object for local repair (up to 2048 px)")
        x = max(0, min(w-side, x-(side-mw)//2))
        y = max(0, min(h-side, y-(side-mh)//2))
        roi = np.s_[y:y+side, x:x+side]
        rh, rw = mask[roi].shape
        def square(data):
            patch = cv.copyMakeBorder(data[roi], 0, side-rh, 0, side-rw, cv.BORDER_REPLICATE)
            return cv.resize(patch.astype(np.float32), (512, 512), interpolation=cv.INTER_AREA)
        hole = cv.dilate((square(mask) > 0).astype(np.float32), np.ones((3, 3), np.uint8))
        if hole.all():
            raise ValueError("Select a smaller area to leave more context")
        filled = session.run(None, {"image": square(rgb).transpose(2, 0, 1)[None]/255,
                                    "mask": hole[None, None]})[0][0]
        if not np.isfinite(filled).all():
            raise ValueError("Invalid reconstruction")
        patch = np.rint(filled.transpose(1, 2, 0)).clip(0, 255).astype(np.uint8)
        # Resize directly to the unpadded region. Bound memory on panoramas.
        patch = cv.resize(patch, (side, side))[:rh, :rw] if rw == rh else cv.warpAffine(
            patch, np.array([[side/512, 0, 0], [0, side/512, 0]]), (rw, rh),
            borderMode=cv.BORDER_REPLICATE)
        result = np.zeros_like(photo)
        result[roi][:, :, :3] = patch[:, :, ::-1]
        result[:, :, 3] = cv.multiply(photo[:, :, 3], mask, scale=1/255)
    if not cv.imwrite(output, result):
        raise ValueError("Could not write preview")


def develop():
    import cv2 as cv
    import numpy as np
    import onnxruntime as ort

    cv.setNumThreads(2)
    options = ort.SessionOptions()
    options.intra_op_num_threads = 4
    options.log_severity_level = 3
    photo = cv.imread(source, cv.IMREAD_UNCHANGED)
    h, w, channels = photo.shape
    if channels != 4 or h*w > 16000000:
        raise ValueError("Use an RGBA image up to 16 MP")
    bgr, alpha = photo[:, :, :3].copy(), photo[:, :, 3]
    bgr[alpha == 0] = 0
    upscale = task in ("restore", "enlarge")
    session = ort.InferenceSession(str(root / ("super.onnx" if upscale else "depth.onnx")),
                                   options, providers=["CPUExecutionProvider"])

    def predict(x):
        return session.run(None, {session.get_inputs()[0].name: x.astype(np.float32)})[0].squeeze()

    if upscale:
        if h*w > 4000000 or max(h,w)>8192:
            raise ValueError("Restoration accepts up to 4 MP and 8192 pixels per side")
        # Predict luminance in overlapping tiles. Discard the CNN boundary.
        yuv = cv.cvtColor(bgr, cv.COLOR_BGR2YCrCb)
        y = cv.fastNlMeansDenoising(yuv[:, :, 0], None, 5, 5, 11)
        padded = cv.copyMakeBorder(y, 12, 224, 12, 224, cv.BORDER_REFLECT_101)
        scale = 2 if task == "enlarge" else 1
        dst = cv.resize(yuv, (w*scale,h*scale), interpolation=cv.INTER_CUBIC)
        # Anchor the model to denoised luminance for restoration or the
        # original bicubic enlargement. Full-strength CNN predictions can
        # amplify noise and shift brightness even on a uniform patch.
        if scale == 1:
            dst[:, :, 0] = y
        for row in range(0,h,200):
            for col in range(0,w,200):
                patch = padded[row:row+224,col:col+224]
                high = predict(patch[None, None] / 255.)
                size = (224 * scale, 224 * scale)
                predicted = cv.resize(high, size, interpolation=cv.INTER_AREA) * 255.
                base = cv.resize(patch, size, interpolation=cv.INTER_CUBIC)
                # Filter before cropping so adjoining tiles share context.
                delta = predicted - base
                detail = delta - cv.GaussianBlur(delta, (0, 0), 1.2)
                region = dst[row*scale:(row+200)*scale, col*scale:(col+200)*scale, 0]
                margin = 12 * scale
                detail = detail[margin:margin+region.shape[0], margin:margin+region.shape[1]]
                region[:] = np.clip(region + 0.3 * detail + 0.5, 0, 255)
        result = cv.cvtColor(dst, cv.COLOR_YCrCb2BGR)
        alpha = cv.resize(alpha, (w*scale,h*scale), interpolation=cv.INTER_LINEAR)
    else:
        # Relative inverse depth, normalized independently for each photograph.
        size = tuple(max(28,round(n*518/max(w,h)/14)*14) for n in (w,h))
        rgb = cv.resize(bgr, size, interpolation=cv.INTER_AREA)[:,:,::-1]/255.
        rgb = (rgb-[.485,.456,.406])/[.229,.224,.225]
        depth = predict(rgb.transpose(2,0,1)[None])
        lo,hi = np.percentile(depth,[2,98])
        if not np.isfinite([lo,hi]).all() or hi-lo<1e-6:
            raise ValueError("No reliable depth variation")
        depth = np.clip((depth-lo)/(hi-lo),0,1)
        if task == "depth":
            z = cv.resize(depth,(w,h))
            result = cv.cvtColor((z*255).astype(np.uint8), cv.COLOR_GRAY2BGR)
        else:
            smooth = cv.GaussianBlur(depth,(0,0),2)
            gy,gx = np.gradient(smooth)
            direction = 1 if task == "left" else -1
            diffuse = (direction*gx*38-gy*20+.52)/np.sqrt(1+1600*(gx*gx+gy*gy))
            gain = np.clip(.7 + (.3+.7*smooth)*diffuse, .45, 1.8)**(1/2.2)
            gain = cv.resize(gain.astype(np.float32),(w,h))
            result = np.empty_like(bgr)
            for i in range(3):
                result[:,:,i] = np.clip(bgr[:,:,i]*gain,0,255)
    if not cv.imwrite(output, np.dstack([result,alpha])):
        raise ValueError("Could not write preview")


if task == "transcribe":
    transcribe()
elif task in ("person", "hair", "face", "clothes", "erase"):
    local_edit()
elif task in ("restore","enlarge","left","right","depth"):
    develop()
else:
    raise ValueError("Unknown local operation")
