# Build 7 — author frictions, 2026-10-24

[observed] This lane resumes the interrupted Build 7 work in `lane-build7`.
The baseline compiler and generated C were preserved before the changes at
entering revision `0549868ebd3c898d0ff3fed278ab49c1899cdd94`.
`provenance.json` records compiler hashes, toolchains and unchanged application
source hashes; `timings.json` records generated-C/binary hashes and every sample.
The rung-5 author program and application-output goldens are unchanged.

## Copy regressions

[observed] The entering compiler **already borrowed the inout record field**
under P50. Build 7 pins that behavior rather than claiming a new improvement
there. `tests/native/borrow_fields.lsr` also checks the necessary snapshot when
a later argument mutates the root. The shared-IR assertion checks a projected
borrow; an explicit copying IR control allocates on every iteration.

[observed] The other three cases transfer dead owned storage in the shared IR,
so both emitters receive the same ownership decision. Owned match bindings
transfer even when the match repeats inside a loop. Matching a surviving
source still preserves its snapshot. Guards, stored views, simultaneous loans,
inout/default parameters and loop-carried values retain their safety fences.

| Fixture/case | Baseline allocations | Build 7 | Copy control |
|---|---:|---:|---:|
| `borrow_fields.lsr`, 1,000 field calls | 1 | 1 | 1,001 |
| `match_temporary.lsr`, owned temporary payload | 2 | 1 | — |
| `utf8_transfer.lsr`, dead UTF-8 argument | 3 | 2 | — |
| `match_own.lsr`, lend then pass binding as own | 2 | 1 | — |
| `match_own.lsr`, simultaneous read/own arguments | 3 | 2 | — |

[observed] The last row retains one necessary snapshot for the simultaneous
arguments. All counts include creation of the 1,024-byte payload; the UTF-8
case also includes the independent string-to-bytes copy. The C runtime's
`LSR_COUNT_ALLOC` instrumentation counts allocation/reallocation calls, not
bytes. `allocations.json` preserves the results. Native unit tests in
`crates/laser-native/src/tests/build7.rs` assert both the IR and these bounds;
the preserved baseline emitter produces the old counts and fails those bounds.

## Newly available operations

[observed] `templates.lsr` checks integer boundaries, floats, bool, unit,
UTF-8/NUL, evaluation order and a trap in an earlier hole. Native templates
support these primitive Display types; other Display types still receive an
explicit `E_UNSUPPORTED`. `bytes_slice.lsr` checks independent half-open byte
slices, arbitrary bytes, empty/end ranges, operand order and bounds traps.
The CLI's native fixture loop compares Pilot, C and Rust verdicts, including
intentional failures/traps. The C sanitizer loop includes all six new pure
fixtures under both ASan and UBSan.

[observed] `caps.args.list()` provides ordered arguments after the executable
name as independent `List<string>` snapshots. The checker registers opaque
`Args` authority and its effects; Pilot gets injected argv, including through
`laser run path -- args`, and fake roots support `set_for_test`. C carries
argc/argv through Caps/Args values; Rust accesses process argv behind Args.
Native invalid UTF-8 traps on list access. `arguments.lsr` and
`crates/laser-cli/src/argument_tests.rs` check empty/Unicode/space arguments,
option-looking application arguments, `--ghost`, fake isolation/snapshots,
lexical provision, retained-session Args, capability queries, forged authority,
missing effects, host-setter refusal,
both native mains, and argument handling under both C sanitizers. Native
test-mode capability fakes retain their existing explicit refusal.

## Remeasurement

[observed] `bench/input.ops` was absent. The authorized fallback repeats
`fixtures/public/09-mixed-large.ops` 200 times (10,272,600 bytes), passed as
`KV_INPUT=target/build7/mixed-large-200.ops`. Each pair has one warm-up per
side, then five samples per side in alternating before/after order. CPU is
`wait4` user+system time, wall is a monotonic timer, and peak RSS is Darwin
`wait4.ru_maxrss` in bytes. Every output hash matches within its pair.

| Native C program | Before median CPU ms | After median CPU ms | Before/after peak RSS bytes |
|---|---:|---:|---:|
| Unchanged rung-5 kvstore | 388.547 | 390.965 | 14,876,672 / 14,761,984 |
| `field_loop.lsr`, entering P50 / Build 7 | 9.762 | 9.094 | 1,441,792 / 1,441,792 |
| Historical field-copy control / Build 7 | 324.024 | 6.422 | 1,671,168 / 1,441,792 |

[observed] The final rung-5 author program already worked around the hidden
copies. Its 0.6% CPU increase is within the run spread; these samples establish
no throughput improvement. The entering field lowering already borrows, so
its small launch-dominated timings establish no new improvement either. The
historical control restores exactly one `clone_buf`/drop around `f_code_at`'s
field argument in baseline generated C. It copies a 64 KiB field 100,000 times
and is **50.5×** slower in this pair. It is a reconstructed control, not the
entering compiler. Wall times are recorded but sensitive to shared-host load.

