# Build 6: append and native lowering

Measured 2026-10-23 in `lane-append`, baseline compiler revision `6223e35`,
Darwin arm64, system C compiler with `-O2 -g -ffp-contract=off`. The changes
are recorded as LLP 0007 P61. No commit is made by this lane.

The before compiler and all native sources/binaries are preserved under
`target/build6/`. The T4 and original parser sources are unchanged. The direct
variant is `target/build6/direct`, reconstructed by copying T4's package,
omitting `tables.lsr`, and applying `direct.patch` to `parser.lsr` with
`patch -p1`. The patch only changes output buffering/table lookups: two
fragment lists become growing strings, direct concat writes numeric fragments,
and buffers flush at 8192 bytes. Lexer, parser, AST, resolver, and tests are
shared with T4. The remaining output chunk lists still bound memory.

Each pair checks full output against `../golden.json` before measuring five
runs, alternating AB and BA order. `t4.json`, `direct.json`, and `original.json`
contain every raw `/usr/bin/time -l` stderr, order, load, source hash, CPU and
RSS sample. `time` prints CPU but then the sandbox denies `sysctl kern.clockrate`
and it exits before printing RSS. Peak RSS therefore uses Darwin `wait4`
rusage for that same process tree. This is a documented fallback, not a claim
that `time -l` successfully reported RSS. `wait4` CPU also includes the small
utility's overhead; the primary table uses time's coarser 10 ms CPU output.

| T4, generated tables retained | Before | After |
|---|---:|---:|
| median CPU ms | 110 | 100 |
| median peak RSS MiB | 26.39 | 26.34 |
| output | golden-identical | golden-identical |

| T4, no tables, direct concat | Before | After |
|---|---:|---:|
| median CPU ms | 770 | 110 |
| median peak RSS MiB | 27.55 | 27.72 |
| output | golden-identical | golden-identical |

| Original parser arm | Before | After |
|---|---:|---:|
| median CPU ms | 480 | 450 |
| median peak RSS MiB | 209.19 | 208.14 |
| output | golden-identical | golden-identical |

The table-based result is within timer/load noise. The controlled direct
variant improves 7× on CPU and reaches the table workaround's range without
820 KB of generated Laser literals. Its after C source is 0.379 MB,
versus 3.371 MB for the table variant. Runtime RSS is essentially flat.

`micro.json` holds five interleaved runs per operation of `micro.lsr` before
and after, with `plain.c` as the matched C buffer loops. These use direct
`wait4` CPU to avoid time's quantization, and include process/host startup.
Push and extend write 20 million bytes; concat performs 30,000 twenty-byte
appends through an inout string, producing 600,000 bytes.

| Operation | Before ns/byte | After ns/byte | Plain C ns/byte |
|---|---:|---:|---:|
| byte push | 6.23 | 1.64 | 2.17 |
| 20-byte extend | 3.21 | 1.61 | 0.83 |
| inout literal concat | 1013.11 | 14.84 | — |

`alloc.py` instruments only runtime malloc/realloc calls, separately from
throughput; `allocations.txt` retains the counts. Push uses 25 growth calls
before and after. Extend removes one million temporary source allocations
(1,000,002→2 mallocs, 22 growths on both). Concat changes from 30,002 mallocs
and one realloc to two mallocs and 17 reallocs: amortized growth, no malloc
per literal append. The remaining mallocs are host/result-formatting work. Small after
concat timings are dominated by fixed startup rather than a per-byte claim.

Generated C shows no dynamic reservations in T4 (P56 already discharged them).
Byte push nevertheless called the general grow routine and distinguished
string inline/static storage on every byte. Mutable byte lists cannot have
that storage, so the fast path now tests capacity once and calls growth only
when full. Bulk byte extend avoids materializing a list for literal bytes,
literal byte lists, and clone sources, while retaining access checks. Generic
owned list extend retains element transfer and drop behavior. String append
flattens the replacement chain, prepares every suffix first, then takes and
grows the original buffer. This sequencing matters when a suffix propagates
`?`, reads a snapshot, or an alias can observe an object field.

Native outcomes:

