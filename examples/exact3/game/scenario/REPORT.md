# Scenario after the third audit

The third audit confirmed the coverage rows and found two gaps. The
merged base snapshot now builds. Two new batches reject the surviving
shrink mutation at the cutoff. K computes both resimulation ticks.
K now stores private runner state in shared records. The counts below
describe the preceding audit repair (a403029cf2). Its replacement
check is running on the new storage and capacity guards.

| Highest rung | Files | Rust lines | Coverage |
|---|---:|---:|---|
| 4 | 0 | 0 | None |
| 3 | 19 | 4,145 | 10 complete including the example (1,984 lines) and 9 replayed tests (2,161 lines) |
| 2 | 5 | 2,202 | drive, report, run, run/types, start |
| 1 | 0 | 0 | None |
| 0 | 1 | 43 | lib.rs |
| Total | 25 | 6,390 | Newline counts from wc -l |

[The audit response](AUDIT-RESPONSE.md) maps the findings to checks.
[Coverage](coverage.csv) identifies each remaining Rust responsibility.
Only the coordinator assigns rung 4.

## Verification

The build, default check and benchmark ran on a fresh git archive of
e1ebb5087c and the published base snapshots. All 683 files had identical
SHA-256 manifests before and after. The paths contained spaces. The
source-only build ran with R and RUST_TREE unset. All 406 vendored
files match the integration sources, including base 007. An identical
snapshot under a new number passed. Stale and edited copies failed.

The host was macOS arm64. The Linux auditor's Wasm linker environment
was unavailable here. The driver can now select wasm-ld explicitly.
Laser 3214567e49a7c269f30b969994aa3e2fde1541a2 ran with the pinned Lean checker.
The reference was Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f and
rustc 1.100.1 (20ddd0171 2026-11-25).

Both targets approved 1,401 sites and retained 644 checks.
The suite passed 111 tests per path. The 41 control groups passed and all
180 manual mutations failed named tests. The combined mutation control
passed 124 tests per path. Across 17 files kmutate refused 611 of
627 faults, including compile failures. The other 16 changes have
[individual equivalence explanations](mutation-survivors.tsv). None timed out.
13 unchanged files retain their earlier compiler receipt. See the
[per-file pins](mutation-evidence.json) and [run evidence](evidence.json).

* The check regenerated 761 vectors in 47 batches and ran 64 private
  cases on optimized native, ASan/UBSan, Pilot and Wasm. The generated
  comparisons covered 4,105 float displays and a million inputs each for
  drive decoding, history names and CLI parsing.
* Stock and overlaid scenario each passed 68 checks. K returned in all
  59 integration cases and eight unit tests. The compile-fail doctest
  has no runtime call. The harvesting copy passed 75 checks and supplied
  93 report frames. Playtest passed 19 checks and two called K directly.
  The 12 CLI comparisons matched output, errors, status and drive files.
* The native control entered all 146 bodies and detected each individual
  early return. The binding gate rejected Rust-only fallback and
  94 test, 17 CLI and 13 feedback bypasses. The public probe compared
  compact and pretty Debug, reports and the rollback enqueue tick.
* The original and K counters agreed on pins and refusal text. Each
  stayed at 1,245,184 bytes across 1,000 successful and 1,000 refused drives.
  Node ran the upstream assertions with an offline build hook. The check
  caught a counter bypass, leaked release and unchecked allocation.

## Remaining ownership

The lane's BLOCKERS.md and repro/ contain the source ranges, probes
and diagnostics. These estimates charge each mixed range in full.

| Source | Affected lines | Capability held by Rust |
|---|---:|---|
| drive.rs | 27/301 | Public Data, including nested and evolving records, for Drive, DriveInput, DrivePin and DriveHash |
| lib.rs | 43/43 | Public reexports and target gates |
| report.rs | 118/447 | Independently mutable typed line, pin and journal collections |
| run.rs | 165/760 | Registered Game, Sim and Renderer resources and live effects |
| run/types.rs | 255/463 | Standalone cloneable constructors and arbitrary predicates |
| start.rs | 98/231 | Mutable start graph with caller-defined schemas |

## Measurements

For 64,000 distinct keys and one response per event, K performed
1,916,946 comparisons and answered every event. Recording and reporting
took 162.95 and 148.20 ms in K, 13.29 and 9.14 ms in Rust. Many events with
the same key can still scan a shared response bucket repeatedly.

All ten paired history-600k checksums agreed. K took 51.022–332.626 ms
and Rust took 0.609–138.818 ms. Combined peak RSS was 2,129,920 bytes.
The K path includes ABI and UTF-8 checks. The machine was heavily
shared during the run. These samples do not establish a speedup.

The current u32 slice ABI limits the feedback tree to 1,073,741,822
distinct response keys by layout. The largest measured run used 64,000.

The private scenario overlay emitted 9 warnings. Three vendored
game/data files have extra final blank lines. They retain the exact
upstream bytes. No compiler changes were made and no branch was pushed.
