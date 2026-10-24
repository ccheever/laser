step: read REQUEST.md, SPEC.md, and the public fixtures (errors, input rules, images, cursors); counted bench op mix (put/get/del/scan dominate, ~106k live keys, height 7)
step: design: arena of Copy nodes (t=4, keys [u64;7], value slots [u32;7], kids [u32;8]) plus a value slab holding each record's already-canonical "NAME QTY TAGS" bytes, so printing is a memcpy and save re-parses
step: cursors keep a mutation epoch and the last key returned; next re-seeks the successor, which works because any mutation invalidates the cursor
step: created kvstore/ Cargo package (release profile: lto, codegen-units=1, panic=abort); src/btree.rs holds the tree, src/main.rs the parser, image codec, and cursors
step: wrote B-TREE-INSERT/SPLIT-CHILD and B-TREE-DELETE following the spec's choices (2a pred, 2b succ, 2c merge; 3a left rotate before right, 3b merge left before right; root collapse after delete); `del` of an absent key is pre-checked so the descent doesn't restructure the tree
friction: language: borrowck: the arena couldn't hand out &mut to parent, child, and sibling at once for split/merge/rotate; worked around by making Node `Copy` and copying nodes in, editing, then writing them back
step: values are stored as the input line's tail (already canonical once validated), so get/scan output is one memcpy; save re-parses the tail, load rebuilds it from the image
step: tests/fixtures.rs runs the built binary (CARGO_BIN_EXE_kvstore) on every public fixture, through KV_INPUT, and on the bench; all passed on the first build
friction: lookup: `CARGO_BIN_EXE_<name>` env var for integration tests to locate the release binary
step: wrote a stress script (60k random put/del with check every 7 ops, plus save/stats) and hand-written edge cases (cursor reopen/close, end persistence, invalidation by load, trailing-byte images, 8 vs 9 char cursor names); all behaved as the spec says
friction: tooling: zsh MULTIOS: `cmd 2>&1 >/dev/null | awk` sent stdout to the pipe and to /dev/null, flooding the output; switched to `/usr/bin/time -o file`
step: profiled with macOS `sample`: Tree::find (pointer chasing across 7 levels) and malloc/free of value boxes on update dominate; scans are cheap
step: tried a branch-free lower_bound over the 7 key slots; no measurable gain (0.34 vs 0.37 s, noisy), so reverted it
friction: tooling: the host's load average was 60 to 165 during timing, so CPU numbers are noisy at roughly the 10% level
final: fixtures=16/16 bench=identical cpu_ms=380 rss_mb=11.4
