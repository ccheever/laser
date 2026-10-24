step: read REQUEST.md, SPEC.md, and all public fixtures (cat -vet to see CR/space edge cases); counted bench op mix (put/get/del heavy, ~24k scans)
friction lookup: `cat -A` is GNU-only; macOS cat needed `cat -vet` to show line endings
step: created Cargo package kvstore/ with `cargo new --bin`
step: wrote src/btree.rs: arena B-tree (t=4) with Copy nodes of fixed arrays (keys u64, value-slot u32, child u32) and a separate value slab with free lists; CLRS insert with preemptive split, iterative CLRS delete with the spec's fixed choices (2a pred / 2b succ / 2c merge; 3a rotate left then right; 3b merge left else right), root collapse after delete
step: del/put probe for presence first so a missing-key del never restructures and an update never splits
step: wrote src/main.rs: byte-level line splitter (CR is ordinary), strict field splitting on single spaces, key/qty/name/tag/cursor validators, cursors as (next lower bound, done flag, store version) so any put/removing del/load invalidates by version mismatch, save/load image codec with full validation before replacing the tree
friction language: Rust arrays of non-Copy Box<str> values are awkward to shift inside a node (no cheap copy_within), so values went to a slab and nodes hold u32 slot ids
friction lookup: case 2a moves the predecessor's value slot up into the internal node, so the slot to free is the original key's, not the one removed from the leaf; tracked with Option::get_or_insert across the iterative descent
step: added tests/fixtures.rs (all public fixtures, KV_INPUT path, bench golden) using env!("CARGO_BIN_EXE_kvstore"); all 16 fixtures and bench identical on first build
step: added randomized unit test against std BTreeMap model with check() every 97 ops and full drain to height 1 nodes 1
step: probed edge cases by hand (u64::MAX cursor end, empty script, trailing-bytes image, uppercase hex, close/next missing cursor)
friction tooling: zsh MULTIOS made `cmd 2>&1 >/dev/null | ...` copy stdout into the pipe too, flooding timing output; redirected stderr to a file instead
friction tooling: `sample` on a short-lived process caught only part of the run and once returned nothing; profile showed Tree::find (descent of a height-7 tree) dominating
step: tried #[repr(align(64))] node layout plus branch-free in-node search; interleaved A/B showed no gain, reverted to the simple linear loop
step: compared against std BTreeMap on the same 225k puts with rustc -O: same CPU time, so the remaining cost is the workload and a heavily loaded host (load avg ~110), not a defect
final: fixtures=16/16 bench=identical cpu_ms=390 rss_mb=26.3
