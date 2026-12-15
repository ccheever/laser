# Layout API lists

Complete at rung 3 on branch `lane/layout-api-g-lists`. Rung 3 covers
3 source files and 1,697 Rust lines. Rungs 0, 1, 2 and 4 each have zero
files counted at that highest rung. No standalone Rust test rows are
assigned. No blocker or remaining implementation work in this group.

The full group check passed. The adapter ran 112 exact-layout and 65
exact-layout-grid release tests with ignored tests included, plus six
debug publication tests. No failures or skips. The adapted generator
reproduced all six original Rust vector streams byte for byte. All four
repository checks passed, including 22 caps tests. The final benchmark
measured 20.52 ms K and 6.80 ms Rust, 2,656 KiB median process high water
for each. See oracle/final_samples.csv for the seven raw pairs.

Only the three assigned source files are counted. The port uses the lead's
shared types, core services and vendored layout unit. No shared changes
are pending. The 66 interface entries resolve in the joined K source.

The group build passed native64 and wasm32 Lean with 951 of 1,763 sites
approved and 812 residual per target. The separate lead join passed with
1,236 of 2,222 sites approved and 986 residual per target. The group passed
90 tests on native O3, ASan/UBSan with forced checks, Pilot and wasm32,
307 direct Wasm normalization cases and rejected all 49 mutations.
The traces include 307 normalization answers with hashes, 42 interner
operations, 285 lane steps, 14 child lifetime cases and 27,222 distinct
child values. The latter are regrouped for digest comparison. Integrated
tests keep the original sequence.

K owns the allocator inside each loan, access, normalization, interning,
copy-on-write, publication, cancellation and release decisions. Rust
supplies buffers, typed reference views, weak arena identities, the graph
event sink, Rust trait protocols and all code outside the group. The
adapter build warns about unused INLINE_LIST_CAP, Chunk.retain and
FragmentArena.own after the ownership path moved into K.

Costs include linear directory copies for child clones, full snapshot
copies, eight bytes per break token byte and fixed-size hash indexes.
The first 512-sweep normalization baseline measured median K 15.00 ms
versus Rust 4.78 ms with process high water at 2,628 KiB for each.
This includes the K call boundary. No adoption or grid speed claim.

## Earlier checkpoints

Space-only integration passed 112 API and 65 grid tests. An early mutation
run failed with AssertionError ('exhaustion', {'ok': True, 'passed': 7,
'failed': 0}). Added a post-refusal state check.

The combined adapter passed the unchanged 112 API and 65 grid release
tests plus six debug publication tests. The standalone child replay
included 27,222 unique placed values. The first 45-seed run failed with
"miss child arena {'ok': True, 'passed': 10, 'failed': 0}" and
"miss lane bounds {'ok': True, 'passed': 3, 'failed': 0}". The shared
chunk writer rechecked arena identity and the short store refused copy
on write, masking the edits. Added inline and exclusive cases.

## Diagnostic history

Two trial replay builds and a mutation generator needed corrected K syntax.
These are the relevant outputs.

```
K: invalid lowered Beam [LSR0010] mixing operator precedence classes requires explicit parentheses `(...)`
K: invalid lowered Beam [LSR0002] expected binding name; found `fail`
json.decoder.JSONDecodeError: Expecting value: line 1 column 1 (char 0)
error: wasm32 Lean certify gate failed (1194/2207 sites Lean-certified)
error: wasm32 Lean certify gate failed (1258/2211 sites Lean-certified)
```

Parenthesized shifts, renamed the binding and split the replay loops.
The Wasm replay now runs every entry point. The mutation gate requires
a successful control and actual test failures for each edited source.
See BLOCKERS.md for the two compiler capability probes.