- `bytes.get`: Option byte, including None for out-of-range indices; receiver
  snapshots precede an index expression that replaces the source.
- `list.clear`: drop elements once, keep capacity, retain alias/iteration traps.
- `list.reverse`: swap owned elements, with the same receiver reservations.
- Constants: inline sema's immutable literal/tuple/record/variant values and
  forward dependencies; main reachability follows constant dependencies.
  Cached object identity is refused with the constant's name and reason.
- Object assignment: retain the receiver cell before RHS root rebinding,
  cache indices and bounds before RHS, and recheck reservations before store.
- String iteration: no string payload clone allocation in Pilot and no alloc
  inferred for the isolated print loop. T4's empty-list reset causes alloc;
  a print-plus-clear helper accepts `! {io}`. Sema stays unchanged. Seven of
  the eight T4 issues close; the unrelated untyped-if integer issue remains.

Reproduce after builds and pairs from the repository root:

```sh
laser=target/debug/laser
$laser build ladder/04-parser/changes/laser-T4/exact_lexer --target native --out target/build6/after/t4
$laser build target/build6/direct --target native --out target/build6/after/direct
$laser build ladder/04-parser/laser --target native --out target/build6/after/original
python3 ladder/04-parser/bench/build6/measure.py target/build6/before/t4/main-c target/build6/after/t4/main-c t4
python3 ladder/04-parser/bench/build6/measure.py target/build6/before/direct/main-c target/build6/after/direct/main-c direct
python3 ladder/04-parser/bench/build6/measure.py target/build6/before/original/main-c target/build6/after/original/main-c original
```

`profile.py` times generated-C lexer and parse calls with process CPU clocks.
Its emission residual is inclusive `print_dump` minus inclusive `parse_fn`,
so it includes source/AST setup, output I/O and cleanup as well as emission.
It is diagnostic and does not replace the uninstrumented throughput pairs.

Phase diagnostics on the table-based T4 program, median of five interleaved
runs (`phases.json`): lexer **25.124→24.164 ms**, inclusive parse (including
lexing) **46.152→44.853 ms**, emission/setup/I/O/cleanup residual
**56.459→54.002 ms**. These small shifts are consistent with the table variant
already avoiding most byte appends. Capacity policy stays geometric; bounds
checks stay present, and reservation elimination was already active. The
measured push overhead was the string-storage and unconditional grow-helper
path, not a change in bounds or trap behavior.

Validation: workspace build and tests pass (640 passed, one existing ignored
case); Pilot/C/Rust lockstep passes. The C sanitizer corpus passes both ASan
and UBSan, explicitly selecting every supported Build 6 fixture (seven files,
21 cases). The cached-object constant is a deliberate native refusal and
passes in Pilot. Both T4 variants pass 46/46 Pilot tests. Constant values also
build through main's reachability selection. `python3 ref-check` passes.

The completed `node scripts/check.mjs` run (default Node 22) fails only the two pre-existing archived T4
source line caps: Laser `parser.lsr` 1865 counted lines and Rust `parser.rs`
1542. Both violations exist at baseline `6223e35`; these evidence files are
unchanged. Cap regressions (22/22), issue formatting, and LLP validation pass.
The real Git index is sandbox read-only, so tracked-file checks use a
worktree-local disposable index/object directory under `target/build6/gate/`.
The Git wrapper applies it only in this repository, leaving cap-test temporary
repositories independent. `issue.mjs close` likewise uses its documented
plain-rename fallback after `git mv` is denied; stage the filesystem moves
with the implementation. No commit was made.

With the required installed Node 24.18.0, `npm run check` also exceeds the
60-second aggregate budget under machine load (last run: 60.08 s), during cap
regressions, so its later checks time out. Running those checks independently
with Node 24 gives 22/22 cap regressions and passing issue formatting;
standalone Python LLP validation also passes. The earlier complete gate run
finished in 52.79 s with exactly the two baseline cap violations. The gate is
therefore not clean; neither the baseline exceptions nor the time budget were
changed to hide these failures.

