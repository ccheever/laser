# Independent audit of 03cc742837, round 2

The reviewer reran the previous port on macOS arm64 with compiler
3214567e. The 102 FX verdicts, 27 dependent tests, Lean totals, all
vector hashes and 40 replay groups matched the Linux run. The review
confirmed the complete rows and F1 through F5. It found two gaps in
the checks and flagged older vendor copies. The changes below were
tested locally on Linux x86-64. The macOS run predates these fixes.

## R2-1. Generation seed when ID and tick share a bit

The implementation already agrees with Rust. The old vectors missed
a distinction between XOR and OR. In oracle/seeds.rs, unmodified Rust
now supplies 588 answers for seven IDs, seven ticks, three seed choices
and four owners. oracle/probe_seed.lsrk compares the complete words in
oracle/vectors/seed.bin. Both overlapping and disjoint bits, high ticks,
explicit seed zero, entity owners and instance keys are represented.

For ID 1, tick 1, no explicit seed and entity (0,0), Rust and K return
zero. Replacing XOR by OR produced 0x58f54975. The isolated test passed
on the original and failed on the mutant in all three laser test arms.
A separate native run found the same 116 differences in 588 cases as
the reviewer. oracle/mutations.tsv also exercises the wrong tick half,
swapped owner words and an inverted explicit-seed guard on Wasm.

## R2-2. Rust answers in the runtime adapter

oracle/entrypoints.py enumerates the installed adapter's runtime
methods, trait implementations, history clones and private frame
validator. It checks them against the probes in oracle/routes.rs and
the set of called scalar and owner bindings. The original Rust crate
and the adapter compile against the same Cargo artifacts. The probe
inputs and observable results are shared. Borrowed views are observed
through their producer and public accessor together.

The check arms native entry counters after setup. It requires the
expected native call and equality with unmodified Rust. A second run
changes one binding's answer after its native call. The public result
must then change or the call must be refused. This checks 105
dependencies across 92 entries. For each entry the check also links
an executable that calls the adapter, discards the observation and
returns the original Rust answer. It must fail the dependency test.
The command must build and emit the expected rejection marker.
The unchecked-only deadline binding has its own probe in overflow.rs.

The check also applies the two specific substitutions inside separate
copies of the adapter. A1 copies Rust's admit including its unstable
sort and budgets. A2 uses the body of Rust's regions_valid with the
receiver renamed to row.definition. Both produce the correct answer
and zero calls to the expected native entries. Both fail the same
native call check. These copies live only under the work directory.
The earlier 180 motion readings and whole-suite neutral control remain.

## R2-3. Vendor provenance

The data files now match game/data directly. The join selects the
unchanged gd_utf8 and gd_fnv functions from those files. The shader
expander matches game/math/shaders/expand.lsrk. The refreshed base
text file already matched the newest snapshot, 007, despite the old
003 inventory entry. The default check verifies every vendored source
against its producer and records the hashes. No old snapshot number
is hard-coded in that comparison. The generated definitions and the
five shader texts still match their references byte for byte.

## Final run

All 92 individual Rust-answer builds were rejected. The full archive
passed 42 groups on each of four targets, rejected 136 targeted edits
and passed 102 FX tests on each implementation and 27 dependent tests.
The separate neutral-binding run failed 82 of 102 as required. See
evidence.json under rung3.entry_controls, rung3.audit_substitutions,
rung3.overflow_modes and rung3.bypass.

## Additional checks

* The new history sweep exposed two missing probes. test_fx_markers
  rejects both deleting the predecessor guard and changing OR to AND
  in unchanged-sample handling. It checks older, equal and newer ticks,
  break flags and exact work counters. The two equivalent history
  edits were reconstructed and rerun. The fresh look sweep rejected
  all 40 edits. The other 13 reports retain their original pins in
  oracle/sweeps/PINS, with input hashes for each tested tree.
* The pinned workspace checks overflow even in release. overflow.rs
  also compiles the original and the adapter with the two settings
  reversed independently of debug assertions. Checked addition panics
  for a saturated lifetime. Unchecked addition returns the last tick,
  including Some(Tick(0)). The payload and next sample are compared
  after catching the panic.
* No file changed rung. K owns the installed row and packet arenas
  and generation deadlines. The open frame resolver can capture user
  state. The remaining partial rows need const-callable K bindings.
  Stable Rust still reports E0015 for fx_effect, fx_emit and fx_compact.

# Previous review of 3b5476346

The review of 3b5476346 found six gaps. It reproduced the native
results and found no differing answer. The checks for that audit used compiler
9d7587d8 with the same pinned Rust 1.100.1 oracle. The three partial
rows remain partial. The stable const-call limitation reproduced on
this compiler.

## G1. Wasm and file sweeps

