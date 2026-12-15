# The limit tests the K adapter runs (oracle/adapter/limits.rs) hold the
# original Rust crate's answers: run the same tests against Rust first.
set -euo pipefail
files=$(python3 - "$S/cargo-build.json" <<'PY'
import json, sys
for line in open(sys.argv[1]):
    m = json.loads(line)
    if m.get('reason') == 'compiler-artifact' and m['target']['name'] == 'exact_store_files':
        print([f for f in m['filenames'] if f.endswith('.rlib')][0])
PY
)
{
    echo 'use exact_store_faults::{Files, masks};'
    awk '/^fn k_masks_wide_counts/{f=1} f' oracle/adapter/limits.rs | sed 's/crate::States/exact_store_faults::States/; s/^#\[test\]//'
    echo 'fn main(){ k_masks_wide_counts(); k_large_bound_matches_rust(); k_resolve_trailing_comma_and_anchor_order(); k_file_limit_matches_rust(); k_paths_and_disk_edges_match_rust(); k_flipped_matches_rust(); println!("6 limit tests matched the original Rust"); }'
} >"$S/limits_rust.rs"
rustc --edition 2021 -O -C panic=abort @"$S/rust-link.args" --extern exact_store_files="$files" "$S/limits_rust.rs" -o "$S/limits_rust"
"$S/limits_rust"
