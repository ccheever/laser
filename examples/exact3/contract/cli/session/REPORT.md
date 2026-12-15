# Incremental session ownership pass

**Keep shipping Rust.** No rows advanced. The four partial source rows
total 1,045 lines at rung 2. The 473-line test row is replayed at rung
0. Rungs 1, 3 and 4 have zero rows as their highest rung. Seven original
cases exercise behavior and one scans staged source. All eight passed
natively. The complete applications have no three-arm K replay and
the full CLI gate remains red.

## What moved and what still blocks completion

| Rust source | Lines | New K responsibility | Remaining boundary |
|---|---:|---|---|
| session.rs | 390 | Sorted overlay ranges and bytes, snapshots, observation frames, compile flags and graph tail selection | Capturing callbacks borrowing live session and driver values |
| retained.rs | 264 | Design parse order, path bytes in source order, verification byte comparison and first refusal | Typed checker projection including private Shapes state, Debug formatting and lower captures |
| cache.rs | 248 | CliFileLoad state, traversal setup, path lookup through data publication and lease transfer selection | Shared parser objects, Arc lifetimes and File.remap_source_id |
| cx.rs | 143 | OS request sequence, path joins, key comparisons and search of current resolver keys | Mutable BTreeMap required by ResolveInputs and edits, plus ActivePolicy |

See [coverage](coverage.csv), [reproducers](BLOCKERS.md) and the
[research notes](research.md). The Rust adapter remains substantial.
The lane rules left Astra 6.3, Fable and Neon seats open.

## Verification

The [pre-edit run](oracle/baseline.json) and [current evidence](evidence.json)
use Laser 335a4d4504eec71fe52b2eec6c4cfcbad0c7b039 and Exact3
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f with Rust 1.100.1 on arm64
macOS and base snapshot 006. The compiler environment and compiler-pin
agree with update 6.

* Lean approved 240 sites with 270 residual in the session module,
  513 with 363 residual in the release library, and 1,394 with 386
  residual in the Wasm replay. Residual checks remain enabled.
* 48 direct cases passed on native O3, ASan/UBSan, Pilot and Wasm.
  The paths join passed separately on all three native test arms.
  K-only replay also passed with an absent Rust source tree.
* One million generated pairs exercised path order, interning, overlay
  storage, key formation and observations. The three cache entry points
  each agreed with SHA-256 and UTF-8 on 505,718 accepted and 494,282
  refused inputs. This checks byte admission independently of the
  parser. No floating parameters occur in these entry points.
* The suite rejected 12 targeted K mutations and 38 binding bypasses.
  The additional staged inventory check covers 43 call sites. The
  [new mutation sample](oracle/failures/ownership-mutations.tsv)
  rejected 208 of 213 after follow-up. The earlier sample rejected
  316 of 320. The samples overlap. See mutation-survivors.tsv.
* Two sets of 11 alternating pairs gave median K/Rust ratios of 1.654
  and 1.615 on interned IDs. Including path conversion, the ratios
  against shipping Rust were 1.064 and 2.022. K plus conversion requested
  1,252 bytes per turn against 1,222 for Rust. Scheduling noise and
  unmeasured driver costs prevent a parity claim.

## Integration

The 33 target summaries and every failed or aborted name matched the
pre-edit run. The CLI passed 2,273, failed 118 and ignored two. Another
case, stack_depth::deep_whens_fit_a_small_stack, aborted with signal 6.
All 19 exact-agent-mcp cases passed. The six failing targets were
compile_cost (1), it (109), llp1248_wave1 (1), pages (1), ported (2)
and vnext (4). Cargo exited 101. The runner isolates the stack case
and preserves its failure.

## Repository checks

The combined npm check hit the 60-second budget. All four components
passed separately, covering seven budget categories, 22 caps tests,
issue formatting and 2,169 references in 328 LLP documents across
49,174 files. See oracle/failures/repository.txt for timeout output.

## Unmodified Rust control

The [control](oracle/failures/control.json) reran all eight assigned
cases and all 119 unsuccessful names on a separate copy of the pin.
The eight passed. Every ordinary failure reproduced at the same panic
location. The isolated stack case also aborted with signal 6. No case
was missing or failed only in the adapter. Cargo exited 101 in this
control too. The control covers those 127 cases only. Compare the
[staged](oracle/failures/integrated.txt) and [unmodified](oracle/failures/control.txt)
excerpts. Matching failures do not establish full equivalence.
