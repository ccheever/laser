#!/bin/bash
set -euo pipefail
out=$TMPDIR
mkdir -p "$out/adapter-probe"
p="$out/adapter-probe"
cp "$out"/{delivery.rs,tags.rs} "$p/"
# The adapter's contacts and anchor rows replace the originals, as in
# overlay.py; the harness keeps its own copy of everything else.
python3 - "$out/contacts.rs" "$p/contacts.rs" "$E/oracle/adapter/contacts.rs" "$E/oracle/topics.rs" "$p/topics.rs" "$E/oracle/adapter/anchor.rs" <<'PY'
from pathlib import Path
import sys
original,copy,adapter,topics,harness,anchor=map(Path,sys.argv[1:])
held='#[cfg(exact_game_two_contacts)]\n#[derive(Clone, Copy, Debug, PartialEq, Eq, Data)]\npub(crate) struct HeldContact'
assert original.read_text().count(held)==1
prefix=original.read_text().split(held)[0]
assert prefix.count('#[derive(Clone, Debug, Default, PartialEq)]\npub(crate) struct Anchors {')==1
copy.write_text(prefix.replace('#[derive(Clone, Debug, Default, PartialEq)]\npub(crate) struct Anchors {','#[derive(Clone, Default, PartialEq)]\npub(crate) struct Anchors {')+adapter.read_text())
row='#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Data)]\nstruct ContactAnchor(Player, u32, [i32; 2]);\n'
t=topics.read_text()
assert t.count(row)==1
harness.write_text('use exact_game_core::data; mod events { include!(env!("EVENTS_ABI")); }\n'
                   +t.replace(row,anchor.read_text()))
PY
python3 "$E/oracle/compile.py" "$out/cargo.jsonl" --test --cfg exact_game_two_contacts -Lnative="$out" -lstatic=events "$p/topics.rs" -o "$out/adapter-topics"
