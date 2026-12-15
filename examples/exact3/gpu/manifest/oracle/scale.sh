#!/usr/bin/env bash
set -eu
python3 oracle/link.py "$S/gpu.jsonl" exact_gpu_manifest,exact_gpu_device -O oracle/scale.rs -L "$S" -lstatic=gm -o "$S/scale"
"$S/scale"
