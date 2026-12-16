# Web active audit follow-up

Keep shipping Rust. The [coverage ledger](coverage.csv) covers all nine
assigned paths and 2,597 Rust lines. The independent verdict belongs to
the coordinator. [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) maps each
finding to a change, a check or an outstanding cost.

| Rung | Paths | Rust lines | Scope |
|---|---:|---:|---|
| 0 | 4 | 1,019 | All assigned Rust tests replayed through the adapter |
| 1 | 0 | 0 | |
| 2 | 5 | 1,578 | Three complete files, 366 lines, and two partial files, 1,212 lines |
| 3 | 0 | 0 | Both unmodified full suites still fail |
| 4 | 0 | 0 | No adoption |

## Checks on 3214567e

The [full run](evidence.json) used Exact3 fa6a2bcc, Rust 1.100.1 and
macOS arm64. The third run started from a fresh source export of
50ce8b7001 with a warm, isolated build directory. The [standalone run](oracle/standalone.json)
built the K units and replayed the vectors with RUST_TREE and LANE_ROOT
unset. The vendored base matches snapshot 007. The
[seven-group join](oracle/merged.json) passed on 166 files and on 169
after the merge of 9103dc16d5. All seven tested units were byte-identical.

* Optimized native, ASan/UBSan and Pilot each passed 102 publication
  and 116 reader tests. Node checked 42 publication vectors in 83 calls
  and 95 reader vectors. Both native64 and wasm32 had 1,147 Lean
  approvals and 352 residual checks for publication and 1,352 approvals
  and 1,894 residual checks for the reader.
* Original Rust supplied 23 additional account transcripts, including
  lowering, activation bytes and partial edits on error. Four compiler
  command vectors, four exact spawn or exit panic messages and both
  missing-variable errors matched. The linked page contained the
  expected K reader module. The 511, 512 and 513 piece cases checked
  bytes on acceptance and refusal beyond the limit.
* Eight original Rust substitutions for auth, eight post-call changes,
  three reader shim substitutions and the stock build control all
  exposed the expected missing calls or changed answers. Four focused
  bypass checks cover parts of the two partial rows.
* All 26 targeted mutations failed. The [sample receipts](sweep.json)
  cover 104 changes across 13 implementation files. Of those, 103
  failed and [one was equivalent](mutation-survivors.tsv). Four files
  account for 32 samples under 3214567e. The other 72 retain their
  335a4d45 results. The literal template file has no sample sites.
* Three million generated comparisons matched Rust. The reader
  accepted 550,075 and refused 449,925. Bytecode accepted 123,336 and
  refused 876,664, decoding 2,806,109 instructions. One million reply
  operations covered selections, lookups, statuses and template bytes.
  Both implementations also agreed on 48 pages traversed twice and
  48 reply manifests, 19 accepted and 29 refused.
* All 19 assigned cases passed on each side, including 4 auth, 12 account
  admission, 2 reply mount and 1 request retirement. Both sides passed
  384 additional design-mode publications.

## Full suites

The [first run](oracle/first-check/evidence.json) exited 1. Stock web
passed 1,038, failed 46 and ignored 250. Linked web passed 1,037,
failed 47 and ignored 250. Both dependent runs passed 85, failed six
and ignored 21. An interleaved line of subprocess output confused the
first inventory parser. Replaying with the corrected parser still
rejected the additional paint failure at corpus.rs line 710. The case
then passed [50 times per side](oracle/first-check/paint-case.json).
All [six original library runs](oracle/first-check/paired-lib.json)
passed 455 and ignored 117 each.

The [second run](oracle/second-check/evidence.json) exited 1 even
though all 46 web and six dependent failures matched by name and
panic location. The paint and matrix cases passed on both sides. The
only remaining error came from Cargo printing "Compiling" immediately
before the test marker for a drawing regression in caltrain-home.
The parser missed that name in the stock log. Replaying the same
logs with [the correction](oracle/comparison.py) matched all 1,334 web
and 112 dependent entries, including ignored tests. The parser tests
also reject a changed name after the prefix.

The [corrected parser and receipt](oracle/second-check/replay.json)
accepted the second run's saved logs. All three full invocations
exited 1. The third run rejected a real difference with identical totals.

| Third run | Passed | Failed | Ignored | Cargo exit |
|---|---:|---:|---:|---:|
| Original exact-static-web | 1,037 | 47 | 250 | 101 |
| Linked exact-static-web | 1,037 | 47 | 250 | 101 |
| Original exact-web-routes-check | 85 | 6 | 21 | 101 |
| Linked exact-web-routes-check | 85 | 6 | 21 | 101 |

