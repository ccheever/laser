# Layout API lists

The three assigned source files total 1,697 Rust lines, all at rung 3
on branch `lane/layout-api-g-lists`. lanes.rs (224 lines) and space.rs
(587) are complete. child_list.rs (886) is partial, as the steer
records it until the freeze audit; its row names the remainders. Rungs
0, 1, 2 and 4 hold no file at their highest rung. No test files are
assigned to this group. All 69 K names in the interface tables resolve.
See [coverage.csv](coverage.csv) and [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md).

## Round 4 on compiler 3214567e

`./check.sh` at b473c97ba (merged with origin/port/exact3) exited 0 in
47 minutes on macOS arm64 with rustc 1.100.1, Exact3 fa6a2bcc and
compiler 3214567e (update 7) [observed, evidence.json]. The lead had
replaced `groups.names`, which this gate imported, so the gate now keeps
the same diagnosis locally.

| Check | Result |
|---|---|
| Shared vendor/base/table.lsrk | equals snapshots 003 to 007; newest required |
| Group production join | 831 symbols, SHA-256 starting e254de16 |
| Lean release verification, native64 and wasm32 | 1,464 of 2,798 sites approved per target, 1,334 checks retained |
| `laser test` (native -O3, ASan/UBSan, Pilot), report v2 | 436 passed, 0 failed, one complete entry |
| Wasm | 436 tests and 307 direct normalization calls |
| Rust streams reproduced byte for byte | 8 (307 cases, 27,222 placed children) |
| Focused K mutations rejected | 73 of 73 |
| Skipped K bindings refused (eight streams) | 27 of 27 |
| Rung 3 suites | exact-layout 112, exact-layout-grid 65, debug publication 6 |
| ChildList matrix, release and debug | 332,694 lines each, 0 differences |
| Index point faults rejected per profile | 13,362 status, 8,515 offset |
| K op skips refused per profile | 31 of 31 |
| Recorded ABI calls replayed | release 1,323 and debug 577 sampled lines; streams; grid suite |
| Flags and unwind edges | equal to oracle/flags.txt (SHA-256 a26eb34c) |
| Churn at 1M per kind | digests and live references equal; Rust 0.53 s, K 1.74 s |

A full kmutate sweep, every fault, at 980ab1eb6 on 335a4d45, left 678
survivors in 4,225 faults. After the ABI replay, 303 of them are
refused and 375 remain. Of those, 75 are argued equivalent and 300 are
open: 133 in child_list, 85 in lanes, 78 in space and 4 in store. They
are listed in [mutation-survivors.tsv](mutation-survivors.tsv).

## F9 and compiler update 5

The independent check at 0b618a2e6 reproduced every count and digest
from the previous report. It found a different panic payload for
immutable indexing at the end of a ChildList. The seven immutable
cases in [the new comparison](oracle/flags.rs) all reproduced the
extra assertion text before the fix. The adapter now preserves the
exact Rust message, `a child`. It still requires K to find the point
before lending a view. Both focused faults that turn absence into
success were rejected.

The clean export at 1c3b0758b used the pinned Rust workspace with
lane variables unset and warm caches. Compiler 91ed8193, rustc 1.100.1
and Exact3 fa6a2bcc ran on macOS arm64. Shared vendor/base/table.lsrk
matches published snapshots 003 through 006. The lists group uses the same
pin as the lead.

| Check | Result |
|---|---|
| Group production join | 811 symbols, SHA-256 starting c5469742 |
| Lean release verification and builds for native64 and wasm32 | 1,369 of 2,534 sites approved per target, 1,165 checks retained |
| Optimized native, ASan/UBSan, Pilot and Wasm | 130 passed on each, plus 307 direct Wasm normalization calls |
| Focused executable mutations | 73 of 73 rejected |
| Sampled kmutate edits | 214 of 220 rejected, six equivalent, zero timeouts |
| Unmodified exact-layout release suite with adapter | 112 passed |
| Unmodified exact-layout-grid release suite with adapter | 65 passed |
| Debug publication, including writer misuse | 6 passed |
| Adapted generator | Eight streams matched byte for byte |
| K bypass faults | All 27 individual early returns rejected |
| Release formatter and unwind checks | Both arms matched the committed transcript |
| Seeded interner comparison | Five sizes through one million inputs per kind matched |
| K-only build and vectors from an isolated API archive | Both targets built, 130 passed |
| Repository checks | All four passed, including 22 caps tests |

The [evidence](evidence.json) records both pins, the platform, the full
digest, result counts and the current churn run. Every coverage path
in scope
appears once in the Exact3 coverage files.

The Rust reference supplied 307 normalization answers and their hashes,
42 interner operations, 285 lane steps, 14 child lifetime cases, 15 drain
traces and 27,222 distinct placed children. The eighth stream compares
formatting, equality and lane snapshots. A separate unwind build covers
formatter options, panic text and release edits. The adapter supplies
typed projections, weak arena identities, storage growth, trait sinks
and graph event delivery. The other groups remain Rust in these suites.

The first full rerun stopped with `failed to get bitcode from object
file for LTO`. The parent now scopes its LTO override to the rlibs
used by bare rustc. I aligned the standalone links with those objects
and reran from a clean export. The original Cargo suites retain their
workspace profile. See [BLOCKERS.md](BLOCKERS.md).

The first repository check ended with `Gate exceeded its 60-second budget`.
All four component commands passed separately. The unchanged
`npm run check` then passed in 57.63 seconds.

## Costs on 91ed8193

The current churn comparison at one million offers per kind took
1.76 seconds through the adapter and 0.54 seconds through Rust.
The [seven normalization pairs](oracle/update5_samples.csv) measured
median K 15.61 ms and Rust 3.23 ms with 2,432 KiB median peak RSS on
each arm. The repeat Rust control took 5.87 ms. Shared-machine load
and different standalone link settings limit comparisons across runs.

## Earlier costs on 9d7587d8

At 400,000 inputs per kind the old adapter took 64.67 seconds in the
mixed churn test. The repaired adapter took 0.37 seconds in the standalone
comparison. At one million per kind it took 1.13 seconds against 0.30
seconds in Rust. Free stacks preserve unused capacity by size until
reuse or final removal. The [seven normalization pairs](oracle/update4_samples.csv)
measured median K 7.07 ms and 2,416 KiB peak RSS against Rust 4.03 ms
and 2,400 KiB. The Rust control took 3.02 ms. K remained slower in
all seven pairs. See [research.md](research.md) for methods and limits.

## Shared API integration

The shared pin mismatch is resolved. The lead's unmodified
`../check.sh joined` passed without the Rust tree. The join covered
111 sources and 2,584 symbols. Both targets approved 7,420 of 12,927
sites with 5,507 checks retained. The Wasm module had zero imports
and passed 66,112 product cases. All three peer arms passed 24 replay
batches, 35 private tests and 13 projection batches covering 1,024 host
calls, 480 forwarding calls and 205 projection pairs. The combined
vendor check warned about other groups' text and tree snapshots.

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
