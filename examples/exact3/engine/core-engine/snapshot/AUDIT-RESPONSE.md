# Snapshot audit response

## Round two at 31a620780c

The reviewer found five undetected faults in four areas of the index
replay. The production K matched the reviewer on every input. The changes
are to evidence, test coverage and the adapter. The index row stays
complete at rung 2. The earlier reading of harness and helpers stands.
The round-two reviewer only replayed helpers and one harness mutant.

| Finding | New check | Effect of the reviewer's change |
| --- | --- | --- |
| F1, A3 | `audit_vectors` in oracle/harvest.rs passes 16, 17, 18 and 40 roots through Rust PlanIndex::new. The K replay checks the full permutation and directory. `tied_roots` compares 204 bucket orders with the Rust index, in addition to the descending 200,000-root stress. | Omitting a last single child fails `test_ce_snapshot_index_142`. The 18-row prefix must be 16, 17, 13. The 40-row suffix must be 33, 35, 37, 39. |
| F2, A9 | The harvested lookups include [5,7]/7, [3]/3 and [5,7,9]/9, with answers 2, 1 and 3, plus duplicates, collisions and a miss. The K test also supplies a malformed link one past the end. | Rejecting the last valid handle fails `test_ce_snapshot_lookup_bad_link`. The generated comparison now probes the K table against Rust try_pk_lookup. The static blog comparison visits the final article. |
| F3, A10 | `test_ce_snapshot_wide_directory` distinguishes an admitted size with short output buffers (1) from impossible sizes (2), covering both terms and the sum. A second test checks a partial row, invalid parent and the largest biasable Each identifier. | Narrowing the directory arithmetic fails on 4,294,967,294 nodes. No giant allocation is needed. |
| F4, A7 | Rust detect_pk_find rejects the 21-byte predicate with no key between Field and Eq. The adjacent one-byte-key case succeeds. | Changing the guard to accept the empty span fails `test_ce_snapshot_find_150`. |
| F4, A8 | Rust PlanIndex::steps supplies the complete diagnostics for a bad byte at 9, 10, 11, 99, 100, 101, 999, 1,000 and 1,001. The replay has room for the valid prefix before the bad byte. | Skipping the leading decimal digit fails `test_ce_snapshot_uncached_152` at 10. |

The first replay used the reported examples while Cargo built. A fresh
harvest then matched the entire 160-row vector file byte for byte. The
lookups compare one million probes on 125,000 lists. An extra field
distinguishes records with duplicate names. The run found 105,311
last-record hits, 556,561 misses and 71,992 disabled lookups. The
generated malformed-derive case catches a Rust panic and checks K
status 2. The adapter asserts success before publishing the index.
These different low-level failure representations are explicit.

The eight parts passed 229 tests on each of optimized native,
ASan/UBSan, Pilot and Wasm. The 69 targeted faults include all
five listed above and the eight whole-part skips. The native64 and
wasm32 joins each had 1,312 approved and 764 residual checks. The
same K built in an isolated checkout without a Rust source tree.

### Controls and provenance

`oracle/entries.py` reads the actual K export and owner method signatures.
It adds a selector to the test callers in scratch. With selector zero
every replay must pass. A fresh Wasm instance then returns immediately
from one entry at a time. The test records the first failing witness
for each omission. The initial false substitution for dark() was
indistinguishable because both pinned constructors publish false. That
control substitutes true. The check retains the whole-part bypass and
runs each targeted fault through the Wasm replay first. A compilation
error cannot serve as a witness. The native adapter has separate stock
comparisons with injected faults. These checks establish the K boundary
at rung 2. They do not establish that every Rust callback has gone away.

The changed replays were swept with `SNAPSHOT_MUTATION_JOBS=2 ./check.sh
mutate index code` using kmutate --fast and at most 40 changes per
file. Index refused 37, code refused 40, and none timed out. All three
survivors change the crossover between two implementations of the same
stable order. Their cost can differ. See [the survivor explanations](mutation-survivors.tsv).

