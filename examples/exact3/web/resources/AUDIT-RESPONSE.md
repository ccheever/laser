# Independent audit response

The two source files remain partial. The only claimed integration row is
bar.rs. The review found no wrong result on its inputs.

## 1. Previously uncalled exports

The tests in oracle/coverage.lsrk call all eight. The scope test covers
all 64 combinations of development, transaction, dataset, flat, instance
and qualification bits and checks the preserved fields. The slot test
distinguishes both orders, truncation and invalid cold values. The skip
test checks 32 combinations plus each and pane predicates. The finish
test checks insertion order, a short header, short output and the exact
number-row diagnostic. Mutations m6, m7 and m8 each fail their own test.

## 2. Trailing bytes

Seven empty region arguments take 28 bytes. The framing test tries 27,
28, 29 and 32 bytes plus a malformed last length. A stray byte is also
rejected by the expression printer. A complete eighth argument is what
distinguishes the region guard and refuses m4.

## 3. Plan provenance

The normal check deletes the scratch output and runs the locked offline
Cargo test web_resources_harvest against the pinned library with a
private reference module. It compares all 80 records with plans.tsv.
The previous separate rustc extraction is obsolete. The K-only replay
uses the committed vectors without an Exact3 tree.

## 4. Publication and stock controls

The normal check runs the original and overlay bar tests. Successful
returns through the generated ABI record the current test name. The
gate requires every discovered name, no unobserved case and zero
failures. The same gate must reject stock Rust even when all tests pass.
This checks entry into K per test. It cannot establish the origin of
every intermediate result.

The extended integration command compares totals, status, names and
failure names with the original package. Missing results and compile
errors fail the stage. The private seam test must pass on the overlay.
Matching nonempty failure sets cannot earn rung 3. Results from the
old standalone integration run are historical.

## 5. Independent faults and sweeps

For the original 17 edits and the four missed non-equivalent audit
edits, the harness runs just the paired test on a clean program and
then on exactly one mutation. Pilot must identify the expected failed
test. A compiler error cannot satisfy this assertion. The sort edit now
reverses the ordinal tie break. Reviewer m5 is equivalent because a
zero-extended u32 fits in nonnegative i64. The other five reviewer
mutations already failed replay.

Each implementation has a seeded kmutate run. The fast command loads
the mutated copy in Pilot and runs focused cases. The fallback uses the
common vectors and the file's boundary cases. Both must pass on the
unchanged copy. The normal replay requires native O3, sanitizers and
Pilot. The receipts in oracle/mutations/pins.json fingerprint the source,
expanded tests and vectors, compiler pin, staged dependencies, harness
and result tables. The independent CSS prefix uses prefix.json alongside the nine main receipts. See mutation-survivors.tsv for equivalent edits.

## 6. Ordering, failure and large fields

The K arena holds a permutation. Heap keys use position and original
ordinal, giving stable results with O(n log n) worst-case comparisons
and O(n) scratch. A failed push returns -5. Only -1 requests more
output. The adapter uses fallible reserve and caps growth at the ABI
limit. The heap test checks descending groups of equal positions and a
one-element arena. The Rust generator checks immediate propagation of -5.

The quote path carries dash state across UTF-8 pieces. The each path
carries the occurrence bit and unconsumed suffix across windows. For
large copied fields, K prints references to borrowed tails in the
required order. A bounded prefix preserves child and script header
tests. The checks force these paths using small windows, multibyte text,
literal handle syntax, request quoting, fragments and script assembly.
No test allocates 4 GiB. Contiguous plan tables, index counts and
some sibling interfaces still have u32 limits.

## Other checks and limits

The seeded native generator compares one million cases each for quoting,
substitution, hook replacement including refusal messages, the four
runtime patch phases and first matching fetch index or absence. Small
windows exercise chunk boundaries. The walk and pane comparisons retain
skip and replacement controls.

Recursive view orchestration, census updates, expression lowering,
finite-value iteration, caches, sibling inputs and host storage remain
in Rust. See coverage.csv and NOTES.md for the remaining interfaces.

## Published style storage

The new style/prefix.lsrk passes two local arenas to the lead's
web_style_add_static and web_style_static_count, then serializes the
prefix for the existing Site::binding callback. The three quoted CSS
sources retain declaration order. All eight presence patterns, a short
destination, an absent count slot and failed arena pushes are tested.
The module is included in order for the shared join and verified and
built separately in isolation. The binding callback and the rest of the
Parts fields still belong to Rust.
