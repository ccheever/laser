#!/usr/bin/env bash
set -euo pipefail
s="$EA_BUILD"
export BINDINGS="$s/abi/api.rs"
python3 oracle/link.py vectors.artifacts generated generated exact_engine_api exact_scene exact_image_api exact_collection_api exact_collection_door serde_json
"$s/generated"
