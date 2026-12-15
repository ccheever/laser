# Game input experiment

[observed] The scalar slice uses explicit binary32 bit rounding with a
magnitude guard. The unguarded seed overflowed at maximum finite. Two
tests passed in all three arms and on wasm32. The native oracle compared
100,012 results bitwise. No heap storage is involved. The initial native
link failed with `clang: error: invalid linker name in argument '-fuse-ld=lld'`
and the wasm link with `posix_spawn failed: No such file or directory`.
The game toolchain supplies both linkers. Clang needs a versioned wasm-ld
name, supplied locally by oracle/env.sh. Timing is reserved for the hub.

[observed] Control lookup uses the Rust declaration order for physical
numbers and a separately sorted byte index for exact matching. The K
test rejected an inserted plus in each of the 150 names. Suggestions use
one edit-distance row and three scores, including lexical rank.

[observed] The merged rules put vectors first. oracle/record.rs wraps
the unmodified Rust crate at test time. All 78 integration cases ran through
the recorder. Their initial standalone build needed CARGO_PKG_NAME for
the core components macro. The unit module uses private helpers. Additional
public probes harvest those inputs and fragment faults separately. The
million-byte case is run by the original test and its vector records the
byte count and exact bounded sentence. Identical owner histories share
a replay function. The manifest maps every recorded owner to it.

[observed] Vendored the base text and number snapshot by Git revision
(the merged copy has no numeric label). Removed the local decimal reader,
shortest writer and UTF-8 walker. The first 110 checks on the bindings
subset passed all three arms including the vendor tests. All string and
numeric work stays in K. The shared Unicode tables increase source size.

[observed] First full replay failed with
`FAIL test_gi_trace_127: pilot=Ok(0) arm1=... 0 0 arm2=... 0 0`,
179/180 passed. The LostDoubleRelease seed duplicated each release
immediately. Rust appends the duplicates to the entire original batch.
Moved the seeded duplication after sync and kept the vector unchanged.

[observed] All 180 checks passed the second run with the unchanged
vectors. The first Wasm execution returned `RuntimeError: memory access
out of bounds` in function 173. The two fixed owner arrays alone exceed
the default stack. The linker option requires a separate argument.

[observed] The first mutation pass reported 4/4 passed for three mutants
that should have failed (changing the key prefix, maximum name length in
a sentence, and row order). The isolated `eq_at(0, t)` probe in the lane
BLOCKERS.md accepted unequal dynamic byte slices on all three arms. The
explicit byte loop passed 180/180 unmutated checks. The case-sensitive
KeySpace input can still rank Space first by edit distance alone. Use
the lowercase keyspace vector for the prefix mutant. Both inputs remain
in the normal replay.

[observed] Update 1 (dc92ac9b) supports plain fixed-width integer
records in declaration-only files. It does not remove this join.
gi_Config passes through constructors and gi_Vector uses binary32.
All shared local records live in types.lsrk. A single owner uses ten
variable sections plus a refusal tail and a directory of word offsets.
The copy of base is unchanged. No game-core Sim or game-data save code
runs in the K input crate. The integration fixture drives those actual
Rust dependencies with K's logical events.

[observed] All three previously surviving mutations now fail with a
value mismatch in every arm. The full check reruns them independently.
The dependent exact-game-arena-shooter passed 46 tests, with its
opt-in tick timing ignored by Cargo. The unmodified conditional
delivery test passed separately in both stock and adapter builds.

## Comparison before the independent audit

[observed] [The gate](evidence.json) at dc92ac9b recorded 2,828 calls,
278 histories and 173 distinct traces, including eight deterministic
random runs from seed 0xa5d934b1. All 182 tests passed under native
optimization, forced checks with ASan/UBSan and Pilot. Node passed the
same 182 tests on wasm32 with a 4 MiB stack. All 33 independent edits
failed on their designated traces in all three arms. The extra native
scalar comparison matched 100,012 binary32 results. The integrated
adapter passed the same 88 debug, 43 release and one conditional test
as stock. The 46 dependent tests exercised the native adapter only.

[observed] Lean verified portable claims for both targets. The native
library had 955 approved sites and 1,015 residuals. The Wasm replay,
which also includes the tests, had 1,219 approved sites and 1,127
residuals. Residual checks remain live. These counts give no guarantee
of termination, host loan validity or equivalence for unseen traces.

[observed] The local subset of game-core uses player and tick values,
pointer and ray words, and input kinds in devices.lsrk, hub.lsrk and
events.lsrk. quantize.lsrk rounds and axis.lsrk uses K f32_sqrt. For
game-data shared_sort_by, bindings.lsrk and index.lsrk order rows and
channels locally and maintain target heaps. errors.lsrk and refusal.lsrk
encode the needed Argument and Fragment cases. Other local replacements
for Rust library operations include buffer growth within a loan, section
compaction, indexed search, lexical ordering and one-row edit distance.
The common base snapshot supplies UTF-8 and decimal operations.

