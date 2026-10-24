step: read REQUEST.md, SPEC.md, kvstore/src/{main,btree}.rs, tests/fixtures.rs and changes/fixtures/01-reverse.{ops,out} to locate the cursor code (Pos enum, open/next arms in Store::exec)
step: added Tree::seek_back(k) in btree.rs — last record with key < k, the mirror of seek (track keys[lower_bound-1] on the descent)
step: added Pos::Before(u64) for reverse cursors; `ropen` shares the `open` match arm (`b"open" | b"ropen"`) so name/HI validation and replace-by-name behave identically
step: next on Pos::Before calls seek_back and stays Before(k) after yielding k; Before(0) or no smaller key gives end, then Pos::End repeats end; invalidation check is unchanged and still runs first
friction: prior-clash — the forward cursor's "after k" step is k.checked_add(1) then seek; the reverse step needs no k-1 underflow guard because seek_back uses a strict < bound, so Pos::Before(k) works for both the initial HI and the last yielded key
step: refactored tests/fixtures.rs into check_dir() with public_fixtures and new change_fixtures tests, plus two ad hoc script tests (descending walk/bounds incl. HI=0 and HI=u64::MAX; invalidation by del/put, missing-del non-invalidation, close, and five malformed ropen lines)
friction: language — Rust string literal line continuation (`\` at end of line) inside the test script string, needed to keep the multi-line ops script readable without embedding the indentation
step: cargo build --release and cargo test --release: 6/6 tests pass; manual cmp of all 16 public and 2 change fixtures pass; bench output cmp identical to golden
friction: tooling — zsh MULTIOS made `/usr/bin/time -l ... 2>&1 >/dev/null | head` also pipe the program's stdout, so the timing line was buried; reran with stderr to a file (0.41s user, 13.1 MB max RSS)
final: base=16/16 change=2/2 bench=identical