[The manifest](oracle/mutation-inputs.json) records the K, joined program,
expanded test inputs, vendor files, runner, compiler and transcript
hashes. The check verifies those inputs for the new runs. For unchanged
files it verifies source, test, vendor and outcome hashes and keeps their
older builds separate. The mount run was on Update 7. The five other
historical samples predate the Update 6 comparison. Their Update 5
attribution is inferred from the run notes and commit order because the
old TSV omitted the compiler. They do not count as new samples on
Update 7. The combined transcript contains 315 refusals out of 320.

### Runtime comparisons

The native comparison now includes the final blog article, URLs for
present and absent visits and a 35-row list with a 32-row cold window.
It matched Rust on 1,637 checks and caught seven omissions and wrong
answers. An additional control reads all 15 compare_k! method names
and their required K symbols. A scratch copy of the generated Rust
bindings records each successful return at the ABI boundary. The
driver bypasses one method at a time by substituting the correct Rust
answer. All 15 bypasses failed because the required return was absent.
The stock StyleTree and route launcher remain external dependencies.
No rung 3 claim follows from the monitored subset.

The visit and predecessor selections now call K in the live adapter.
Geometric output loans saturate at the ABI maximum. The adapter test
covers requests on either side of the doubling boundary without giant
allocations. The stock comparison keeps all suite exits and accepts a
shared fixture failure only with matching diagnostics. It compares the
other failures by name, count and error, preserving the full-suite
status separately from the comparison.

### Remaining dependencies after the merge at 2eb275736a

The snapshot input hashes are unchanged. The style provider now
exports ordered recording of explicit reads. The isolated three-arm
test passed. The combined typed conversion still runs in Rust and
cannot supply the K recorder with those reads. The standard style
export failed its storage ledger assertion. [Research notes](research.md)
separate that failure from the module diagnostic. Core-eval request
169 still needs a live route table. Both partial rows remain partial.

### Final run with compiler 3214567e and integration 6af607bf61

The [evidence](evidence.json) records a successful comparison with
stock and a failed engine suite. The dependent passed all seven tests.
The engine library passed 94 with four ignored, including passes for
both snapshot tests. The full gate and stock contract each failed to
compile the same Links initializer missing clipboard. The remaining
19 engine targets had 156 passes, two ignored and four failures.
Stock oracle had ten passes and the same four failures because Lake
could not be started. Rung 3 remains unclaimed. The final merged
inputs match the K, vector, Rust source and mutation hashes.

## Round one archive

The reviewer found six surviving changes and three expensive input
shapes. The original implementation agreed on the reviewed answers.
The default check reproduces each change individually and requires a
failing K test. It compares stock Rust vectors with native, sanitizer,
Pilot and Wasm results. The independent generated comparisons use the
release native ABI.

| Finding | Change | Regression check |
| --- | --- | --- |
| F1, decimal lengths | Added lengths 9, 10, 16 and 20, signed and padded decimal, short and long payloads, UTF-8 splits and overflow. | The stock result for `:10:s:abcdefgh` contains the quoted key. The radix-16 change must fail. |
| F2, final arm | Added an unsorted final arm with two equal orders, another bucket and an empty arm. | `test_ce_snapshot_last_arm_and_each` requires the full permutation. Removing the final bucket fails. |
| F3, cache identity | Added stock programs sharing offset zero with lengths 1, 2 and 4, then repeated in reverse order. | `test_ce_snapshot_length_collision` also puts lengths 1 and 5 in the same probe sequence. Dropping length must fail even in the hashed directory. |
| F4, handler and operands | Recover the dispatch tag and roster from the Rust step PC. Compare the Rust function pointer with the selected handler before storing the dispatch word. Record PC and both halves of the operand. | The find, uncached and cached replays check both 64-bit words per step. Changing the synthetic Return to Pop fails. Inputs include Call and a number with nonzero upper bits. |
| F5, competing Each regions | Added a carrier and two eligible regions under one parent. The first eligible region sorts after the second. | `test_ce_snapshot_last_arm_and_each` requires the first in plan order. Both unconditional replacement and never recording a region fail. |
| F6, exhausted counter | Begin and acknowledge attempt 4294967294. At 4294967295 refuse a due request without changing the last operation, and finish normally for a future deadline. | `test_ce_snapshot_attempt_limit` fails when the exhaustion guard is removed. |
| F7, growth | Sort buckets above 16 entries by heap with original row position breaking ties. Walk the derive graph with saved continuation PCs. Hash program slices and keep dense step handles. | `oracle/generated.rs::stress` checks all 200,000 descending children, a 20,000-link chain and cycle, 50,000 unique inserts and the reverse lookups. Timings are measured on each run. |

