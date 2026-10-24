step: read REQUEST.md, SPEC.md, kvstore/*.lsr and changes/fixtures; plan a `rev` flag per cursor and a largest-key-below lookup in btree.lsr
step: baseline native build: base 16/16, change 0/2, bench identical
step: added `below` to btree.lsr (largest key < k, mirror of lower_bound: remember slot i-1 at each level, descend kid i)
step: main.lsr: Cursors gains `rev: List<bool>`; `ropen` shares the `open` parse path (same name/bound validation, so malformed lines are `error line N`); `next` on a rev cursor uses `below(pos)` and sets pos to the returned key, ending when nothing is below (covers key 0 and HI 0)
step: tests.lsr: three tests (descending walk with interleaved forward cursor, invalidation, close, malformed ropen; exclusive HI at u64 max and reaching key 0; 500-key deep tree walked to end)
step: bin/laser check kvstore clean; bin/laser test kvstore 13 passed, 0 failed
step: native C build; fixtures/public 16/16, changes/fixtures 2/2, bench output identical to bench/golden.out (0.74s user, 28.6 MB peak RSS)
final: base=16/16 change=2/2 bench=identical
