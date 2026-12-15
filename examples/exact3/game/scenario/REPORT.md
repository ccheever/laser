# Scenario port after the second audit

The Wasm counter example and nine source files are complete. K now
indexes responses by cause and preserves the public Debug output.
The regression test catches checked addition at rollback tick wrap.
The crate remains partial. Rust still implements the generic Data
traits on four drive records. The coordinator's next independent
audit is pending.

| Highest rung | Files | Rust lines | Coverage |
|---|---:|---:|---|
| 4 | 0 | 0 | None |
| 3 | 19 | 4,145 | 10 complete including the example (1,984 lines) and 9 replayed tests (2,161 lines) |
| 2 | 5 | 2,202 | drive, report, run, run/types, start |
| 1 | 0 | 0 | None |
| 0 | 1 | 43 | lib.rs |
| Total | 25 | 6,390 | Newline counts from wc -l |

[The audit response](AUDIT-RESPONSE.md) records each finding, failing
reproduction and corrective check. [Coverage](coverage.csv) lists the
remaining Rust responsibilities for each file.

## Clean verification

I merged 513a16a27. A fresh git archive of the scenario and published
snapshots at 0176e4a54 ran the build, default check and benchmark on
macOS arm64 in paths containing spaces. The source-only build ran with
R and RUST_TREE unset. Before and after SHA-256 manifests matched across
555 files. All 315 vendored files match their upstream sources,
including the five K files from base 006. The snapshot check rejected
an old text table and a privately edited one.

* Laser 91ed8193ec878057442a32463ff2c33e4a7b57be used the refreshed Lean checker.
  Native64 and wasm32 each approved 1,396 sites and retained 649 checks.
  The reference was Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f with
  rustc 1.100.1 (20ddd0171 2026-11-25).
* The check regenerated 713 reference vectors in 46 batches and ran 63
  private cases. All 109 passed on optimized native, ASan/UBSan, Pilot
  and Wasm. It compared 4,105 float displays and one million inputs for
  each of drive decoding, history names and CLI parsing with Rust.
* Stock and overlaid scenario each passed 68 checks. K returned in all
  59 integration cases and eight unit tests. The compile-fail doctest
  has no runtime call. The harvesting copy passed 74 checks and supplied
  93 report frames. Playtest passed 19 checks and two called K directly.
  The 12 CLI comparisons matched output, errors, status and drive files.
* The native control entered 145 bodies and failed on each individual
  early return. The binding gate rejected Rust-only fallback and
  93 test, 17 CLI and 13 feedback probe bypasses. The public probe
  compared compact and pretty Debug, reports and the rollback enqueue tick.
* The original and K counters agreed on pins and refusal text and held
  at 1,245,184 bytes across 1,000 successful and 1,000 refused drives
  per example. Node ran the upstream assertions with an offline build
  hook. The counter bypass, leaked release and unchecked allocation
  were all detected.
* All 41 manual controls passed and 178 manual mutations failed named
  tests. Across 17 files kmutate refused 611 of 627 faults, with
  0 timeouts and [individual explanations](mutation-survivors.tsv)
  for the 16 equivalent changes. For the complete rows,
  379 of 387 changes were refused. The 122-test combined control
  passed on all four paths. The kmutate totals include compile failures.
  See [the study](research.md) for the failing first pass and reruns.

## Remaining ownership

The lane's BLOCKERS.md and repro/ contain the source ranges, probes
and diagnostics. These estimates charge each mixed range in full.

| Source | Affected lines | Capability held by Rust |
|---|---:|---|
| drive.rs | 27/301 | Public Data, including nested and evolving records, for Drive, DriveInput, DrivePin and DriveHash |
| lib.rs | 43/43 | Public reexports and target gates |
| report.rs | 118/447 | Independently mutable typed line, pin and journal collections |
| run.rs | 184/760 | Registered Game, Sim and Renderer resources and live effects |
| run/types.rs | 255/463 | Standalone cloneable constructors and arbitrary predicates |
| start.rs | 98/231 | Mutable start graph with caller-defined schemas |

## Measurements

With 64,000 distinct keys and one response per event, K performed
1,916,946 cause comparisons and answered all 64,000 events. The optimized
sample took 29.37 ms recording and 8.85 ms reporting. Rust took 12.70 ms
and 7.86 ms. K now limits each scan to one cause's responses. A large
shared bucket can still cost a scan per event, as it does in Rust.

Ten paired history-600k checksums agreed. K took 9.134–23.959 ms and Rust
0.607–6.795 ms. Combined peak RSS was 2,146,304 bytes. The K parser includes
ABI and UTF-8 checks. It was slower. Shared-host timings are descriptive.

The tree accepts at most 1,073,741,822 distinct response keys under
the current u32 slice ABI. That limit was calculated from the storage
layout. The largest measured run used 64,000 keys.

The private Rust overlay emitted nine warnings. The repository checks
passed. I made no compiler changes and did not push the branch.