Round 2 review fixes (2026-10-23): the exact suffix-snapshot program passes
Pilot but fails C and produces Rust `E0502` before the fix. Flattening now
keeps the original chain unless each earlier borrowed suffix is stable across
all later suffixes. Owned suffix temporaries retain their snapshots, including
strings read through object aliases. The normalized
`StrAppend(Read(place, Use::Clone), suffix)` receiver now reaches storage reuse
under the literal-suffix and same-place proofs. Shared default-mode object
parameters may reuse their cell fields; the shared-reference guard still
excludes ordinary value storage. Reservations and the literal-only object
proof remain in force.

`tests/native/append_places.lsr` adds the reviewer's exact program, a write
after an intervening literal, an object suffix changed through an alias, and
30,000 twenty-byte appends to an object field. All eight fixture cases pass
Pilot, C, Rust, ASan C, and UBSan C. The new Rust unit test inspects the growing
helper's lowered assignment for `StrAppendPlace(BorrowMut(field), literal)`;
it fails against round 1's `StrAppend(Read(Clone), literal)`, so an output-only
quadratic implementation cannot pass. Separate generated-C counters on the
growing-field case report **2 mallocs, 16 reallocations**, rather than one
allocation per append. Counter instrumentation is outside the timing runs.

The post-fix remeasurement uses the preserved pre-P61 binaries (compiler
`6223e35`) and newly built C binaries in `target/build6/round2/`, with the
same input, complete golden-byte check, five alternating AB/BA pairs, and the
same `measure.py` timing/RSS method. Raw samples, order, load, input hash, and
both CPU measures are in `direct-round2.json` and `original-round2.json`.

| Round 2, median of five | Before P61 | After round 2 |
|---|---:|---:|
| Table-free T4 direct concat CPU ms (`time`) | 750 | 110 |
| Table-free T4 peak RSS MiB (`wait4`) | 27.84 | 28.14 |
| Original parser CPU ms (`time`) | 500 | 460 |
| Original parser peak RSS MiB (`wait4`) | 209.14 | 208.19 |

The prior roughly **7×** direct-variant result survives: this run is **6.82×**
with the 10 ms timer resolution (previously 7.00×). The original parser improves
1.09×. Both pairs remain byte-identical to `golden.json`. `wait4` CPU, which
includes the timing utility's overhead, is respectively 772.662→130.074 ms
and 511.742→475.055 ms. The sandbox still denies time's RSS sysctl, so RSS
continues to come from `wait4`; the raw denial is retained.

```sh
python3 ladder/04-parser/bench/build6/measure.py target/build6/before/direct/main-c target/build6/round2/direct/main-c direct-round2
python3 ladder/04-parser/bench/build6/measure.py target/build6/before/original/main-c target/build6/round2/original/main-c original-round2
```

Round 2 final validation: `cargo build --workspace` passes; `cargo test
--workspace` passes **641 tests, zero failures, one existing ignored test**,
including the full Pilot/C/Rust lockstep corpus and the C ASan/UBSan corpus.
Standalone `python3 ref-check` passes. With Node 24.18.0,
`node scripts/check.mjs` reports the same two pre-existing archived T4 line
caps and exceeds its 60-second aggregate budget (60.02 s), timing out its
final reference check. Individual checks complete: cap regressions 22/22,
issue formatting and Python reference validation pass; budgets report only
those same two line caps. No gate budget or exemption was changed. The two
new measurement JSON files are included in the worktree-local disposable
index for tracked-file checks; the real index and commits remain for the
orchestrator. Final logs are `target/build6/round2-*.log`.

## Round 3: shorthand moves and executable performance guards

The native expression walk now visits record and record-update shorthand
through sema's synthesized path. This makes the shared stability proofs see
the move in `Wrap { r }` and `Boxed { h }`. The exact suffix regression is in
`tests/native/append_places.lsr`; the handle-store regression is in
`tests/native/handle_assignment.lsr`. The append fixture also grows an inline
`5.to_string()` receiver and executes helpers for every receiver kind.

