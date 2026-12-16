# Incremental compiler sessions on shared K types

**Keep shipping Rust.** No row reached complete. After reproducing the
audit failure I lowered cache.rs to rung 1. The repaired row regained
rung 2. [Coverage](coverage.csv) has four partial source rows at rung 2
(1,045 lines) and one replayed test row at rung 0 (473 lines). No row
ends at rung 1, 3 or 4. All eight incremental cases ran in the native
SDK. Seven exercise behavior and one scans source. The complete traces
still need a joined three-arm driver.

| Row | New K work | Remaining Rust boundary |
|---|---|---|
| session.rs | Retained cell selection and validation, shared scope, policy, path driver, diagnostics, overlays and observations | Compiler and warning producers, graph and symbol values, FnOnce publication, mutable retained option |
| retained.rs | Shared checked capture, generation, save, scan transfer, reuse, witness comparison, path and return decisions | Cleared File, Strings, Expanded, Types Debug projection, lower captures and durable owner lifetimes |
| cache.rs | Per-load eviction metadata, reusable path IDs, shared cache owner and transfer selection | Arc clones and drops, syntax and Forma objects, remapping and persistent lease tables |
| cx.rs | Shared lookup, verification and design replay plus tested policy request and charge operations | Mutable BTreeMap required by resolver and edits, filesystem and real budget writes in workspace_policy.rs |

[Notes for the lead](NOTES.md) specify the missing interfaces.
[Blockers](BLOCKERS.md) include example locations and compiler friction.
The lane rules left the Astra, Fable and Neon review seats open.

## Checks

The [full check](evidence.json) used Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f,
Laser 3214567e49a7c269f30b969994aa3e2fde1541a2, base snapshot 007 and Rust
1.100.1 on arm64 macOS. Builds used the Command Line Tools 26.5 SDK.
The linked modules were current with origin/port/exact3 at aa4e82d684.

* Lean approved 304 of 711 verification checks, 820 of 1,595 release
  checks and 1,887 of 2,696 Wasm checks. Residual checks remain enabled.
* All 64 cases passed on native O3, ASan/UBSan, Pilot and Wasm. The
  independent paths join passed on all three laser test arms.
* All 15 targeted faults and all 75 single-binding substitutions were
  rejected. The probes include the rendered retained accessors, the
  checked root and generation, and the graph method.
* All 26 Forma retention-reuse cases passed. The [public trace](oracle/kept-trace.txt)
  matched the original release library on 30 results with verification
  disabled and the same 30 with it enabled. This includes the full first
  refusal, a design repair and transfer to another session.
* Nine generated comparison groups and three byte entry points covered
  one million cases each. The split per byte entry was 505,718 accepted
  and 494,282 refused. Four overlapping-load sequences matched Rust on
  all 4,627 file, summary and counter comparisons.
* The two mutation tables include 631 samples, 610 refused and 21
  [explained survivors](mutation-survivors.tsv), with no timeouts.
  Of those, 351 are from update 7 and 280 are retained historical
  records. The Kept change reran only the two changed implementations.
  K rejected 12 of 12 slot mutations and 37 of 40 retention mutations.
  Equal assignments, redundant rejection of invalid generations and an
  unreachable first-push failure explain the three surviving trials.
  No test injected allocator exhaustion.
* The unchanged integration run across 33 suites exited 101. Contract
  passed 2,273, failed 118 and ignored two. The separate small-stack
  case aborted with signal 6. All 19 exact-agent-mcp tests passed.
  The overall check exits 1 and preserves the failures.

The [original Rust control](oracle/failures/control.json) reran every
failed name and all eight assigned tests. It reproduced the 118 ordinary
failures at identical panic locations and the same isolated stack abort.
All eight assigned cases passed. There were no missing names or failures
unique to the adapter. This still blocks rung 3.

## Performance and limits

The [first run](bench-kept.csv) and [repeat](bench-kept-repeat.csv)
of warm retained checks gave median adapter/Rust time ratios of
1.072 and 1.166 over 11 alternating pairs each. Repeat ratios ranged
from 0.687 to 1.624. Median peak process RSS was 8.42 MiB for the
adapter and 7.67 MiB for Rust in the repeat. The sample includes the
SDK, syntax and lowering. It cannot isolate the K transfer cost or
establish parity. The current K cursor also refuses further saves
after generation 4294967294.

The [paired trials](research.md) show linear growth on descending
observation inputs. At 80,000 paths K took a median 7.26 ms versus
5.04 ms for shipping Rust. The median paired ratio was 1.44 for
descending and 2.91 for mixed input. In the 16-path nested trial
the Rust allocator recorded 24 requests for 1,252 bytes in the K
adapter and 25 for 1,222 bytes in shipping Rust. The timing ranges
are wide and do not establish parity. Session-wide memory and cost
still need an integrated comparison. Packed storage uses u32 extents.
On overflow the SDK adapter can panic where Rust accepts an allocation.
The shared record and loan tests do not establish full R9, R11 or R12
coverage for the compiler, its callbacks or every public entry.

## Repository validation

The first Kept run exceeded the aggregate 60-second budget.
`npm run check` passed on retry in 45.19 seconds, including all
22 caps cases, issue format and 2,371 references. All 382 CLI test files and four
dependent test files matched the Rust pin byte for byte in both trees.