[The comparison](controls.json) matched 46 web failures and all six
dependent failures by name and panic location. Stock alone failed
[the matrix](oracle/stock-matrix-update7.txt) with BadColor on
match-region+design-token. Only the linked library failed
seeded_unbound_theme_misses_a_published_shadow_reader. At line 94 in
proof_plans.rs the test saw zero changed styles where it expected two.
[Isolated runs](oracle/unbound-case.json) passed 50 times on each side.
The [full output](integration.json) retains the failure. Neither this
paint failure nor the earlier one has a confirmed cause.

## Paired comparison with optimized Rust

Times are milliseconds per batch. Each column uses the median of
eleven samples. The difference is K minus Rust within each pair.
The bounds are the second and tenth ordered differences.

| Batch | Rust | K | Paired difference | Bounds |
|---|---:|---:|---:|---:|
| 14,000 reader resizes | 0.395 | 0.368 | -0.011 | -0.133 to +0.058 |
| Wasm reader, 4 × 95 inputs | 14.305 | 11.338 | -3.016 | -5.115 to -1.324 |
| 1,000 plain scripts | 0.275 | 0.158 | -0.116 | -0.132 to -0.033 |
| 1,000 paginated scripts | 5.243 | 114.046 | +108.802 | +105.118 to +112.904 |
| Page index, 500 × 8 keys | 0.488 | 0.643 | +0.150 | -0.069 to +0.374 |
| Page index, 40 × 256 keys | 1.325 | 7.789 | +6.407 | +5.080 to +7.225 |
| Page index, 3 × 1,024 keys | 0.676 | 7.182 | +6.486 | +6.093 to +6.907 |

[Native reader](baseline.json) bounds span zero. The [Wasm reader](wasm-baseline.json)
favored K in this run, with an inconclusive second run. The
[account comparison](publication-baseline.json) favored K for plain
output. Pagination and the larger [page indexes](store-baseline.json)
were slower in K in all three runs. The index uses an equivalent Rust
model and excludes lowering and JavaScript. The next performance step
is to profile publication end to end.

Rust used 1,114,112 bytes of initial linear memory and 1,441,792 after
the workload. K used 17,170,432 bytes throughout. The Wasm modules
were 174,269 bytes for Rust and 219,846 for K before embedding. At
2,048 keys peak process RSS was 3,522,560 bytes in Rust and 3,686,400
in K. The script benchmark lent K 32,768 bytes. See [research.md](research.md)
for the earlier runs, reproductions and measurement limits.

## What still blocks adoption

* **active.rs, 1,029 lines.** K owns the ordered page collections,
  reachability, delivery selection and script fragments. Rust retains
  lowered Expr and Stage objects behind handles, collects plan roots
  and helpers and calls control and census providers. The [retained
  operation probe](repro/lowering.lsrk) still fails on the field.
* **live_replies.rs, 183 lines.** K owns reader and stream storage,
  ordered rendering jobs and callback validation. Rust supplies
  Contract, SourceMap and plan facts and invokes Census::action_expression
  in turn scope. The [callback probe](repro/turn.lsrk) still requires
  a private function with a concrete target. See [NOTES.md](NOTES.md)
  for the provider requests.
* The original suites remain red. The earlier design-mode failure
  and both intermittent paint failures have no conclusive attribution.
  Stock plan/kernel-helpers keys the theme cache by reusable buffer
  identities. Separate stock probes found [4,995 wrong names](oracle/theme-reuse.json)
  and [4,999 wrong colors](oracle/paint-reuse.json) in 10,000 lookups
  each. Fresh equal clones recovered every wrong answer. Fixing the
  dependency is outside this lane.
* The reader still reserves 16 MiB of scratch per page instance.
  Auth no longer concatenates the entire plan string table, but the
  ABI still uses u32 lengths for individual strings and drafts.
  Multi-gigabyte values were not tested. Integrated performance parity
  remains unproved. The lane brief excluded additional reviewers.

## Repository checks

The combined npm command exceeded its 60-second budget during the
LLP reference check. All four components passed separately after the
integration merge. Budgets passed in seven categories, 22 of 22 tests
passed and issue format passed. The reference check covered 337 LLP
documents and 2,475 references in 74,383 files, with zero errors and
zero unchecked references. All nine coverage paths occur exactly once
in the port. All 14 artifact digests per run matched the saved files.
