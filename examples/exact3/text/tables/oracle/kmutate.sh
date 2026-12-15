#!/bin/bash
# Run from the copied crate root. Test the copy against pinned Rust vectors
# without re-recording them, then run the official reader if available.
set -euo pipefail
cat gen_{lb,bidi,grapheme,script}.lsrk trie.lsrk lb.lsrk bidi.lsrk grapheme.lsrk script.lsrk \
    gen_names.lsrk vendor/base/text.lsrk ucd.lsrk tests.lsrk oracle/replay.lsrk oracle/vectors.lsrk > probe.lsrk
cat >> probe.lsrk <<'K'

@export_abi
fn tt_probe_pair(pair: u32) -> u32:
	facets no_gc
	return tt_checked_pair(pair)
K
"$LASER" build probe.lsrk --target=wasm32 --release --lean -o ucd.wasm
node oracle/kmutate.mjs
if [[ -n "$(printenv EXACT_UCD_DIR || true)" ]]; then node oracle/ucd.mjs; fi
