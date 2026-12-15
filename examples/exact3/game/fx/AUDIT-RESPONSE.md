# Response to the independent game/fx audit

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

## File mutation results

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
shortcut whose removal can cost more comparisons. The reports in
oracle/sweeps and oracle/rechecked.tsv preserve the two stages.
