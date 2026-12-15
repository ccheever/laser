# Paint group handoff

The five assigned files cover 2,014 physical Rust lines. All have rung 2
evidence. No files have reached rung 3 or 4.

| Status | Files | Rust lines | Scope |
|---|---:|---:|---|
| Complete | 3 | 291 | paint_field, motion, shadows |
| Partial | 2 | 1,723 | paint and baked |
| Untouched | 0 | 0 | None |

K owns exact spelling and open-field recognition, retained animation
and shadow lists, press thresholds, constructor and projection logic,
typed and clear tables, binding choice and dynamic keys, generation
retirement and staged publication. See README.md for storage and ABI.
The pinned checkout and shared schema are unchanged.

## Checks

* Rust fa6a2bcc with rustc 1.100.1, K 2f0700f0. Lean certified 501
  of 872 sites. Runtime checks remain at 371 sites.
* 645 Rust vectors and 1,000,000 generated cases, including 176,526
  invalid UTF-8 inputs. The native schema and linked probes passed.
  All 54 replay tests passed on optimized, forced-check and Pilot
  builds and all 54 passed on Wasm.
* All 28 named mutations and the final 90 sampled faults were refused.
  Earlier misses and the equivalent mutation are documented.
* Stock and adapted exact-core-plan each passed 457 cases. The only
  failure in both was app_and_declared_fixture_plans. Their candidate
  ledgers match byte for byte. The expected first line has 81 apps
  and the pin supplies 83. The extra plans are frame and
  web-fixture/routes/appearance.
* Stock and adapted exact-core-cost each passed 25 tests, ignored
  6 and failed none. All test names and verdicts matched.
* Median release time per 830,000 lookups was 23.324 ms in Rust and
  16.934 ms in K, with peak RSS of 1,536 KiB per process. This noisy
  shared-host baseline supports no shipping decision.
* The repository check passed 22 tests and validated the references.

## Remaining work

The stock ledger mismatch keeps the integration check red. The first
dependent tried, exact-core-link, cannot compile seed_state_clips
because a pinned fixture lacks Links.clipboard. The check therefore
uses exact-core-cost. The combined lead join also encounters SC_NONE
in two vendor projections outside this group.

Paint and baked need styles, core literal parsing and the session,
window and turn links described in NOTES.md. The K checks use linked
facts and a real bytecode and forest probe. Rust still performs full
plan traversal, dynamic publication and mounted lookup in the adapter.
No full Rust test files are claimed here. The detailed commands and
outputs are in evidence.json and BLOCKERS.md. Do not promote the files
until both suites pass with their original ledgers and the remaining
links have replaced those Rust paths.
