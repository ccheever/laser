#!/bin/bash
source /Users/ccheever/k-port/lanes/kernel-schema/lane-env.sh
set -eu
source env.sh
bash oracle/record.sh
source env.sh
python3 build/generate.py
python3 join.py
"$LASER" build "$S/schema.lsrk" --target=native64 --lean --release --emit-abi "$S/native" --static-lib "$S/native/libschema.a" > "$S/bench-build.log"
"$(cd "$R"; rustup which rustc)" -Awarnings --edition 2021 -O -Cpanic=abort -Clto=thin oracle/bench.rs -L "$S/native" -l static=schema --extern exact_schema="$CARGO_TARGET_DIR/release/libexact_schema.rlib" "${sc_deps[@]}" -o "$S/bench"
python3 - <<'PY'
import os,re,subprocess
print("alert decisions, 4096 seeded triples x 512. arm ns checksum peak_RSS_bytes")
checks=[]
for arm in ['control','rust','k','k','rust']:
    p=subprocess.run(['/usr/bin/time','-l',os.environ['S']+'/bench',arm],capture_output=True,text=True,check=True)
    rss=re.search(r'(\d+)\s+maximum resident set size',p.stderr)[1]
    print(p.stdout.strip(),rss)
    if arm!='control': checks.append(int(p.stdout.split()[-1]))
assert checks[0]>0 and len(set(checks))==1
PY
