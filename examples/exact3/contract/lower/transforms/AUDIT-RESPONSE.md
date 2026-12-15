# Contract lowering transforms audit response

The independent review reproduced the five rung 3 rows. It reported no
wrong answer in the unmodified implementation. The three replay escapes
M5, M11 and M12 are now required failures in `oracle/faults.py`.

## F1 and addendum · Style rows and module attributes

The Rust harvest walks the full `STYLE_NAMES` slice, including
`::placeholder color`, and additional names from the tag, SVG and
native sources. It compares leftover decisions and refusal text on
`a-b`. The table contains 819 attribute cases across all tags.
The new `styles` vector also classifies all 256 style bits from
`StyleId::ALL`, including bits unreachable as individual attributes.
Production and replay both use `cl_tx_style`.

M11 changes bit 233 to 232. Rust accepts `-exact-hit-slop` on `a-b`
and refuses `font-feature-settings` as a text row. Before the
refactor both inputs failed on the mutant in Pilot, optimized native
and sanitized native. The regular check now requires both batches
to distinguish M11, independent of the stock suite. The same style
vector also catches the historical removal of bit 202.

## F2 · Generated comparisons

The million count applies to nine named comparisons per iteration.
They are module admission, fits, receives, names_case, string literal
prop_step, command JSON, vertical overflow, stack loop and route arm.
The counter advances after the comparisons. The evidence records the
entry names and count under `rung3.supplementary.generated`.

`oracle/generated_trees.rs` adds a separate seeded comparison of 8,192
trees per family. It compares complete syntax including generated
attributes and all diagnostics in order against the original modules.
Of these trees, 5,036 accessibility, 4,838 chrome and 3,072 swipe
inputs produced diagnostics. The original code is installed in test-only
modules after the linked stock suites. The remaining exports rely on
fixed cases and linked tests. All 54 exports have individual runtime
bypass checks.

## F3 · Private tables

Module admission calls the shared `cl_tags_tag` for builtins.
`oracle/mirrors.py` compares the checked-in word lists with the
pinned SVG owner and length sets (94 names), control props (23) and
Plan runner and account sources (15). A missing or extra key fails
the Rust harvest. The linked test passes each host name and two
near misses through token retention. Building K needs no Rust files.
The eight vendored base files match the newest published snapshot 006.

## F4 · Other replay escapes

M5 moves text bit 87 to 88. The full style vector distinguishes
the two even though the audit found no standalone attribute exposing
the change. M12 moves the handle prefix threshold from 7 to 8. The
new type pairs compare `handle`, `handle<` and `handle<x` for Number
and String in both directions. The original mutant failed the new
bare-prefix case on all three engines before the refactor.

## F5 · Compiler provenance

`check.sh` reads the compiler pin from K_PIN and hashes the executable
selected by LASER before and after the full run. The committed
`evidence.json` is from the update 4 run at `9d7587d8`. A compiler
commit identifies the sources. The SHA-256 identifies the local
executable and can differ across builds at the same commit.

## F6 · Adapter refusals

The native tag descriptor, swipe literals, swipe warnings and
accessibility messages now start with an eight-byte loan and retry
capacity refusals. The adapter checks opcode ranges before retrying.
`test_cl_transforms_buffers_0` checks the former capacities, exact
lengths and one-byte deficits for every valid code. The ordinary
refusal paths still compare ids and text or full diagnostics. An
unexpected ABI trap fails the test. The tests do not establish that
a tree of arbitrary depth fits a Rust thread stack or that a byte
pool beyond the 32-bit ABI can be represented.

## F7 · Shared slice comparisons

`test_cl_transforms_needles_0` exercises the shared lookup and both
attribute validation predicates with equal-length matches and
mismatches. These run on the three test arms and Wasm. No edits to
the lead's tag files were needed.

## F8 · Adapter boundaries

The coverage rows name BTreeMap iteration order, Ty display text for
diagnostics and the conversion of K-supplied numeric and boolean
literal bytes to Rust values. These operations publish or project
values across the test interface. K selects the literals, orders
binding actions, parses command JSON and decides every refusal.
The five implementation files remain complete at rung 3.

## F9 · Repository gate and cost

The full command runs `npm run check` in a Git checkout. The lead also
runs the group in a staged source subset without repository metadata.
The evidence names the unavailable gate in that case. The test profile
defaults to no debug symbols and keeps assertions enabled. Use
`./check.sh replay` for the three test arms or `./check.sh k` for the
Rust-free library, replay, seeded faults and Wasm. Neither substitutes
for the full check. The audit measured 21m44s from an empty target.
The follow-up used a clean local clone with cached Cargo dependencies,
so it does not establish a new cold-build time.

## Additional mutation sample

Run `KMUTATE_SEED=19 ./oracle/mutations.sh` with the compiler and
target variables set. The driver joins each copy with the shared
declarations and tests the committed vectors in Wasm. The initial
sample refused 20 of 24 edits. The four survivors in
`oracle/faults/seed19` received these regressions.

* A duplicate JSON tag whose first decoding exceeds the loan must
  refuse even if the second fits. The test lends two bytes then three.
* A publication test checks every syntax token at exact capacity and
  one byte short, including both right-hand accessibility variable
  operations and the chrome member name between display and id.
* The same route arm occurs inside a stack loop, at root and following
  a closed loop. Only the first may receive chrome edits.

All four edits are also in the regular three-arm fault suite. Two
older equivalent cursor checks remain documented in
`mutation-survivors.tsv`.

The [repeat](oracle/faults/seed19/final) refused 24 of 24 with no
timeouts. The file, line, original expression, replacement and
source line matched the first sample in all 24 cases. This is a
sample of each of the six production files.

## Verification

The full Linux run in a clean clone of a1bb9bd73 with cached Cargo
dependencies took about nine minutes. It left all 45,398 file hashes
unchanged outside .git. The [evidence](evidence.json) records 1,304
vectors, 141 replay groups on every engine, 74 seeded fault refusals,
205 lowering tests, 177 origin tests and five supplemental tests.
Three lowering tests and two origin tests were ignored. The K-only
run and full check used identical joined, type, replay, fault and Wasm
sources. The executable SHA-256 was independently verified against
the report. No macOS run was performed.