`laser-native` unit tests now assert `StrAppendPlace` for owned locals,
inout strings, value-record fields, constant and variable list indices, and
object fields. They assert `ByteExtend` for literal lists, clone sources,
and byte conversions, plus `ListPush` for the byte helper. The constant
fixture is built in `Mode::Main` for both C and Rust and must print the exact
24 UTF-8 bytes, including a NUL; Pilot's main prints the same bytes.

The 30,000-append test now has an allocation bound executed by `cargo test`.
`LSR_COUNT_ALLOC` enables counters in `lsr_alloc` and `lsr_grow`; the test
requires fewer than 64 malloc/realloc calls and observes **18**. A separate
growth-call counter requires byte pushes within capacity to skip `lsr_grow`.
Disposable generated-C controls verify these guards reject a copying
replacement (**60,001** allocations, exit 1) and the previous unconditional
push-growth call (exit 2). Their log is
`target/build6/round3-allocation-controls.log`. This supersedes round 2's
out-of-band allocation evidence with an automated regression bound.

For the remeasurement, `target/build6/round3/direct-source` was reconstructed
from `changes/laser-T4/exact_lexer`, omitting `tables.lsr`, by applying the
unchanged `direct.patch` with `patch -p1`. Every other copied file is
byte-identical to T4. Source and patch hashes are retained in
`target/build6/round3/reconstruction.json`. The parser arm is rebuilt from
the unchanged `ladder/04-parser/laser` package.

After the workspace tests finished, each pair ran five alternating AB/BA
iterations against the preserved pre-P61 binaries (`6223e35`). Full output
was checked against `golden.json` before timing. The new raw samples are
[`direct-round3.json`](direct-round3.json) and
[`original-round3.json`](original-round3.json); they include input, binary,
source and patch hashes, ordering, load, and raw timing stderr.

| Round 3, median of five | Before P61 | After round 3 |
|---|---:|---:|
| Table-free T4 direct concat CPU ms (`time`) | 770 | 110 |
| Table-free T4 peak RSS MiB (`wait4`) | 27.94 | 28.16 |
| Original parser CPU ms (`time`) | 470 | 460 |
| Original parser peak RSS MiB (`wait4`) | 209.25 | 209.28 |

The roughly **7×** result survives (**7.00×** on the same coarse CPU metric).
The parser arm is **1.02×**, within the 10 ms timer resolution. Precise
`wait4` CPU, including the timing utility's overhead, is 789.323→124.211 ms
for direct T4 and 492.403→485.584 ms for the parser. The same sandbox denial
prevents `time -l` from reporting RSS, so RSS again comes from `wait4`.

```sh
./target/debug/laser build target/build6/round3/direct-source --target native --emitter c --out target/build6/round3/direct
./target/debug/laser build ladder/04-parser/laser --target native --emitter c --out target/build6/round3/original
python3 ladder/04-parser/bench/build6/measure.py target/build6/before/direct/main-c target/build6/round3/direct/main-c direct-round3
python3 ladder/04-parser/bench/build6/measure.py target/build6/before/original/main-c target/build6/round3/original/main-c original-round3
```

Round 3's workspace build and tests pass: **645 passed, zero failed, one
existing ignored test**, including the complete Pilot/C/Rust lockstep and C
ASan/UBSan corpora. All ten append tests, four byte tests, and the constant
test pass in Pilot/C/Rust. The handle fixture agrees on four passes (including
the new shorthand move) and its two intentional index/access traps. C and
Rust constant mains print the same bytes as Pilot. The merged D2/P62 float
conversion sanitizer test also passes. No review finding remains unfixed.
Logs are `target/build6/round3-*.log`; generated controls and binaries stay
under `target/build6/round3/`. No Git index write or commit was made.

Final standalone `python3 ref-check` passes with zero errors. The Node 24.18.0
repository gate passes all budgets, 22/22 cap regressions, issue format, and
LLP references/metadata: the initial `node scripts/check.mjs` run took 58.07 s;
the final `npm run check` (the same script) took 40.37 s. Main's archived
ladder evidence exemption is retained. The three conflict files contain no
markers; their index entries remain unmerged until the orchestrator stages
them. The two round-3 JSON evidence files also await orchestrator staging.
