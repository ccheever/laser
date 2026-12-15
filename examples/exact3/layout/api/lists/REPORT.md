# Layout API lists

All three assigned sources reached rung 3 on branch
`lane/layout-api-g-lists`. The highest-rung totals are three files and
1,697 lines at rung 3, zero at each of 0, 1, 2 and 4. There are no
assigned test rows. The counts follow the lead's oracle/scope.tsv.
All 69 K names in the interface tables resolve. No changes to shared
declarations or external dependency ports are needed.

See [the audit response](AUDIT-RESPONSE.md) for F1 through F8 and the
[coverage ledger](coverage.csv) for the allocation of responsibilities.

## Results

Compiler 2f0700f0, rustc 1.100.1 and Exact3 fa6a2bcc ran on macOS arm64.
See [evidence.json](evidence.json) for the full pins and trace digests.

| Check | Result |
|---|---|
| native64 and wasm32 release builds with Lean | 1,348 of 2,472 sites approved per target, 1,124 checks retained |
| Optimized native, forced ASan/UBSan, Pilot and Wasm | 123 tests each, plus 307 direct Wasm normalization calls |
| Focused executable mutations | 67 of 67 rejected |
| Sampled kmutate edits | 214 of 220 rejected, six equivalent, no reported timeouts |
| Unmodified exact-layout release tests with adapter | 112 passed |
| Unmodified exact-layout-grid release tests with adapter | 65 passed |
| Debug publication including writer misuse | 6 passed |
| Adapted oracle | Eight streams matched byte for byte |
| Skipped K calls | All 27 individual early returns rejected |
| Repository checks | All four passed including 22 caps tests |

The first full audit run started from an export of the committed
layout API sources in scratch with new Cargo and compiler caches.
It passed 121 tests on each arm. I later moved the remaining child
list formatting into K. The 122-test iteration was interrupted during
mutations (exit 143) to add an empty-clone check. The final gate used
a fresh export of 652cc061c with the same caches and no lane variables.
I also ran `./check.sh build` and `./check.sh vectors` with both Rust
tree variables unset.

I separately linked the Rust adapter to the M8, M12 and zero-payload
mutants, then tested a missing give flush. All four failed the adapter
comparison. The [response](AUDIT-RESPONSE.md) records the exact differences.
These probes are separate from the 27 automatic skipped-call checks.

The reference run captured inputs across 112 tests. The streams contain
307 normalization answers and their hashes, 42 interner operations,
285 lane steps, 14 child lifetime cases, 15 drain traces and 27,222
distinct placed children. The eighth stream compares formatting,
equality and lane snapshots. The digest comparison regroups the child
values. Integration preserves the original test sequence.

K owns allocation within each loan, edits, interning, copy-on-write,
publication, cancellation and release decisions. The adapter supplies
backing buffers, typed references, weak arena identities and Rust trait
calls. The other groups, including the graph event sink, stay Rust in
the adapted suites. Rust warns about unused INLINE_LIST_CAP, Chunk.retain
and FragmentArena.own after ownership moves to K.

The seven [normalization pairs](oracle/audit_samples.csv) measured median
K 8.43 ms and 2,416 KiB peak process RSS against Rust 4.17 ms and
2,400 KiB. The repeated Rust control took 4.08 ms. K was slower in all seven
pairs. Timings include the call boundary. No shipping replacement or
grid speed claim follows.

## Integration history

No lists blocker remains. The lead's `../check.sh build` at integration
revision d45a2a5d3 failed before compilation with

```
AssertionError: (PosixPath('lengths/coverage.csv'), 'layout/api/src/calculation.rs')
```

Lengths lists 558 lines and the lead inventory specifies 559. The three
lists rows match the inventory. See [NOTES.md](NOTES.md). A separate
build used the same 94 production sources in manifest order, resolved
2,233 symbols and built both targets with Lean. Each approved 6,116 of
10,787 sites, with 4,671 residual. The lead accepted both counting conventions in f192f3361.
The new `../check.sh build` passed at integration revision aa1a78cb3
with the lists fixes. It joined 107 sources and 2,497 symbols, built
both targets with 6,943 of 12,077 sites approved per target and
produced a standalone Wasm module with zero imports. I then called
the lead's `oracle/peers.py` check on the combined source and committed
lead vectors. All three native test arms passed 24 replay batches,
20 private session tests and 13 projection batches. The cases included
1,024 host calls, 480 forwarding calls and 205 projection pairs.

## Audit diagnostics

The new vector first exposed the one-child cursor trap with
`entry failed: Native(1)`. E25 returned a flat list beginning with
`[LaneItemRecord` where Rust began with `LaneItemList { chunks: [[`.
The first snapshot reconstruction then failed
`assertion failed: Rc::ptr_eq(&handle, &arena.lanes_record(node(50)).unwrap())`.
The corrected adapter reads the entire K record on each lookup. K
compares it before permitting reuse of the caller's Rc. The cursor
leaves inline length untouched and returns no chunk. K renders compact and pretty lane and
child lists. When moving child formatting I initially changed a cursor
helper's signature. The existing caller reported `[LSR0106] call to
la_child_list_debug_fmt has 2 argument(s), expected 5`. I kept that
helper and added la_child_list_debug_write to render its results.

Fixture development also exposed `duplicate function
test_la_lists_intern_canonical`, `[bridge] invalid assignment target`,
`test_la_lists_child_short_loans ... failed Lean cutpoint check`
and `RuntimeError: test_la_lists_lane_debug`. I gave the new direction
test its own name, assigned the whole point, separated the inline and
prefix checks and counted the closing bracket in the expected output.
See [research.md](research.md) for the initial mutation survivors.

## Earlier rerun diagnostics

The original vector command failed under Python 3.9 with
`TypeError: zip() takes no keyword arguments`. It now checks stream
sizes and pairs rows by index. The first Rust oracle link failed with
`ld: multiple errors: could not parse bitcode object file` and
`Unknown attribute kind (105)`. Using the workspace's thin LTO setting
let Rust read its own LLVM 23 bitcode before linking with Apple LLVM 21.

On a warm run all 65 grid tests passed, then rustdoc failed with

```
error[E0463]: can't find crate for `exact_layout`
error[E0432]: unresolved import `GridLine`
error: doctest failed, to rerun pass `-p exact-layout-grid --doc`
```

Cargo reused an adapter built against a previous generated Rust binding.
The scratch crate now includes the digests of both the K archive and
the binding so Cargo can detect changes to either one. Both the full
`./check.sh` and the immediate `./check.sh adapter` rerun passed all
three suites, including rustdoc, and reproduced all seven streams.

I interrupted a stale adapter run after changing the event order
(`died with <Signals.SIGTERM: 15>`) and a stale mutation run after
changing size checks (`Broken pipe (os error 32)`). The unbounded
first allocator mutation loop also required interruption. Completed
reruns supersede those runs. The original four mutation samples reported
12, 6, 11 and 7 survivors for store, space, lanes and child_list. See
[research.md](research.md), [the audit samples](oracle/kmutate.tsv)
and [equivalence reasons](mutation-survivors.tsv).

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
