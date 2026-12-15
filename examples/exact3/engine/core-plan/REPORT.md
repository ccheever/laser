# exact-core-plan lead

The port remains partial. The pin is Exact3 fa6a2bcc with Rust 1.100.1
and compiler 378c10b8. The shared interface stays frozen at 90 records,
473 public integer fields and 910 inventory entries. Two native consumers
used every field. The native import test passed 1/1 with all 181 Lean
sites certified. Native owners, mutable arena loans, non-scalar calls
and wasm32 still require standalone joins. See BLOCKERS.md for probes.

## Coverage

All 115 paths remain in their original groups. The lead owns index
and session, 1,332 and 698 production K lines respectively. All twenty
other groups can start from the published interfaces and linked slices.
Eight collaborator directories have landed through 57ddbe47c. Four
notes answered, no shared layout changes. All 332 vendored K files
match upstream.

| Highest rung | Files | Physical Rust lines | Status |
|---|---:|---:|---|
| 0 | 91 | 44,073 | 90 untouched including 42 tests, one partial |
| 1 | 6 | 3,453 | One complete, five partial |
| 2 | 18 | 9,872 | Four complete, 13 partial, one replayed test file |
| 3 or 4 | 0 | 0 | No integrated or audit credit |
| Total | 115 | 57,398 | Five complete files |

The brief counts a trailing empty split on every file, 57,513 lines.
The group and aggregate ledgers now count physical lines at the pin.
The Rust line totals include the unported portions of every partial
file. The K index owns its tree, keys, generations, edit journal,
window calculations, previews, anchors and work counts. The caller can interleave sparse preview loans over a
read-only tree. Host preview handles, test-only accounting across owners, slice
charges, indexed map transfer and allocation refusal parity remain open.
The session owner stores clocks, attachments, modal order, command
and journal queues and dense numeric root tables. K can stage direct
writes, evaluate numeric actions and check one candidate derive.
A commit selects the first occurrence of each UTF-8 journal line.
The full evaluator, arbitrary values, hooks, admission, mounted graph, resource and
layout turns still use Rust. See the two group READMEs.

## Checks

The index compares 54 scalar vectors and 1,293 operations over 18
traces. Scalar replay passed 1/1 on the three arms and in wasm32 under
Node. All 19 stateful and private tests passed. The latest 40 sampled
changes failed after adding collision, splice and partial-spread cases.
Session passed 32/32 with 902 operations in 26 traces. Both bad action
operands and derive stack faults were caught. The journal includes
credit refusal, retry, allocation failure and two colliding strings.
The last full session evidence covers an earlier 761-operation slice.

The ten-group import graph, joined verification, library, both owners
and native link passed at 57ddbe47c. Lean certified 2,392 sites in
the joined helpers and retained 2,624 checks. This snapshot precedes
the journal extension. The combined check is running on that snapshot.

The first two integration runs each had identical stock and adapted
outcomes. exact-core-plan passed 457 and failed the census, with
no ignores. exact-core-cost passed 25, ignored six and failed none.
The census outputs had the identical SHA-256
7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904.
The third run had the same plan outcomes and stock cost result.
The six-arena overlay failed the one-row cost test, passing 24,
failing one and ignoring six. It held 156,072 bytes at a 155,000
limit, reproduced serially against 149,600 stock. Sharing queue
storage reduced the generated slot allocation by 2,128 bytes. The
fourth overlay also had a compile error E0061 in a private test. The
corrected install signature passed the focused installation test and
the compact queues passed all four active phases tests with 154,008
bytes for one row. The adapted harvest matched all 724 operations.
The fifth paired run again matched 457 passes and the single census
failure on each side. The dependent passed 25, ignored six, and failed
none on both. An additional overlay using the new numeric action
bridge matched all 775 operations with 17 actions and 30 stores
observed in K. The unmodified expressions suite passed 4/4 on it.
The default
command returns failure.

Catalogue, bytecode, links and sites passed 1/1, 8/8, 8/8 and 1/1
respectively. The native default check reports a collision between the
executable words and ABI directory words. The separate native slice
passed 16/16 and caught seven mutations. An independent stock harvest
to scan_words matched all 113 native vectors. At d45a2a5d3 the links check
also fails. Its new column harness needs exact_core and exact_plan.
These failures and the clocks error are assigned in LEAD-NOTES.md.
The next links revision supplies both extra dependencies.

## Baselines

The recorded prefix workload had median paired elapsed K/Rust ratio
1.89 and process peak RSS medians 4608 KiB for K and 5376 KiB for Rust.
The modal workload had ratio 2.20 and peak RSS medians of 3840 KiB for
both. Each had nine measured pairs with matching checksums. The
measurements are noisy and include different boundary costs. Retain
shipping Rust.

## Blockers

The stock tests/census.rs:344 assertion reports
`census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger`.
The ledger expects 81 apps and 101 plans. The pinned app tree gives 83
and 103 including frame and web-fixture/routes/appearance and changes
the apple-appearance counts. Neither fixtures nor expectations were
edited. The stock layout allocation and census errors and missing
clipboard fields in other dependent probes remain in research.md.
Rung 3 requires the passing reference and the missing linked paths.
The clocks standalone check at 95645d51d omits base_floor and
base_validate. Both are defined in the combined graph, which passed
all seven stages. Requested the standalone fix in LEAD-NOTES.md.
The lead is integrating the remaining group work as it lands.
The K session uses one local core Constraints conversion. Persistent
wasm32 arenas and a shared test-thread observer remain unavailable.

The second combined process started before the action reader landed
and its final build reported LSR0102 for ce_instruction and CE_BAD.
The current recipe selects the vendor definitions and the fresh joined
build passed. The upstream blank lines in three plan/semantics files
are preserved to keep vendor snapshots identical.
