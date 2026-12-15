#!/usr/bin/env bash
set -eu
export CARGO_PROFILE_RELEASE_LTO=false
# Ask Cargo for the paths of this build's libraries, including dependencies.
mkdir -p "$CARGO_TARGET_DIR"
artifacts="$CARGO_TARGET_DIR/intl-pilot.jsonl"
cargo build --release --offline --locked --message-format=json \
    --manifest-path ../../../../Cargo.toml -p laser-ir -p laser-syntax -p laser-pilot > "$artifacts"
python3 -B - "$artifacts" "$INTL_PILOT" <<'PY'
import json
from pathlib import Path
import subprocess
import sys

libs = {}
for line in Path(sys.argv[1]).read_text().splitlines():
    event = json.loads(line)
    if event['reason'] == 'compiler-artifact':
        for name in event['filenames']:
            if name.endswith('.rlib'):
                libs[event['target']['name']] = Path(name)
args = ['rustc', '--edition', '2024', '-O', 'oracle/pilot.rs']
for directory in sorted({p.parent for p in libs.values()}):
    args.extend(['-L', f'dependency={directory}'])
for name in ['laser_ir', 'laser_syntax', 'laser_pilot']:
    args.extend(['--extern', f'{name}={libs[name]}'])
subprocess.run(args + ['-o', sys.argv[2]], check=True)
PY
