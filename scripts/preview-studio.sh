#!/bin/sh
# Run the development build with separate preferences, recovery and recent files.
# Documents are still real files. Work on copies when trying new project formats.
set -eu
umask 077
root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
binary=$root/rust/target/debug/omuse
if [ ! -x "$binary" ]; then
    printf 'Build the preview first with cargo build --locked --manifest-path "%s/rust/Cargo.toml"\n' "$root" >&2
    exit 1
fi

profile=${XDG_STATE_HOME:-"$HOME/.local/state"}/omuse-studio-013-preview
export XDG_CONFIG_HOME=$profile/config XDG_CACHE_HOME=$profile/cache
export XDG_DATA_HOME=$profile/data XDG_STATE_HOME=$profile/state
mkdir -p "$XDG_CONFIG_HOME" "$XDG_CACHE_HOME" "$XDG_DATA_HOME" "$XDG_STATE_HOME"

# Use local runtime assets if present. No installation or downloads.
bundle=$HOME/.local/opt/omuse/current
if [ -f "$bundle/lib/libraw.so" ]; then
    export OMUSE_LIBRAW=${OMUSE_LIBRAW:-"$bundle/lib/libraw.so"}
fi
if [ -f "$bundle/lib/libonnxruntime.so" ] && [ -f "$bundle/models/u2netp.onnx" ]; then
    export OMUSE_ONNX_RUNTIME=${OMUSE_ONNX_RUNTIME:-"$bundle/lib/libonnxruntime.so"}
    export OMUSE_SUBJECT_MODEL=${OMUSE_SUBJECT_MODEL:-"$bundle/models/u2netp.onnx"}
fi

exec "$binary" "$@"
