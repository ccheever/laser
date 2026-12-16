# Static web history

All eleven assigned source modules are at rung 2. The second audit
(VERIFIED WITH GAPS) found no wrong K answer. It found a stale vendored
sanitizer, three unguarded behaviours, and inputs of 2^32 bytes where
Rust answers and the adapter panicked. AUDIT-RESPONSE.md maps each
finding to its change and to the check that now covers it. The last
full `./check.sh` on compiler 3214567e failed one stage, the
comparison: the linked web suite failed the intermittent matrix test
that stock did not (see Integration). Every other stage passed. The
full run before it (commit 3566f410cf) passed every stage.
Rung 3 is not claimed: the stock crate's own suites fail on this
machine, and the browser comparison cannot run.

| Rung | Status | Files | Rust lines |
|---|---|---:|---:|
| 2 | complete | 11 | 2,832 |
| 0 | replayed | 2 | 400 |
| 0 | untouched | 1 | 477 |
| 1, 3, 4 | no claims | 0 | 0 |
| Total | | 14 | 3,709 |

The adapter still lends the original plan, snapshot, typed values,
expression results, sibling services and diagnostic constructors. The
history writers in K make the decisions on those inputs and return
indices, requests, bytes and refusals. README.md lists the boundary
for each module.

## Compiler and comparison

Compiler 3214567e, Rust pin fa6a2bcc, rustc 1.100.1, macOS arm64.
Every count below comes from evidence.json of the last full run, committed
with this report.

* Native and wasm32 release builds pass the Lean gate: 3,330 sites
  approved and 2,049 checks retained on each. Each of the eight
  vendored base files equals snapshot 007. The sanitizer, routing
  helper and two contract copies equal their providers.
* The Rust harvest matched all 1,942 committed answers from 54
  writers. The ABI also replays five refusals: the empty needle, and
  the four width sums for which Rust built with overflow-checks panics
  (oracle/checked.tsv). The optimized native, ASan/UBSan and pilot
  arms each passed all 7,547 K tests. The wasm32 ABI replay matched
  1,947 results.
* Generated comparisons with Rust, a million per entry:
  * Eight script and plan entries, seed 4144422545: 55,552 invalid
    UTF-8 scripts, 742,140 anchor errors and 34,704 invalid widths.
  * The part-wise protocols at part sizes from 32 to 104 bytes.
  * The split site, settings read and persisted slot cases, seed
    2823864105: 928,501 settings refusals and 93,435 modals outside
    panes.
  * The settings shape decode, seed 2876555540: 654,979 refusals.
* oracle/wide.rs compared six writers with Rust at 2^32 + n bytes:
  * persist_commit, with 4,294,967,315 bytes in and 4,294,967,329 out;
  * code_replace;
  * code_replace with an empty needle on a source quoted throughout;
  * kept_wire, accepted;
  * kept_wire, refused with its 93-byte diagnostic.
* The early-return controls built 56 variants: one per exported
  entry, plus the part-wise writer loop and the code_replace scanner.
  All 56 failed as required. The 48 seeded faults, including the ten
  of the audit, were all refused.
* The kmutate seed-7 sample ran on all 24 files: 159 refused and 3
  equivalent, the same on native and wasm32 (mutation-results.tsv,
  mutation-wasm.tsv).
* sweep-1.tsv tried every condition edit in nine files, 1,484 in all:
  1,434 refused, 44 equivalent with a reason in
  mutation-survivors.tsv, 6 timeouts (mutants that loop) and no
  survivor. settings_shape's record is current. The other eight
  records predate the last vectors and K tests, and two K files
  (route_split, script_parts) changed after their first rows, so
  evidence.json marks them not current. Their refusals were carried
  forward, not rerun.
* `./check.sh wasm-audit` with RUST_TREE unset passed the same 7,547
  tests, 1,947 ABI results, 48 seeded faults and sample
  (wasm-audit.json).

The lead join built embed, sanitize and history together. It
exported 10, 26 and 54 public functions. Lean approved 3,399 sites
and kept 2,084 checks on each target. The embed smoke test made
189 calls.

## Integration

| Suite | Stock passed / failed / ignored | Linked passed / failed / ignored | Completed K calls |
|---|---:|---:|---:|
| exact-static-web | 1,038 / 46 / 250 | 1,037 / 47 / 250 | 9,657,819 |
| exact-web-routes-check | 86 / 5 / 21 | 86 / 5 / 21 | 190,716 |

The gate now asks whether the linked suites fail exactly the tests
the stock control fails, by name and with equal counts. In the last
run the routes package does. The web package fails one more test,
`every_mechanism_and_pair_publishes`, below. A test that fails on both sides with different text
is reported, not gated. That is true of two tests:
`seeded_text_geometry`, and `tabs::routes_tabs_script_cost`, where the
routes source is shorter after the adapter replaces Rust bodies. The
stock failures include missing TypeScript tools and Playwright, stale
publication records, size and hash checks, a missing host
structuredClone, retired fixture syntax and seed expectations.

A test failing on one side only is rerun alone, in alternating pairs.
It counts as noise only if the passing side also fails it at the same
place and the failing side also passes it. The linked suite has now
failed `every_mechanism_and_pair_publishes` (BadColor,
mechanism_matrix.rs:208) in two of three full runs on 3214567e. In
isolated reruns it failed 3 of 19 linked runs and 0 of 19 stock runs;
in the last run's 8 pairs, neither side failed. Stock fails the same
assertion too: 2 of 6 in round 1, and once on 2026-12-15 with another
pair (scratch matrix-stock.log). Because stock did not fail it in the
rerun, the gate reports a difference and the check fails. The cause
is unresolved (BLOCKERS.md).

Both phases of the ignored routed_turn_batch ran in both trees: 26
publications from 13 fixtures. The linked build made 252,213 K calls,
and all 313 published files matched stock Rust byte for byte. The 648
journeys and 2,783 frames match too, but both runs made those
decisions in Rust, and the journey phase made no K call. The browser
driver needs rolldown and playwright-core, which are absent. So
routed_turn_differential.rs stays untouched.

## Measurement

baseline.txt has seven alternating pairs of 10,000 first-acceptance
insertions from an earlier round: median 68.48 ms for K and 3.95 ms
for Rust, with peak RSS of 2,064,384 and 2,113,536 bytes. K checks
UTF-8 and crosses the ABI on each call. This round added no
measurement. The streamed forms copy ranges in the adapter, and their
cost is unmeasured.

## Open

* An empty needle at an unquoted byte: K refuses with -3 where Rust
  never returns (documented ABI refusal).
* Writers whose data is plan strings are not streamed (AUDIT-RESPONSE,
  F4).
* Arithmetic and constant edits are covered only by the seed-7
  sample. Eight sweep records are not current (above).
* The full check fails its comparison on the intermittent matrix test.
* Rung 3 is blocked by the stock suites' own failures and the
  missing browser tools (BLOCKERS.md).