[observed] Reproduce using the preserved binaries with
`python3 ladder/05-btree/bench/build7/measure.py`. The script explicitly
constructs and compiles the historical copying control; its replacement is
asserted to occur exactly once. To recreate the binaries, preserve a compiler
built at the entering revision as `target/build7/before/laser`, and use it and
the changed compiler to build `ladder/05-btree/laser/kvstore` and
`ladder/05-btree/bench/build7/field_loop.lsr` with
`--target native --emitter c --out target/build7/{before,after}/{kvstore,field}`.
Toolchains: Apple clang 21.0.0, rustc 1.97.1, arm64 Darwin; C uses the normal
native flags `-std=c11 -O2 -ffp-contract=off -g -w -lm`.

## Decisions and verification

[observed] LLP 0007's dated Build 7 section records P64 (copies), P65
(templates/slices), and P66 (argument capability). The guide and prelude
document the new surface. Verification results are recorded in that section.
Git staging cannot write this linked worktree's shared index under the sandbox.
The tracked-file gate uses a disposable `target/build7/check-index` containing
all new paths, so budgets and reference checks include them without changing
the shared index. Node 24.18.0 is selected explicitly for `npm run check`.

[observed] Adding Args registers five new builtin definitions, shifting the
Node DefId exposed by two orphan-cycle retention goldens. Only their nominal
type numbers were corrected (893→898 and 894→899); cycle counts, object IDs,
statuses and all other expected records were retained.

[observed] Final validation passes: `cargo build --workspace`,
`cargo test --workspace --no-fail-fast` (707 passed, one existing ignored),
`python3 ref-check`, and Node 24.18.0 `npm run check` (8.76 seconds).
All new C fixtures pass both ASan and UBSan, including the argv main.
Both rung-5 binaries match all 16 public goldens. The final compiler
reproduces the measured generated-C sources exactly; its hash is also
recorded in `provenance.json`. Earlier shared-host runs exceeded the
unchanged Lean proof test's ten-second module limit; the final complete
workspace run passes it without changes to the proof runner or semantics.
Rustfmt checks pass for all changed Rust files.

## Changed files

```text
crates/laser-cli/src/args.rs
crates/laser-cli/src/argument_tests.rs
crates/laser-cli/src/commands.rs
crates/laser-cli/src/lib.rs
crates/laser-cli/src/query.rs
crates/laser-native/src/c_types.rs
crates/laser-native/src/emit_c.rs
crates/laser-native/src/emit_c/builtins.rs
crates/laser-native/src/emit_rust.rs
crates/laser-native/src/ir.rs
crates/laser-native/src/lower.rs
crates/laser-native/src/lower/access.rs
crates/laser-native/src/lower/calls.rs
crates/laser-native/src/lower/control.rs
crates/laser-native/src/lower/templates.rs
crates/laser-native/src/runtime.h
crates/laser-native/src/tests.rs
crates/laser-native/src/tests/build7.rs
crates/laser-pilot/src/builtins/capabilities.rs
crates/laser-pilot/src/builtins/mod.rs
crates/laser-pilot/src/eval/call.rs
crates/laser-pilot/src/lib.rs
crates/laser-pilot/src/runner.rs
crates/laser-pilot/src/session.rs
crates/laser-pilot/src/value.rs
crates/laser-pilot/src/world.rs
crates/laser-sema/src/builtins.rs
crates/laser-sema/src/builtins_data.rs
crates/laser-sema/src/check/authority.rs
crates/laser-sema/src/copyable.rs
crates/laser-sema/src/ownership.rs
crates/laser-sema/src/resolve.rs
docs/laser-guide.md
examples/subscription/negative/orphan_cycle.expected.jsonl
ladder/05-btree/bench/build7/README.md
ladder/05-btree/bench/build7/allocations.json
ladder/05-btree/bench/build7/field_loop.lsr
ladder/05-btree/bench/build7/measure.py
ladder/05-btree/bench/build7/provenance.json
ladder/05-btree/bench/build7/timings.json
llp/0007-v0-implementation.plan.md
std/prelude.lsr
tests/conformance/retention/orphan_cycle.expected.jsonl
tests/native/arguments.lsr
tests/native/borrow_fields.lsr
tests/native/bytes_slice.lsr
tests/native/match_own.lsr
tests/native/match_temporary.lsr
tests/native/templates.lsr
tests/native/utf8_transfer.lsr
```

## Round 2 review fixes — 2026-10-24