### Other controls

* The default check builds a version of each part in which every ABI
  entry returns immediately. The replay must fail. At rung 2 the
  replay calls K directly. This control makes no claim about every
  path through the partial integrated engine.
* The deterministic generator calls the pinned Rust helpers, bytecode
  lowerer and private index readers. It exercises both row-key calls,
  uncached and cached lowering, constant analysis, find detection,
  program indexing, viewport recognition and construction, and
  resource selection. It checks a million inputs per entry point.
  Invalid Rust strings are handled at UTF-8 admission. The resource
  inputs include invalid wire bytes, control characters, option depth,
  records and lists. The step comparison includes error text.
* The comparison driver grows the row-key output on capacity status.
  The first driver version used a fixed estimate and hit that status
  on the subnormal number 5e-324. The existing adapter already retried.
* The vendored text and JSON files match base snapshot 006. The check
  compares both against the newest snapshot. The generator and
  adapter take their paths from the environment. The K build needs
  no Rust source. The replay checks argument counts explicitly for
  Python 3.9 compatibility.
* The parent ledger no longer duplicates these five rows. Builder and
  the main module remain partial. The adapter now calls K to resolve
  the nearest component slot, committed slots, local overlays and
  root overrides. K now selects the derive cache and fallback program,
  and lowers programs for foreign plans too. Rust still performs expression evaluation, route
  launch, initializers, property conversion and tree updates.

### Results on compiler 335a4d45

All 140 stock vectors and 53 private tests passed in the final replays.
All 193 ran through native, sanitizer, Pilot and Wasm, including the
13 index cases and 66 bytecode cases. The replays
rejected all 51 targeted changes, including the six independent audit
faults and the seven skip controls.

The sampled campaign tried 40 changes in each implementation. In the
first pass five index mutations and seven code mutations survived.
New tests distinguish the parent and arm bounds, the offset sentinel,
exact key-step space, a short program result, an empty pair directory,
an empty symbol table, the last symbol, malformed span counts and the
capacity diagnostic. The final campaign refused 276 of 280 changes
with no timeouts. The four rows in [mutation-survivors.tsv](mutation-survivors.tsv)
describe one redundant key-length check and three changes to the
sorting crossover that preserve the output permutation. Forcing
insertion sort would lose the performance improvement. The large
descending input is measured separately from correctness.
The [transcript](oracle/mutation-results.tsv) records every sampled
fault. The copied implementations used Lean-checked Wasm replay of
the same test bodies.

The generated readers accepted 636,097 addresses and 541,214 serialized
values. Lowering succeeded 386,369 times and find detection succeeded
171,652 times. All other cases matched the reference refusals. In the
full run sorting, chain analysis and unique insertion took 18,050,
165 and 1,528 microseconds respectively. These timings vary with load.

### Integrated checks

The dependent passed all seven tests. The engine library passed 94
tests with four ignored, including successful runs of both assigned
snapshot tests. The unfiltered gate still exits nonzero. The stock and
adapted contract builds both report E0063 for the missing clipboard
field in the pinned core-link fixture. The supplemental targets passed
156 tests and ignored two. The same four cases failed in the stock
oracle and the adapted run because Lake was unavailable. The commands
and diagnostics are recorded in [evidence.json](evidence.json).
The files remain at rung 2.
