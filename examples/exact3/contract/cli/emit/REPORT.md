# Contract CLI emit

The second audit confirmed all three source rows at rung 2. I added
52 Rust answers and extended the generated Plan sweep. The checks now
reject all four mutations that the auditor found could pass. The K writers
matched Rust without changes. The driver probe advances one test
file to partial at rung 1. Keep shipping Rust.

## Highest evidence rung

| Rung | Files | Brief lines | Scope |
|---|---:|---:|---|
| 0 | 0 | 0 | No untouched rows |
| 1 | 1 | 190 | Partial compiler dispatch for three refusal tests |
| 2 | 5 | 2362 | Three complete sources, one replayed test file, one partial test file |
| 3 | 0 | 0 | Full integration gate blocked |
| 4 | 0 | 0 | Reserved for the coordinator |
| Total | 6 | 2552 | 1653 source and 899 test lines |

I found one row for each assigned path across 775 tracked coverage
tables. All six line counts match the pinned Rust files. Rung 2
includes all 415 lines of the partial test row in its total.

The shared TypeScript module supplies both node constructors, storage and lookup.
K assigns child IDs, selects aliases, hides tagged field names, tracks
pending requests and publishes first-use order even on a later refusal.
The Rust owner supplies shape and alias data, original labels and
opaque child handles. The scratch adapter converts those arguments
and returns the K result. See [the handoff](NOTES.md).

All six rust_shapes cases have replays. Of twelve TypeScript cases,
eight writer cases have isolated vectors, one checks both static
documents and one checks the ordered compiler refusal. Both CLI
cases exercise the writer but still use Rust for arguments, --check,
publication and build. That file remains partial. All three cases
in typescript_refusals.rs now exercise K driver selection.
Rust supplies parsing, analysis, diagnostics, lowering and the runner.
See [coverage](coverage.csv) and [blockers](BLOCKERS.md).

## Evidence

The [audit response](AUDIT-RESPONSE.md) covers both rounds. The new
cases check filtered call-record roots and indirect references,
precedence among two or three reserved names, the exact `__` boundary
and opcode 33 before Send. The anonymous record refusal inside a
list is now caught by the fixed replay as well.

The compiler was 3214567e49a7c269f30b969994aa3e2fde1541a2, Exact3
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f and rustc 1.100.1. Native and
Wasm built with Lean verification while RUST_TREE was unset. Lean
approved 1,745 sites and retained 934 runtime checks. All seven
base files match snapshot 007.

The Rust harvest passed 26 tests and regenerated all 142 pinned vectors.
With the 43 diagnostic fixtures that makes 185 whole answers, including
97 refusals. Native and Wasm matched with exact output capacity and
rejected the one-byte shortage. Optimized native, ASan/UBSan and Pilot
each passed 266 tests without fuel exhaustion. The Unicode table, nine
field spellings and one million pairs of generated names matched Rust.
The [driver model](oracle/driver.rs) matched one million generated
histories, overlays, graph leases and batches. Wasm also checked each
new export with distinct field IDs.

The writer sweep matched all six million calls on one million generated
plans. There were 29,270 default refusals, 78,052 JSON refusals
and 434,147 options refusals. The sweep counted 178,041
anonymous-record errors. The generator put Opt in the call set 500,001 times. It
made 48,782 reserved-name conflicts, 24,391 exact `__` names and
58,824 actions with opcode 33.

The fresh [sweep](mutation-results.tsv) ran all 160 samples on the
current compiler. It rejected 157. The other three are [equivalent
changes](mutation-survivors.tsv). All 62 [directed changes](directed-results.json)
failed tests. I interrupted an earlier pass when a missing malformed
JSON exit left the test running for four minutes. The replacement
runner separates compiler time from execution. That fault reached
the 30-second execution limit and accounts for one of the 157 refusals.
The [pins](mutation-pins.json) cover the joined replay, source files,
dependencies, scripts, test data and output digests. The full check
verifies these records before reuse.

A second checkout built concurrently with the same Cargo target.
Its private scratch directory held identical joined K, Rust bindings
and Wasm. Checks in one checkout serialize to protect their reports.

## Integration

The paired check completed with no new failures. Rung 3 is blocked.
Stock and adapted Rust each passed 2,295 tests, ignored two and
failed the same 116 by name. All 21 assigned tests and 19 dependent
exact-agent-mcp tests passed on both builds.
Both ran with test opt-level 1 for four packages after a previous
stock stack overflow. The failed
targets were compile_cost, it, llp1248_wave1, pages, ported and vnext.
The [archive](oracle/suite-output.txt.gz) contains both unmodified
test runs and their supplementary runtime probes.

All 4,040 live returns or batches matched. The comparison rejected
4,040 skipped calls supplied with the correct answer and 4,040 changed
answers supplied after observing a real K call. The probes covered
one million generated cases each for the checked type owner, generic
editor, parameter names and design input. The [checked owner
probe](oracle/checked_live.rs) includes tagged enums, colliding
aliases and unsupported types. The check also rejected changes at
each of the 20 binding returns used by the adapter.

The [driver probe](oracle/driver_cases.py) separately built the
sibling K driver. Lean approved 759 sites and kept 478 runtime checks.
The probe ran the three TypeScript refusal cases and the
unknown-handler case with the original test bodies. Each passed and
each failed both negative controls. The driver sequenced 43 text
compilations and one supplied-source request. It cannot yet compute
the compiler’s answers on its own. See driver_probe in the
[run evidence](evidence.json).

The [first run and focused retries](oracle/round2-first.txt.gz) retain
one adapter-only failure. The action inference test exceeded its
five-second subprocess limit on some(a{i}). The unchanged test passed
alone in 1.29 seconds. The supplementary bindings also failed to compile
with E0425. Qualifying the arm and poison helpers at crate scope fixed
the generated module. I reran the full comparison after the focused run.

The offline repository gate exceeded its 60-second budget twice while
running the budget regression tests. Its four commands passed
separately. All seven budget categories, 22 regression tests and
issue formatting passed. The latest reference check validated 2,475
references in 337 LLP documents. The combined runs reported

    caps tests: spawnSync /opt/homebrew/Cellar/node@24/24.21.0_1/bin/node ETIMEDOUT
    issues: spawnSync /opt/homebrew/Cellar/node@24/24.21.0_1/bin/node ETIMEDOUT
    LLP references and metadata: spawnSync python3 ETIMEDOUT
    Gate exceeded its 60-second budget.
    4 check(s) failed in 60.07s.
    4 check(s) failed in 60.01s.

An earlier handoff's npm notifier made an unrequested registry
metadata request outside the lane's allowance. It installed no
packages. This pass disabled the notifier and used offline mode.

## Cost and decision

The [benchmark](bench.json) compares the private checked callback
and printer with the original Rust bodies. The checked tagged record
took 3.55 times the Rust time integrated (95% interval 3.03–4.83)
and 5.25 times in the section (4.78–6.22). Its process peaked at
4,472,832 bytes across both arms.

Integrated ratios were 2.23 for Upload and 2.00 for TypeScript.
Post bindings at 1.67 (0.97–2.41), the timer snapshot at 0.99
(0.76–1.27) and the TypeScript section at 0.94 (0.84–1.01) remain
inconclusive. These processes peaked between 8,912,896 and 10,108,928
bytes. The 4,000-shape case took 7.13 ms in the K section and 26.08 ms
integrated. Scale and stress shared a process peaking at 139,509,760
bytes. See [research](research.md) for the paired measurements,
uncertainty and profiling priorities. The lane brief excludes reviewers.