[observed] A caller must protect live owner words, lend disjoint storage
and keep within u32 indexing. K returns capacity failure for a short
loan. Growing a section can move the full suffix. Trap recovery requires
discarding unpublished work with unknown charge. The private tests check
retry and append, malformed UTF-8, short text output and refusal lifetime.
The compressed million-byte probe checks the length branch and sentence.
The unmodified native test sends all the bytes. Seeded private helpers are
exercised by the original Rust module via ABI probes. The recorder shares
identical histories, so 173 is a trace count, not a Rust test count.

[observed] Joining sources delayed detection of helper naming collisions.
K also requires explicit argument labels for multi-argument calls and an
explicit discard such as `let _=gi_reset(edit h:)` for unit results.
The isolated dynamic equality failure reproduced on dc92ac9b too. The
byte loop in the checks and base_compare in the implementation avoid it.

## Joined pad baseline

[observed] Ran `bash check.sh bench` once. [Five pairs](oracle/baseline.csv)
alternate order on the same host. Each loop processed 250,000 LeftX
samples, with a 0.2 dead zone and scale 2. Both returned 230,011 events
with digest 6fccce2f04473e6e in every pair. Median elapsed time was
16.647 ms for optimized Rust and 22.249 ms for optimized native K.
K took 34.4% longer at the median of the paired changes, with individual
changes from +25.8% to +46.5%. Median process peak RSS was 2,508 KiB
for Rust and 2,364 KiB for K. The ranges were 2,460–2,596 KiB and
2,312–2,532 KiB respectively.

[inferred] This is a slowdown on one shared-machine workload. The timed
loops include output checks and K's generated call boundary. Setup and
join precede timing. K reuses a 512-word loan and Rust reuses a one-event
vector. RSS includes the full process and cannot establish an allocation
win. No separate noise control, attribution or integrated timing campaign
was run. Keep shipping Rust in place. Profile the integrated path separately.

## Audit regressions before changes

[observed] Added nine Rust probes after the original suites. The recorder
now retains the binding seed across hub creation and rebind, and catches
overflow from raw_into while checking the event buffer. Before any K
implementation change, running the 39 new traces and nine existing K
tests gave 41/48. Traces 174 and 176 (duplicates), 196 and 198 (held
kind), and 210 (unlisted key) returned `pilot=Ok(0)` and both native
arms reported `0 0`. Traces 201 and 203 (last-tick pulses) reported
`integer overflow: 18446744073709551616 outside Scalar(U64)` in Pilot
and `2 0` in each native arm. Stock Rust panicked before pushing an
event. Its raw_into writes last_tick before calling relative. The
coordinator requires the K owner to remain entirely unchanged here.

## Repair and integration

[observed] After lookup, latch and held-kind repairs, the focused run
was 46/48. Only 201 and 203 still trapped. Checking the second tick
before publishing, then adding the owner and signed-zero tests, brought
the focused run to 50/50. The held list uses one word per entry as
before. The low bit selects the action or axis list. A seeded target
can have both entries. Duplicate channel lookup now finds the upper
bound of a stable group ordered by target and row. The matching and
latching probes cover first and last names in different orders.

[observed] The first adapter rebuild after exposing the delivery seed
failed twice with ``error[E0603]: function `args` is private``. Restored
its visibility for the caller and changed the caller to pass the word
count from gi_fragment. The stock and K-backed builds then agreed on
the original tests, the public surface probes and raw, lost and
unknown-control delivery with and without the seed. The independent
delivery seed clears only the returned argument view. The non-delivery
Fragment retains its arguments.

[observed] The merged base snapshot 002 contains the same text and
number interfaces with a renamed is_signed parameter. The vendored
files now match it byte for byte. Its former inline checks are in
tests/base.lsrk. The compiler pin remains dc92ac9b and the record join
and explicit byte comparator are still necessary. Loader paths now
come from the environment. Checked a native library build without
RUST_TREE and tested the new wait4 wrapper on a small Linux child.
The earlier paired observations predate the repairs. No new benchmark
or macOS run is claimed.

## Clean rerun after the audit

[observed] Exported the committed crate at 7b10c830 into an empty
directory and ran its check.sh from the parent with fresh Cargo and
Laser caches, explicit tool and tree paths, and lane variables unset.
[The new evidence](evidence.json) supersedes the earlier counts.
The recorder collected 2,965 calls in 324 histories. All 212 distinct
traces and 13 K tests passed under all three native test arms and
as 225 Wasm tests in Node. The check rejected 54/54 substitutions
and matched 100,012 scalar results bitwise. The native library had
957 approved sites and 1,052 residuals. The Wasm replay had 1,327
approved and 1,173 residual. Both targets verified with Lean.

