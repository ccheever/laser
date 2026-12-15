# Bytecode port research

## Instruction scan

The named baseline is a 256-instruction mixed body (Number, Str,
Command, Return repeated 64 times). Time 2,000 complete scans per sample
with the same six scalar fields folded into a wrapping checksum. Compare
optimized Rust and release K through its native ABI, alternating order
after warmup. Keep all seven pairs, count the caller's fixed scratch
bytes and record process peak RSS. This measures a synchronous boundary,
including copying the K instruction window and folding it in Rust. It
does not measure whole-plan admission or establish shipping parity.

Vendor files are unchanged. The join selects ce_instruction and its
constants from core-eval. CpInstruction and CpLiteral come from the
frozen schema. Raw u64 payloads avoid float canonicalization. The Rust
harness links exact-core-plan and includes the private source unchanged
to observe instruction counts, order and errors. The test profile sets
external dependency optimization to zero for both reference and overlay
to bound cold build time on the shared machine.

## Domain analysis

The first Lean gate refused cp_bytecode_valid with "function 17 failed
Lean cutpoint check". Binding both endpoints to locals passed. The
branch walker uses a stack of deferred right arms and one bit per
derive and depth. It rescans the byte ranges for decisions instead of
building a vector of decoded steps. This saves a body-sized loan at
the cost of repeated decoding on a deep branch. The limit remains 32.
The caller supplies transient backing. The domain owns publication of
the ordered value prefix and discards the entire branch on failure.
Slot writers retain their already observed prefix.

## Queries and dependency order

The local dependency queue follows exact-core demand/bindings.rs,
whose DependencyOrder has no provider in the merged core K work. It
records one edge per read, in order, and keeps FIFO readiness and join
tracking separate. Resource surface reads use a LIFO walk with derive
bits, two resource flags and an ordered unique UTF-8 result. Host and
runner name classification uses plan/semantics/sources.lsrk unchanged.
The new query ABI returns one body per predicate call batch. Rust
makes the external calls. The fixed command predicates execute in K.

The optimized driver first failed with "panic strategy abort ... incompatible"
and then "could not parse bitcode object file" (LLVM 23 versus Apple 21).
Matching the release profile with -Cpanic=abort and using rustc thin LTO
fixed linking. wait4 records the child peak RSS without the compiler.

## Differential and integration

The initial 151 tests passed on optimized native, forced-check native,
Pilot and wasm32 in Node. They included 137 projected plan cases. The
expanded suite takes the remaining owner fixture through compile_path,
replays the shared hello census bodies at both sizes, and mutates the
optional display and toggle control-flow words as in tests/hello.rs.
It includes paginated cycles, repeated derives at the depth boundary,
signed zero, clipboard aliases and lazy cache results. Plan input rows
precede their expected query results in oracle/vectors.tsv. A status of
one with a nonempty prefix is observable for an open writer.

On the first integrated trial, both trees ran 492 passing tests with
17 ignored and one failed. The unmodified engine/core-plan/tests/census.rs
printed "census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT
before updating the ledger". The expected ledger starts at 81 apps,
the stock and overlay reports at 83. Both files had SHA-256
7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904.
The failure stays in the check.

The native archive imports CpInstruction, CpLiteral and CpClipboardSite
from a scratch sibling copy of the frozen types. The remaining private
fragments use record parameters and mutable loans. The portable source
join is also used for replay and the standalone verifier.

## Timing and memory

The first rotate-XOR checksum cancelled on repeated identical blocks
and produced 2,000. I added a wrapping multiply to both drivers and
repeated all seven pairs. The replacement checksum is
11813730563728756445 for each arm and each pair. baseline.txt holds
the raw nanoseconds after one warmup pair. The median paired K/Rust
ratio is 1.485. Individual medians are 4.711 ms for Rust and 10.408 ms
for K. The process had 1,998,848 bytes peak RSS and K used a 12,304-byte
result loan. The RSS includes both implementations and the harness.
Shared-machine variation was large, with three reversals of the
faster arm. This gives a reproducible workload for later measurement.

## Mutation sample

I ran kmutate on each of the ten implementation files with its default
seed and three mutations per file. CP_TYPES points at the absolute
path of the frozen parent types file so a disposable group can find it.
I used the following command in the lane environment, once per file.

```sh
kmutate "$file" --root . --max 3 --jobs 1 --out "$output" \
  --run 'source "$LANE_ROOT/lane-env.sh" && ./check.sh mutant'
```

The initial replay refused 25 of 30. oracle/kmutate.tsv retains those
observations. The expanded tests refuse the same five surviving edits
individually. oracle/seeds.tsv contains 26 edits and oracle/followup.tsv
contains seven. The sampled and named edits overlap.

| Original survivor | Added observation | Repeat |
|---|---|---|
| dispatch op 21 excluded | Invalid private branch span | followup |
| domains arm comparison always false | Binding copied across two descriptor indices | followup |
| queries past-end cursor succeeds | Cursor one beyond an empty table | followup |
| tables rejects exact capacity | 15 words accepted and 14 refused | seeds |
| orders flips paginated selection | Query-key edge closes a resource cycle | seeds |

The K suite compares 2,474 Rust results. There are 2,256 operations
on 184 plan projections, 146 scan and literal cases, 60 guard calls
and 12 guard flows. The scan generator uses seed 0x5eed, with a
separate exceptional-number set. Empty final fields on plan lines in
oracle/vectors.tsv denote zero-length bytecode. Repeated plan queries
share an input, so test counts differ from result counts.

## Limits and shared assembly

The differential suite samples the crate's fixtures and selected
mutations of those inputs. It does not reconstruct a vector from every
individual Rust test. The unchanged crate tests exercise the runtime
adapter separately. No Rust test file belongs to this group. The
mutation sample gives no exhaustive guarantee for arbitrary corrupt
descriptors, every policy combination or resource exhaustion.
The adapter projects admitted plans per call, so full session timing
will include costs outside this scan baseline. Views and iterators
returned to Rust can be materialized eagerly in a result loan.

The standalone graph uses the base 004 text implementation, core-eval
wire decoder and plan alias and source fragments. The selection in
vendor/selected.lsrk is checked against the original copies on every
run. orders.lsrk supplies the missing exact-core dependency order.
The checked-in ten-group join at 404779dbb reported LSR0102 for
base_read_decimal, base_padded and PLAN_CODE_LAYOUT, followed by
LSR0107 unsupported call target errors. Omitting bytecode left the
same errors. NOTES.md records the successful scratch build and exact
provider list for the lead.

The stock census delta against tests/census.tsv includes new app rows
for frame and web-fixture/routes/appearance. The apple-appearance row
also adds three style findings. The ledger comparison itself belongs
to the test group. Both candidate output files are preserved in the
scratch run by oracle/integration.py.

## Final results

[The main run](evidence.json) records 584 approved and 964 residual
native Lean sites. Standalone verification passed. All 207 K tests
passed across optimized native, forced checks and Pilot. Node ran
207/207 with the wasm32 build (1,037 approved and 998 residual).
All 26 named faults failed tests. [The supplement](mutation-followup.json)
replayed those tests plus four private checks on all three builds
and wasm32 (211/211, 1,096 approved and 998 residual for wasm32).
All seven supplementary edits failed tests. The supplement ran as
a separate invocation during the main run and is part of the default
check for subsequent runs.

Both final integration runs report 457 passed and one failed for
exact-core-plan and 35 passed with 17 ignored for exact-core-cost.
The test names and outcomes agree, as do the full census files.
Cargo exited 101 on each tree. The group check exited 1. The census
failure blocks rung 3. The 1,209 source lines are at rung 2.
