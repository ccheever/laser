#!/bin/bash
set -euo pipefail
out=$TMPDIR
mkdir -p "$out/adapter-probe"
p="$out/adapter-probe"
cp "$out"/{delivery.rs,tags.rs} "$p/"
sed '/^impl HeldContact/,$d' "$out/contacts.rs" > "$p/contacts.rs"
# Retain the cfg on the original HeldContact implementation by replacing
# that block and its attribute together.
python3 - "$p/contacts.rs" "$E/oracle/adapter/contacts.rs" <<'PY'
from pathlib import Path
import sys
a,b=map(Path,sys.argv[1:])
a.write_text(a.read_text().rsplit('#[cfg(exact_game_two_contacts)]',1)[0]+b.read_text())
PY
echo 'use exact_game_core::data; mod events { include!(env!("EVENTS_ABI")); }' >"$p/topics.rs"
cat "$E/oracle/topics.rs" >> "$p/topics.rs"
python3 "$E/oracle/compile.py" "$out/cargo.jsonl" --test --cfg exact_game_two_contacts -Lnative="$out" -lstatic=events "$p/topics.rs" -o "$out/adapter-topics"