[observed] Stock and adapter each passed 88 debug, 43 release, one
conditional, two surface, three normal delivery and three seeded
delivery cases. The dependent passed 46 with one opt-in timing
ignored. The K-only build also passed with fresh directories and
RUST_TREE unset. Its joined source matched the gate's input byte for
byte. No equivalent macOS host was available for this rerun.

## Second audit, before the hub repair

[observed] The focused replay at 378c10b8 gave 26/30. For 201 and
203 (clock and visits after overflow) and 213 and 214 (mixed target)
the result was `pilot=Ok(0)` and each native arm printed `0 0`.
The new instruction explicitly tests what happens after catching the
panic. It supersedes the previous demand for a byte-identical owner.
The stock oracle still requires the event output to be unchanged.

[observed] Following compiler note 03, now use a typed binary32 local
for all three scale operations in quantize.lsrk. The earlier pin fallback
is gone. The check obtains the compiler commit from K_PIN or LASER_PIN,
the Rust version from rustc and library paths from Cargo artifact messages.

## Second audit, after the hub repair

[observed] The repaired focused replay passed 30/30. Both seeded
histories exercise a shared action and stick target. Extra matching
action entries survive holding and are removed together on release.
A new K test also exercises twelve entries under a two-row table,
including a holding loan one word too short. The controller can now
reserve space for identical names appearing many times.

[observed] The Update 2 dynamic eq_at reproducer passed 1/1 on
378c10b8. Replay now calls it after checking the lengths. The fixed
module order remains necessary for private float records. No source
change was required for undeclared names. The port uses f32_sqrt for
game/math's x.sqrt() and explicit grid rounding. There is no
platform trigonometric function or hypot call in this crate.
Game input calls the shared byte comparison and UTF-8 functions and
uses its own ASCII-only name folding. It uses no Unicode versioned
case mapping in its algorithms. Round 2 used the shared snapshot 002.

[observed] The mutation sweep used the compiler crates matching the
pin. The initial scratch driver needed Some(PointerWidth::W64) to
resolve Rust error E0308. The first isolation test returned
`FAIL test_gi_connection_isolation 0` because its second join at
tick zero was stale after tick one. Both joins now use tick one.
One preliminary test missed a reversed contact search by checking
only the most recent view. Checking both ends exposed it. The decimal
parser mutant at line 313 survived a short leading-zero case because
the exponent and length errors canceled. A leading-zero value near
the finite limit (0001e38) exposes the wrong overflow decision.

[observed] Each of the 151 initially accepted substitutions was
checked again with the full joined 258 tests. The tool reports
line and token, omitting column. Replacing every matching occurrence
individually and including the two stopped processes gave 167 distinct
programs. 131 returned false, 12 raised a checked runtime error, one
exceeded ten seconds and 23 passed. Three of those 23 are positions
on the same reported number.lsrk line 342. See oracle/sweep.tsv and
mutation-survivors.tsv. This exploratory screen measures behavior
on one checked backend. The separate permanent mutation gate requires
a value mismatch in every arm.

[observed] Running the recorder again over the debug adapter found
two missing overflow records even though the sixteen validation
tests passed. The recorder expects a static str. An owned String
caused its downcast to panic before saving the record. The enclosing
test caught that panic. Before repair the stricter surface test gave
1/2 over K and 2/2 over stock, with `left: None` versus
`right: Some("attempt to add with overflow")`. The adapter now
retains the fixed K diagnostic and panics with its static string
view. The strict test passed 2/2. Repeating the recorder through the
adapter produced 344 byte-identical owner files across the six
original suites and both extra drivers. For this scratch comparison
rustc initially reported E0463 for the recorder. Supplying its
dependency as libexact_game_input.rlib resolved the lookup.

[observed] An additional scratch comparison used four seeded mixed
tables, eight runs per table in each of ordinary, RebindAll,
RebindKeepsKind and DropLatch modes. Each run drove 192 operations
with keyboard, two pads and pointer, including rebind, let_go,
ties and nonfinite axis inputs. The event sequence, holding,
prompt, key state, LeftX bits and visit count after each of 24,576
steps matched stock. This is supplemental Linux debug evidence.
The committed regressions and gate stand on their own.

## Round 2 gate

[observed] bash check.sh finished in 12m03s on Linux x86-64 with
fresh output directories and rustc 1.100.1. The two adapter-only files
changed during the mutation stage before either was used. Compared
the export to a fresh archive of fdea49478 before integration and
again after the run. Only evidence.json changed after the run.
The build without RUST_TREE produced identical joined K.
See [evidence.json](evidence.json) for the actual pin and counts.