The clean Linux archive at 721d518a2 had wasm-ld 18.1.3. With RUST_TREE
unset, ./check.sh reading ran the shader expander and both example
targets. Native and Wasm returned 89cfa4cc9ce34682. The full check
compared the four frame results with Rust. All 40 groups passed on
optimized native, ASan/UBSan, Pilot and freestanding Wasm. The linker
is documented in README.md. A missing linker stops the build.
All 129 targeted Wasm mutations returned false. The archive passed
102 original and 102 K-backed FX tests and 27 dependent tests.
The separate neutral-binding run failed 81 of 102 as expected.
Every archived crate file retained its hash and modification time.

The reports at 2f69f66d7 covered all 14 implementation files,
including types.lsrk with no eligible edit. All 14 controls passed.
Of 520 mutations, 509 failed without timing out and two hit the inner
20-second test timeout. I reproduced both hangs separately at
admission.lsrk line 46 and owner.lsrk line 18. No outer kmutate
timeout occurred. The nine remaining edits reproduced in the recheck.
mutation-survivors.tsv explains each by file, line and column.

## G2. Sort edits accepted by laser test

oracle/vectors.rs runs Rust admit at a slot budget of 25, using a
distinct ring cost as the original position. The new sort_edges.bin
contains ten records. test_fx_sort_edges checks the count and every
index, including those after the first refusal. I ran laser test
separately on each of the three edits against the joined module.
The control passed 40 groups. Each edit passed 39 and failed this
group on all three arms. oracle/mutations.tsv also seeds the edits
for the Wasm run.

| Edit | Inputs | Original Rust answer |
|---|---|---|
| M9, insertion cutoff 32 to 31 | Reverse mod 6, lengths 31, 32, 33 | At 32 the index at position 6 is 0 |
| M10, depth increment 2 to 1 | Reverse mod 6, lengths 216, 217, 218 | At 217 the index at position 89 is 106 |
| M11, suppress the equal partition | One smaller middle key at lengths 34, 35, 36 and all equal at 35 | At 35 the one-smaller list admits 4 and the all-equal control admits 6 |

## G3. Frame validation in constants

coverage.csv now distinguishes native span validation, requests and
completions from generated Rust fx_run_valid and fx_frame_valid in
Constants::new and Named::checked. The constant translator follows
calls from the Rust adapter. Its output no longer contains fx_region
or fx_regions. K calls fx_region from fx_request. The adapter calls
fx_regions directly and supplies each resolved frame at K’s request.

## G4. Vendor provenance

The three data files match the complete files at game/data revision
ede7efbc8fc1d0a9eb7586fef93d7287c5e04a85. I checked each with git
show and cmp. This is the snapshot game/math vendors for the shader
expander. vendor/data/SNAPSHOT now records that revision. The asset
file was the full 99709b1ee revision and has been refreshed to the
full f426f6ccb revision. FX uses the opaque handle only. The build
requires byte equality with the math dependency snapshot and the
integrated asset file and records their hashes. Base text matches
snapshots 005 and 006. The check requires the newest one, currently
006. The old 003 entry in STALE-BASE.tsv is historical.

## G5. Adapter returning the Rust answer

oracle/integrate.py links a scratch native object with a counter on
laser_fx_motion. oracle/attribution.rs calls the public adapter. The
control matched all 180 records and entered K 180 times. In the
second build only the motion wrapper delegates to a copy of the
unmodified Rust definition. It still matched all 180 answers but
entered K zero times and failed the count assertion. The harness
requires the matching output and a failing exit. It restores the
adapter, link script and example directory before the separate
neutral-binding run.

## G6. A monotone constant reading

The original regression stays unchanged. test_fx_motion_switches
checks all 136 switch readings in motion.bin against their Rust
bits. Each of the eight 17-reading sweeps must be nondecreasing and
end strictly above its first value. Returning zero from fx_motion
failed this group and four others in laser test. The targeted
mutation checks this group directly on Wasm.

# Earlier review of f871cbfb9

The review of f871cbfb9 refuted the original complete-coverage claim.
I reproduced the four output differences with oracle/audit.rs and
the original native object before changing the K. The assertion failed
with 41 wrong mappings, a four-byte decimal output, a zero-byte wide
shader and four admitted rows. The expected values were zero wrong
mappings, rejection of the decimal, 16,385 bytes and three rows.

## F1. Runtime ownership and const declarations

* Dynamic Table::build_with now calls abi::fx_materialize. The two
  entry points share only the decoding of a validated word array into
  a Compiled view. The constant path still calls ct::fx_materialize.
* Emit and Trail::of now call the generated native bindings. The
  constant translator skips their K functions. Bypassing the native
  bindings must fail law6_only_the_current_and_one_earlier_generation_survive
  in tests/restore.rs. The check compares the test names with the
  reference before it accepts the bypass run.
* Three source rows remain **partial**. In effect.rs, generated Rust
  expressions implement Effect and TrailEffect builders, Constants::new
  and Named::checked, including calls made at runtime. The unmodified
  constant corpus requires these signatures. Compiled::reach and
  Compiled::payload use native K but lack their Rust const qualifiers.
  In look.rs the 16 public Emit and Trail::of builders are runtime-only.
  In minify.rs the public const compact and text still execute generated
  Rust expressions. game/2d builds its particle shader in a constant
  using both functions. The standalone inclusion and runtime_text call
  native K. The public module has only rung 2 credit.
