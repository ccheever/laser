# Session lane report

The four source rows (1,045 lines) are partial at rung 2. The test row
(473 lines) is replayed at rung 0. Its eight unchanged native cases
passed. One scans for thread-local state and seven exercise behavior.
The complete fixture workloads have no three-arm vector replay, and
the crate-wide integration is red. Rungs 1, 3 and 4 have zero rows
as their highest rung. No source row is complete. Keep shipping Rust.

## Evidence

* Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f and Laser
  335a4d4504eec71fe52b2eec6c4cfcbad0c7b039 on arm64 macOS.
  Rust 1.100.1. The check uses base snapshot 006.
* Lean approved 177 sites with 176 residual in the session module and
  381 with 235 residual in the release library including dependencies.
* 42 cases passed on native O3, forced-check sanitizers, Pilot and
  Wasm32. One additional join with the paths group passed in all three
  native test arms. The K-only check passed with an absent Rust tree.
* 1,000,000 path comparisons and intern pairs matched Unix Path.
  All three cache entry points agreed with Rust on SHA-256 and UTF-8
  for 505,718 accepted and 494,282 refused inputs apiece.
* The suite rejected seven targeted K changes and 15 binding bypasses.
  Separate kmutate samples rejected 316 of 320 changes. Four equivalent
  survivors are explained in mutation-survivors.tsv.
* Eleven alternating pairs gave a median 1.743 times Rust on interned
  IDs and 1.352 times shipping Rust with packing. The latter requested
  2,576 bytes per turn against 1,222. See research.md for ranges,
  controls, earlier runs and unmeasured costs.

## Remaining ownership

K owns cache path storage and slot decisions, observation order, overlay
selection, reuse and callback transitions. Rust still holds parser and
graph leases, span remapping, policy and map views, structural equality,
lowering captures, driver callbacks and edit snapshots. The joins need
the corresponding groups. Compiler update 6 permits private named scalar
operations. A captured callback editing a session record still needs
the request protocol. See BLOCKERS.md for minimal reproducers and each
file's dependencies. No shared schema change is requested.

## Integration

The unmodified contract tests through the adapter passed 2,273 cases,
failed 118, ignored two and aborted one. All 19 exact-agent-mcp tests
passed. The 118 ordinary failures divide into compile_cost (1),
it (109), llp1248_wave1 (1), pages (1), ported (2) and vnext (4).
The stack overflow is counted separately. ./check.sh remains red.
The initial adapter and staging errors are in oracle/failures/staging.txt.
The aborted case and earlier missed negative control are in
oracle/failures/first-attempts.txt. Do not promote this to rung 3.

## Repository checks

npm run check timed out twice at its 60-second budget. Both separate
runs of all four checks passed. The final run passed seven budget
categories, 22 caps tests, issue formatting and validation of 2,169
references in 328 LLP documents across 49,154 files. No reviewer was convened under
the lane restrictions. The research remains a draft.

## Rust control

./check.sh --control replayed the eight assigned cases and every
failed or aborted name on a separate physical copy of the pin. All
eight passed. All 118 ordinary failures reproduced at the same Rust
panic locations. The isolated stack case aborted with signal 6 in both
builds. No selected case was missing or failed only with the adapter.
The control exited 101. The comparison covers these 127 cases only.
See oracle/failures/control.json and the paired excerpts in control.txt
and integrated.txt in the same directory. The earlier timeout output
is in oracle/failures/repository.txt.
