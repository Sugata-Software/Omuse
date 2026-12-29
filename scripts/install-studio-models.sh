#!/usr/bin/env bash
# Optional Linux or Windows (Git Bash) CPU runtime. Model files are external to the application.
set -euo pipefail
root=${OMUSE_STUDIO_MODELS:-$HOME/.local/share/omuse/studio-models-v1}
mkdir -p "$root/whisper"
cd "$root"
python=runtime/bin/python
case "$(uname -s)" in MINGW*|MSYS*) python=runtime/Scripts/python.exe ;; esac
if [[ ! -f "$python" ]]; then uv venv --python 3.12 runtime; fi
uv pip install --python "$python" --only-binary :all: numpy==2.5.5 onnxruntime==1.32.0 faster-whisper==1.2.1 opencv-python-headless==5.1.0.95 ctranslate2==4.9.5 av==19.1.0
scratch=$(mktemp -d .download.XXXXXXXX)
trap 'rm -rf "$scratch"' EXIT
while read -r hash file; do
    if echo "$hash  $file" | sha256sum -c --status; then continue; fi
    case "$file" in
        portrait.onnx|lama.onnx)
            [[ ${1:-} == --portrait-tools ]] || continue
            if [[ $file == portrait.onnx ]]; then
                url=https://huggingface.co/senty-au/selfie_multiclass_256x256-ONNX/resolve/6db8421a7150ac20558f2c24675078eb3a1a04d0/onnx/model.onnx
            else
                url=https://huggingface.co/Carve/LaMa-ONNX/resolve/c3c0c9e468934d62e79c329e35d82dd09ff8c444/lama_fp32.onnx
            fi ;;
        super.onnx) url=https://github.com/onnx/models/raw/main/validated/vision/super_resolution/sub_pixel_cnn_2016/model/super-resolution-10.onnx ;;
        depth.onnx) url=https://huggingface.co/onnx-community/depth-anything-v2-small/resolve/main/onnx/model_quantized.onnx ;;
        whisper/*) url=https://huggingface.co/Systran/faster-whisper-tiny/resolve/main/${file#whisper/} ;;
    esac
    curl -fLsS --retry 3 "$url" -o "$scratch/asset"
    echo "$hash  $scratch/asset" | sha256sum -c -
    mv "$scratch/asset" "$file"
done <<'CHECKSUMS'
35ec1ecd9ee7f85073c99c00020b7f6751b69506eeacf683bc8665f6117f85b0  portrait.onnx
1faef5301d78db7dda502fe59966957ec4b79dd64e16f03ed96913c7a4eb68d6  lama.onnx
fcf51f1b230362b28690bb9d1809bf0431f29cad20534e3f589bd7285547f20d  depth.onnx
85f36ff88cc504a24af5e0602148bc56a8aa09a58eca8c0da2756f3e8186035e  super.onnx
a73a28cdfe1c43ccc7202fa333d1f89c202477271407ae9a7f19afa52039cac8  whisper/config.json
dcb76c6586fc06cbdac6dd21f14cfd129cc4cdd9dce19bf4ffa62e59cbe6e6d1  whisper/model.bin
fb7b63191e9bb045082c79fd742a3106a12c99513ab30df4a0d47fa6cb6fd0ab  whisper/tokenizer.json
34ce3fe1c5041027b3f8d42912270993f986dbc4bb34cf27f951e34a1e453913  whisper/vocabulary.txt
CHECKSUMS
