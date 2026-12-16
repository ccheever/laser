# exact-loop defects group

All nine assigned paths have K differential evidence. The source remains
partial. No file reached integrated or independently reviewed status.

| Highest rung | Rust files | Rust lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 9 | 3,770 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

One partial source file accounts for 821 lines. Eight replayed Rust test
files account for 2,949. No row changed status or rung. The group now
contains 996 lines of implementation K.

## Ownership change

The wrapper and command retain K's decoded spans. K controls the
execution slots, combines cleanup failures with process results, stores
the optional exit, failure and digest, and emits every selected seed's
JSONL line from the shared record declaration. The Rust host supplies
the backing loans, writes completed lines and converts the returned
summary to serde_json::Value. Only the private timeout test still needs
a Rust UnitRun. See README.md for every public item and NOTES.md for the
word and storage contracts.

## Verification

Run `bash check.sh` in laser/examples/exact3/loop/defects. See
evidence.json there for the commands and hashes. The pre-change
baseline on compiler 3214567e is in oracle/pre-owner.json.

- Native and wasm32 release builds each had 2,188 Lean approvals and
  1,417 residual checks.
- All 416 cases passed on native O3, native ASan/UBSan and Pilot.
  Wasm matched 406 cases.
- Five million native comparisons matched. Each of row validation,
  witness extraction, TOML decoding, execution capture and per-seed
  record emission ran one million generated inputs. The oracle uses the
  original crate and verbatim private functions from the pinned sources.
- The check retained 90 refusals for nine unchanged files with their
  original pin. The new 40-fault sweep rejected 39 and documented one
  equivalent precondition in mutation-survivors.tsv.
- All 19 direct entries were observed at runtime. All 19 skips and
  19 corruptions after successful K calls were detected. Stock results
  alone fail the per-entry call requirement.
- Stock and adapter each passed four library and 49 census cases.
  The remaining case, defects_census, failed in both with identical
  findings. The two additional capture probes and adapter contract passed.
- A separate seven-group graph passed both builds, one three-arm test and
  a Wasm check of 89 records and 503 fields. The lead driver stopped
  at its ledger check before these probes.
- The paired validation baseline remains 9.76 ms Rust and 100.59 ms K
  per 168,000 checks with 20,736 KiB peak RSS for the combined process.
  It predates the execution changes. No speed claim follows.

The repository check passed all four stages, including 22 budget
tests and 2,475 reference checks with zero errors.

## Remaining work and blockers

The published K catalog can look up a declared unit. Full ownership
still requires the artifact guard, private target, process, timing and
measurement integrations. The Rust projection supplies scoped callbacks,
OS handles, backing buffers and generic serde traits. The current K ABI
cannot express those generic visitors or invoke a Rust closure directly.
The step interface moves the decisions into K while the host services
remain external. Single text loans and the published byte count are
limited to u32. Chunked handling of a field
or publication over 4 GiB remains open.

The pinned workspace has zero dependents of exact-loop. PLAN.md
requires a real dependent for rung 3. The binary fixtures alone cannot
satisfy that requirement. The export has no historical parent. Its
workspace census has 17 ignored tests without a scheduled unit, two
stale ledger entries and one missing path. See oracle/stock-failure.log
in the group for the exact output.

At 31a620780c the lead check stops at oracle/check.py:114 with
`AssertionError: ('inventory', 'rows in both ledgers')`. Removing
placeholder rows is lead-owned. After the ledger and service updates,
rerun the combined overlay and the unmodified tests. Compiler reproducers
and further details are in BLOCKERS.md and repro/.
