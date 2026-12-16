#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:+$LANE_ROOT/rust}}"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
export TMPDIR="$CARGO_TARGET_DIR/shapes-repro"
mkdir -p "$TMPDIR"
cp ../shared/plan_view.lsrk ../vendor/base/006/*.lsrk ../types.lsrk ../sanitize/vendor/contract/{shared,url}.lsrk "$TMPDIR/"
{
    echo 'from "url.lsrk" import ct_admit_url_scheme'
    cat writer.lsrk
    for path in *.lsrk; do
        if [ "$path" != writer.lsrk ]; then cat "$path"; fi
    done
    cat repro/*.lsrk
} > "$TMPDIR/repro.lsrk"
"$LASER" test "$TMPDIR/repro.lsrk" --json --native-timeout-ms 3600000 | python3 -B oracle/test_report.py "$TMPDIR/repro.lsrk"
# Resolve the pinned URL crate using Cargo's reported artifacts.
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_TARGET_DIR="$TMPDIR/target"
cargo build --offline --locked --manifest-path "$RUST_TREE/Cargo.toml" \
    -p url --message-format=json > "$TMPDIR/build.jsonl"
python3 -B - <<'PY'
import json,os,subprocess
from pathlib import Path
dest=Path(os.environ['TMPDIR'])
libs={}
for line in (dest/'build.jsonl').read_text().splitlines():
    item=json.loads(line)
    if item['reason']=='compiler-artifact':
        for file in item['filenames']:
            if file.endswith(('.rlib','.dylib','.so')):
                libs[item['target']['name']]=Path(file)
flags=['-Ldependency='+str(directory) for directory in sorted({p.parent for p in libs.values()})]
subprocess.check_call(['rustc','--edition=2021','repro/url.rs','--extern','url='+str(libs['url']),*flags,'-o',dest/'url'])
subprocess.check_call([dest/'url'])
PY