[observed] Lean verified portable claims and postconditions on both
targets. Residual runtime checks remain at 1,062 of 2,023 sites in the
native library and 1,241 of 2,845 in the Wasm replay. The run matched
258 tests on each native arm and Wasm, refused all 63 permanent seeds,
and matched 100,012 scalar cases. Both original and adapter builds
passed 88 debug, 43 release and nine conditional or additional cases
per side. The dependent passed 46 with its timing test ignored.
No new performance campaign or macOS result is claimed.

## Third audit before repair

[observed] The new Rust histories gave 44/48 with the old gi_wheel
on Laser 2f0700f0. Traces 236, 237, 241 and 242 each reported
`pilot=Ok(0)` and both native arms printed `0 0`. They combine a
wheel action and a stick on the same target under AcceptAmbiguous.
Ordinary quantization passed. WrongStep and SkipQuantize exposed
a raw negative zero in the target's first component.

[observed] The sign mask changed that replay to 48/48. Reinstating
the old guard failed trace 236. The three previously undetected
mutations failed traces 230, 229 and 227. Operation 30 in the recorder
keeps the original binding calls when an axis has a literal negative
zero dead zone. Serializing to canonical text loses that sign.

[observed] The parser now uses the shared Unicode table in snapshot
006 for non-ASCII separators. Number conversion still uses 002. The
check regenerates the tables with the game compiler and compares the
constant definitions byte for byte. The first scalar driver reported
`whitespace '\n'`, `left: false`, `right: true`. Its expected result
used is_whitespace even though a line feed terminates a binding. The
corrected driver submits the same document to the Rust parser and K.

[observed] The initial skip test reported unrefused skips for gi_axis,
gi_axis_config, gi_control, gi_each, gi_has_contact, gi_holding,
gi_let_go_contact, gi_ordinal, gi_player_of and gi_validate. A first
surface probe failed with `left: None` and
`right: Some(AxisConfig { dead_zone: 0.0, scale: 1.0 })`.
The Rust axis_config lookup returns only relative and composite
rows. The probe now queries PointerMotion for config and uses a held
stick to check axis and holding. All 47 simulated missing calls then
failed a test. The skip runs exercise the native Rust boundary.
The K test arms and Wasm run the fixed vectors independently.

[observed] The first parser screen exposed missing cases for a bad
prefix, blank lines, the first error and its line number. Traces
244 through 247 cover them. The revised count of completed lines
eliminates the redundant final increment guard. The new sample also
required a bad digit and an invalid verb with four key arguments.
test_gi_player_and_verb pairs both with accepted input. The shared
text tests now cover exact-size output, short split loans, the
surrogate endpoint, the last Unicode scalar and case mappings.
test_gi_tag_loans checks a prefilled high byte and an even invalid
ordinal, detecting a short write and a changed refusal tag.

[observed] The final 2f0700f0 checked C screen ran on the full
8b3e1d2e7 input source and tests. Each of 17 unchanged copies passed.
There were 606 refusals, 24 equivalent substitutions and no timeouts.
Matching all four fields (file, line, old and new expression) against
mutation-survivors.tsv gave no missing entry. Two historical cases
remain in the ledger beyond this sample. This sample does not
establish that every possible mutation is detected.

[observed] The updated repository check ran offline. The combined
npm command printed `ETIMEDOUT` for caps tests, issues and LLP metadata,
`Gate exceeded its 60-second budget.` and `4 check(s) failed in 60.07s.`
The four individual commands from the compiler notes each exited zero.
The budgets check inspected seven categories, the caps suite passed
22/22, issue format passed and ref-check reported 271 LLP documents,
1,673 references across 28,410 files, zero errors and zero unchecked.

[observed] A host restart interrupted the first run after harvesting.
The complete rerun from a clean archive of 8b3e1d2e7 reused the
scratch build directories and finished in 32m55s. The Linux results
are in evidence.json. Both targets proved their portable claims and
postconditions. The native library retained 1,066 residual sites of
2,048. The Wasm replay retained 1,246 of 2,930. All 282 tests passed
on each arm and in Wasm. Every permanent substitution (69) and native
skip (47) failed its check. The generated comparisons passed one
million rounds per entry, including 910,680 malformed byte strings.
The scalar loop covered 1,112,064 Unicode values. All 100,012
quantizations agreed. The original and adapter each passed 88 debug,
43 release and 11 extra checks. The dependent passed 46 with the
timing case ignored. Cargo emitted the existing unused doc comment
warning at physics/core/src/types.rs line 99. The separate standalone
build produced identical joined source. No macOS or new timing run.