[observed] C container helper generation treats opaque Caps/Args equality as
true and ordering as zero. `argument_containers.lsr` carries both authorities
through records, tuples, Options, Lists and enums; all ten reads observe argv.
The shared argv fixture harness runs Pilot (normal and ghost), C, C+ASan,
C+UBSan and Rust. `arguments.lsr` traps E_CONVERSION_FAILED for bytes FF and
C3 on list access; `arguments_unused.lsr` runs normally with invalid argv.
The CLI uses args_os, Pilot stores OS strings until list access, and Args.list
requires io, alloc and trap. The executable-level regression checks that
Pilot produces a normal trap diagnostic rather than a Rust panic.

[observed] `match_view_retained.lsr` destroys an independent Option<string>
copy before reading a view returned through a borrowed match. Borrowed
pattern aliases resolve to their owning subject for view lifetime checks;
the last-access pass propagates retained loans back to that subject.
Live record subjects stay borrowed and only consumed bindings are copied.
A borrowed subject becomes owned only when last-access analysis proves a move;
fresh owned bindings, including own-self receiver records, then transfer.
Template appends borrow string holes, start with the first nonempty part and
skip empty literal parts; a first string hole still supplies the owned result.

[observed] Allocation calls measured with LSR_COUNT_ALLOC include setup.
The before counts below were measured from round 1's emitter before these
lowering fixes; this does not rerun or change the earlier throughput study.

| Fixture/case | Round 1 | Round 2 |
|---|---:|---:|
| `match_record_alloc.lsr`, 1,000 reads of a record with 1,000 heap strings | 1,003,009 | 2,009 |
| `template_alloc.lsr`, 1,000 greetings with a 1,024-byte hole | 4,001 | 3,001 |
| `template_alloc.lsr`, 100 accumulator appends | 399 | 200 |

[observed] The owned-record receiver case uses one allocation for its payload.
The original P64 bounds remain [1, 1, 2, 1, 2], with the field-copy control
still [1,001, 1, 2, 1, 2]. All new pure fixtures join Pilot/C/Rust lockstep
and C sanitizer coverage; argument mains use the argv integration harness.

## Round 3 review fixes — 2026-10-24

[observed] The new allocation assertions failed against the entering round-2
lowering. C now creates shallow guard aliases without clearing the subject or
registering alias drops. Only a successful guard clears the subject slots and
admits owned bindings. Failed guards and early exits leave subject cleanup
intact. Guards that call an owning function still copy for that call.

[observed] Self-append templates reuse P61's concat storage proof: the first
nonempty hole must name the destination, later holes cannot mention its root,
object destinations require literal suffixes, and earlier borrowed suffixes
must remain stable through later holes. `template_places.lsr` checks inout,
field/index and object destinations, aliases, suffix mutation and early exits.
Each loop body receives a last-access pass limited to its newly declared
locals; nested repeating regions and loop-carried owners retain their copies.

[observed] Counts below include payload/setup allocations, measured by
`LSR_COUNT_ALLOC` in `crates/laser-native/src/tests/build7.rs`.

| Regression | Round 2 | Round 3 |
|---|---:|---:|
| `match_guards.lsr`, one failed guard / passing local / Result | 2 each | 1 each |
| Guarded record with three heap strings and a list | 8 | 4 |
| Three failed guards | 4 | 1 |
| Nested outer/inner guards | 3 | 1 |
| Owning call in a failed guard, then consuming arm | 3 | 2 |
| Early return from a guard | 2 | 1 |
| `template_alloc.lsr`, 100 appends of 1,024 bytes | 200 | 9 |
| 2,000 appends of 100 bytes | 4,000 | 13 |
| `utf8_transfer.lsr`, 10 loop-local consuming matches | 20 | 10 |
| Ten loop-local UTF-8 conversions, for / while | 30 each | 20 each |
| Loop-local UTF-8 conversion followed by break | 3 | 2 |
| Invalid bytes.slice: allocations before trapping | 0 | 0 |

[observed] The concat control for 100 appends also allocates 9 times. Both
emitters now report Pilot's exact `byte slice outside bounds` message with
E_INDEX_OUT_OF_RANGE. The slice regression checks both native messages and
zero C allocations before the trap; its message assertion failed on round 2.
The original P64 allocation bounds and field-copy control remain unchanged.

[observed] Reviewer probes t01, t02 and t03 agree on Pilot, C, Rust, C+ASan
and C+UBSan, including intentional traps and their byte-slice message.
The unchanged rung-5 kvstore matches all 32 public and withheld output
goldens with each of C, Rust, C+ASan and C+UBSan (128 comparisons).
The Node 24.18.0 repository gate passes in 41.53 seconds, including both
new fixtures through a temporary Git index/object directory scoped to this
worktree. No maintained source file reaches 1,500 lines.

[observed] Final `cargo build --workspace` and
`cargo test --workspace --no-fail-fast -- --test-threads=2` pass: 713 tests
passed, one existing performance test ignored. All 38 C sanitizer fixtures
pass. An earlier full run hit the unchanged proof runner's ten-second
Specification module budget during heavy host load; its isolated retry and
the final full run both pass. No proof runner or semantics source changed.
