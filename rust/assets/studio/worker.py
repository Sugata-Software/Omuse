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
elif task in ("restore","enlarge","left","right","depth"):
    develop()
else:
    raise ValueError("Unknown local operation")
