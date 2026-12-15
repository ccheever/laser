# exact-core-plan lead

The port remains partial. The pin is Exact3 fa6a2bcc with Rust 1.100.1
and compiler 378c10b8. The shared interface stays frozen at 90 records,
473 public integer fields and 910 inventory entries. Two native consumers
used every field. The native import test passed 1/1 with all 181 Lean
sites certified. Native owners, mutable arena loans, non-scalar calls
and wasm32 still require standalone joins. See BLOCKERS.md for probes.

## Coverage

All 115 paths remain in their original groups. The lead owns index
and session, 1,267 and 510 production K lines respectively. Sixteen
other groups can start from the published interfaces. Window, region,
display and hello test groups await linked execution. Seven collaborator directories landed at 95645d51d. Catalogue,
bytecode, clocks, links, sites and native supplied implementation
fragments. Display supplied its interface. Three notes answered,
no shared layout changes. All 320 vendored K files match upstream.

| Highest rung | Files | Physical Rust lines | Status |
|---|---:|---:|---|
| 0 | 99 | 46,501 | 98 untouched including 43 tests, one partial |
| 1 | 5 | 3,171 | Build and verification only |
| 2 | 11 | 7,726 | Index, session and links, all partial |
| 3 or 4 | 0 | 0 | No integrated or audit credit |
| Total | 115 | 57,398 | No complete files |

The brief counts a trailing empty split on every file, 57,513 lines.
The group and aggregate ledgers now count physical lines at the pin.
The Rust line totals include the unported portions of every partial
file. The K index owns its tree, keys, generations, edit journal,
window calculations, previews, anchors and work counts. The caller can interleave sparse preview loans over a
read-only tree. Host preview handles, test-only accounting across owners, clone and slice
charges, indexed map transfer and allocation refusal parity remain open.
The session owner stores clocks, attachments, modal order, command
and journal queues and dense numeric root tables. K can stage direct
writes and run single-operand numeric actions. The full evaluator,
arbitrary values, hooks, admission, mounted graph, resource and
layout turns still use Rust. See the two group READMEs.

## Checks

The index compares 54 scalar vectors and 1,102 operations over 14
traces with 290 work deltas and 308 tree visit counts. The scalar replay passed 1/1 on the
three arms and in wasm32 under Node. All 15 stateful and private
tests passed. The earlier 60 manual changes were refused. The new
preview and visit subset refused 6/6 mutations. Session passed 26/26
with 724 operations over 23 traces. The earlier session run passed
61 portable vectors and refused 40 manual mutations. The expanded
mutation runs are in progress. An additional
kmutate sample of four changes per production file exposed six
index and two session gaps. The final samples refused 40/40 and
32/32 after strengthening the replays. The sampling is not exhaustive.

The native import graph, joined helper verification, library, both
standalone owners and an all-members native link passed. Lean
certified 445 sites in the joined helpers and retained 477 checks.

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
next checks must confirm the actual one-row result. The default
command returns failure.

Catalogue, bytecode, links and sites passed 1/1, 8/8, 8/8 and 1/1
respectively. The native default check reports a collision between the
executable words and ABI directory words. The separate native slice
passed 16/16 and caught seven mutations. An independent stock harvest
to scan_words matched all 113 native vectors. Both this failure and
the clocks dependency error are assigned in LEAD-NOTES.md.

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