* Stable Rust 1.100.1 rejects a native binding in a constant with E0015
  and rejects const_eval_select with E0658. The lane BLOCKERS.md and
  repro directory record the compiler diagnostics and minimal cases.
  The check uses the pinned stable compiler throughout.

## F2. Admission ties and cost

admission.lsrk now permutes indices with the pinned Rust Candidate
sort's pivot sampling, cyclic partition and equal-key handling. It
recognizes ordered and strictly descending input. Small partitions
use insertion sort, and a depth limit of twice floor(log2(n)) switches
to heapsort. All work stacks are bounded by the bit width of the row
count. The worst case is O(n log n) key comparisons. The relative
order of tied keys depends on the Rust toolchain, so the differential
must be rerun on each pin.

* oracle/wide.rs generates the auditor's 60 rows. The replay compares
  every cost and admission bit with ties.bin. The first ten costs are
  10, 6, 2, 8, 4, 10, 6, 2, 8, 4. A budget of 25 admits three.
* oracle/sort.rs compares all indices and accepted counts with the
  unmodified Rust admit on 2,680 seeded lists through 65,537 rows.
  A distinct ring cost identifies each original row without changing
  its sort key. The portable probes also exercise the depth fallback,
  pivot sampling, equal-prefix partition and both ordered paths.
* The reversed workloads in ./check.sh bench time 1,000, 5,000 and
  10,000 candidates with input construction outside the timer. Each
  pair checks the full sorted owner list and acceptance mask.

## F3. Shared text and shader parsing

vendor/base/text.lsrk is unchanged from snapshot 006. oracle/run.py
prints the matching snapshots for each vendored base file and requires
the newest. This file matches both 005 and 006. oracle/audit.rs checks
both case conversions for all 1,112,064 Unicode scalars against pinned
Rust, including U+0277, U+027C, U+A7DD and U+1DF40. All 2,224,128
results now agree. vendor/math/shader_fns.lsrk matches the integrated
game/math file. The native audit and portable shader limit probe both
require a zero result on the leading decimal 1.0f32.

## F4. Accepted mutations

oracle/mutations.tsv now includes all three missed edits. The unmodified
Rust oracle emits the new cases and the K replay compares their answers.
The additional fx_limits example in the disposable adapter workspace
also checks the public API. The three edited K copies all returned
false on Wasm when run against the new vectors.

| Edit | Input | Required result |
|---|---|---|
| M4, omit the third shape coordinate | Box with NaN in z | FX07, shape, use a finite value |
| M5, add 0.25 during rounding | Density 0.00001 | Density word 1 |
| M7, omit the third gravity coordinate | Gravity with NaN in z | FX07, gravity, use a finite value |

The content cases cover each axis alone and both errors together.
rounding.bin covers both sides of the half-step and rounding up to
65,536. The independent file sweeps and the targeted Wasm edits have
separate reports in oracle/sweeps and evidence.json.

## F5. Shader limits, invalid UTF-8 and runtime bypass

The shader streams typed tokens directly into caller storage. The
local shader keeps up to twelve identifier bytes for abbreviation.
Longer identifiers stream verbatim. The Wasm emitter sizes its memory
from the actual inputs. The portable checks cover exact and short
destinations, bad input, long identifiers and the former 16 KiB limit.
The native audit also compares a local shader with 8,192 repeated
expressions against Rust compaction and refuses a one-byte-short buffer.

oracle/generated_text.rs retains a million valid compact calls and a
million prefix checks. It adds 50,000 malformed compact inputs covering
surrogates, overlong sequences, truncations, stray continuations and
out-of-range scalars. Each must fail UTF-8 validation in Rust, return
the K invalid-input sentinel and leave the destination untouched.
The negative control now runs every FX test, including ignored tests
and doctests. A compilation failure, a missing verdict or a passing
emitter history test fails the control.

## Historical file mutation results

All 14 implementation files passed their unchanged controls. types.lsrk
contained no eligible sites. The other 13 each received 40 seed-1 edits.
Of the first 499 refusals, two were timeouts inside the test command.
The mutant at admission.lsrk line 46 never fills the first pivot slot
and the mutant at owner.lsrk line 18 never finishes emptying the arena.
The outer kmutate process reported no timeouts.

All 21 initial survivors were reconstructed and retested. The new
private-state probes caught seven more admission edits and five shader
edits. The final accounting is 509 non-timeout refusals, two hangs
and nine edits with identical outputs. mutation-survivors.tsv records
each identical result by file, line and column, including the reverse
shortcut whose removal can cost more comparisons. The original reports
are in the history at 98c0bbea3. See research.md and oracle/sweeps/PINS for the subsequent per-file runs.
