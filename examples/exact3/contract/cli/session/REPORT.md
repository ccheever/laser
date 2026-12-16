# Incremental compiler sessions on shared K types

**Keep shipping Rust.** No row reached complete. Audit finding F7 had
lowered session.rs to rung 1. K now reproduces the spelling that Rust's
sort_unstable and dedup keep for component-equal paths, and the row is
back at rung 2. [Coverage](coverage.csv) has four partial source rows at
rung 2 (1,045 lines) and one replayed test row at rung 0 (473 lines).
No row is at rung 1, 3 or 4. All eight incremental cases pass in the
native SDK. Seven exercise behavior and one scans source. The complete
traces still need a joined three-arm driver.

| Row | New K work | Remaining Rust boundary |
|---|---|---|
| session.rs | Retained cell selection and validation, shared scope, policy, path driver, diagnostics, overlays, and observations in Rust's tie order | Compiler and warning producers, graph and symbol values, FnOnce publication, mutable retained option |
| retained.rs | Shared checked capture, generation with renewal, save, scan transfer, reuse, witness comparison, path and return decisions | Cleared File, Strings, Expanded, Types Debug projection, lower captures and durable owner lifetimes |
| cache.rs | Per-load eviction metadata, reusable path IDs, shared cache owner and transfer selection | Arc clones and drops, syntax and Forma objects, remapping and persistent lease tables |
| cx.rs | Shared lookup, verification and design replay plus tested policy request and charge operations | Mutable BTreeMap required by resolver and edits, filesystem and real budget writes in workspace_policy.rs |

[Notes for the lead](NOTES.md) specify the missing interfaces.
[Blockers](BLOCKERS.md) include example locations and compiler friction.
[The audit response](AUDIT-RESPONSE.md) covers F1 through F7. The lane
rules left the Astra, Fable and Neon review seats open.

## Checks

The [full check](evidence.json) used Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f,
Laser 3214567e49a7c269f30b969994aa3e2fde1541a2, base snapshot 007 and Rust
1.100.1 on arm64 macOS 27.0.1. It ran in 24 minutes and exited 0
with no failed step. The linked modules were
current with origin/port/exact3 at 31a620780c.

* Lean approved 346 of 805 verification checks, 866 of 1,697 release
  checks and 2,379 of 3,280 Wasm checks. Residual checks stay enabled.
* Fresh Rust output equalled the committed observe (25), observe_boundary
  (5) and session vectors byte for byte. All 79 group tests passed on
  native O3, ASan/UBSan and Pilot, and all 79 passed in Wasm. The
  independent paths join passed on all three arms.
* All 18 targeted mutations and both contract-weakening probes were
  refused. All 75 single-binding substitutions failed the adapter
  control. Both graph stubs refused the reinserted early return.
* The overlapping-load sequences matched Rust on 1,028, 1,027, 1,286 and
  1,286 reads. Nine generated comparison groups and three byte entry
  points ran one million cases each. Each byte entry accepted 505,718
  and refused 494,282. 983,649 of the million observation frames held
  more than 32 paths, the largest holding 4,980.
* The mutation tables hold 631 samples: 615 refused and 16
  [explained survivors](mutation-survivors.tsv), with no timeouts. Five
  of the refusals came from [replaying survivors](oracle/failures/mutation-replay.json)
  on the boundary vectors. In the new sort 36 of 40 were refused and four
  are equivalent. No test injected allocator exhaustion.
* The unchanged integration run across 33 suites exited 101. Contract
  passed 2,292, failed 118 and ignored two, and the separate
  small-stack case aborted. The 8 incremental_session cases and all 19
  exact-agent-mcp tests passed.

The [stock Rust control](oracle/failures/control.txt) built the
unmodified pin separately and compared 2,413 outcomes by suite and name.
Every outcome matched. The 119 shared failures (118 plus the abort) panic
at the same locations, and no failure or missing test is unique to the
adapter. The six affected targets are compile_cost, it, llp1248_wave1,
pages, ported and vnext. They fail at the Exact3 pin itself, so they
still block rung 3.

## Performance and limits

The F7 sort replaces the heap with Rust's own pivot and partition
decisions. In the [paired trial](scale-audit.csv) with mixed input at
80,000 paths, the median fell from 176.86 ms to 82.73 ms, against 60.22 ms
for shipping Rust. The median ratio was 1.40, range 1.08–1.83. Descending
input at 80,000 paths took 10.43 ms against 5.76 ms. Across the six
sizes the median ratios ran from 1.40 to 2.51. On 16 nested IDs K
over optimized Rust was 1.469 (1.430–1.619), with a Rust repeat of
0.998. The adapter including path conversion against shipping Rust was 1.060
(0.382–3.681). One nested turn made 24 allocator requests for 1,252
bytes in the adapter and 25 for 1,222 bytes in shipping Rust. Ranges are
wide on this shared machine and do not establish parity.
[research.md](research.md) names the comparison cost as the remaining gap.

The earlier [Kept baseline](bench-kept-repeat.csv) gave a median
adapter/Rust ratio of 1.166 over 11 pairs and peak RSS of 8.42 MiB
against 7.67 MiB. It was not rerun in this session, although
cli_next_check changed for the renewal below. The generation cursor now renews to 1 or 2
at 4294967294 instead of refusing. This relies on every check releasing
its private header, which NOTES.md asks the shared owner to confirm.
Packed storage uses u32 extents. On overflow the SDK adapter can panic
where Rust accepts an allocation. The tests do not establish full R9,
R11 or R12 coverage for the compiler, its callbacks or every public
entry.

## Repository validation

`npm run check` passed in 33.23 seconds, including all 22 caps cases,
issue format and 2,475 LLP references with no errors.
