# Contract CLI symbols after Update 7

Keep shipping Rust. All seven files have rung 2 evidence. Five still
depend on upstream producers. The full Cargo suites agree on every
named outcome, including 116 failures. Rung 3 remains blocked.

| Highest rung | Complete source | Partial source | Replayed test | Partial test |
| --- | ---: | ---: | ---: | ---: |
| 1 | 0 | 0 | 0 | 0 |
| 2 | 1 | 4 | 1 | 1 |
| 3 | 0 | 0 | 0 | 0 |
| 4 | 0 | 0 | 0 | 0 |

The seven files have 4,335 physical lines. The lead's ledger counts
the final empty segment, giving 4,342. See coverage.csv in
laser/examples/exact3/contract/cli/symbols. All paths below are
relative to that directory.

## What moved

Only tests/it/symbols.rs rose from partial to replayed. Each of the 42
named cases ran separately. oracle/case-index.json connects their inputs
to 225 captured projection calls and 32 child commands. K now decodes
stdin, editor mode, name selection, literal names, usage and help for
replay. The shipped command and live test frontend still run in Rust.
The bounded element writer remains the sole complete source file.

K also took over work in four partial source files. A shared K binding
record and arena replace the Rust namespace and ID indexes. K resolves
ambiguity, repeated IDs and lexical shadowing. It extracts spelling and
writes revised suggestions and related notes. It orders and deduplicates
shape bodies and selects the last replacement. It compares checker error
IDs, text and spans to choose whether to keep, restore or retry an edit.
Rust still supplies syntax, scopes, checked types, effects and diagnostic
data. It edits the file and invokes the checker.

## Verification

Both full runs used Laser 3214567e49a7c269f30b969994aa3e2fde1541a2
and Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f with rustc 1.100.1.
The initial ./check.sh failed on matching Cargo failures. It recorded
827 Lean approvals, 560 residual checks, 509 tests per native arm and
508 Wasm cases. The full run after the changes recorded these results.

* Native and Wasm release builds succeeded. Lean approved 985 of 1,610
  sites and left 625 runtime checks.
* Optimized native, ASan/UBSan with forced checks and Pilot each passed
  804 tests including one private check. Wasm and the native adapter
  each matched all 803 fixed vectors. The 295 new vectors cover 51
  argument cases, 120 lookups, 24 messages, 60 shape cases and 40 retries.
* All 15 exports passed one million generated native comparisons each.
  The inputs are typed projections. The harness uses original Rust
  methods where available and reference expressions for isolated
  choices. This leaves whole source queries unproven.
* Fifteen separate projection programs rejected all 30 attempts to skip
  a binding or discard its answer. These controls exercise the live
  adapter boundary. The full Cargo builds use the ordinary bindings.
* The checks refused 434 of 441 seeded changes. Seven equivalence
  arguments are in mutation-survivors.tsv. Unchanged inputs retained
  their pinned sweeps. New sweeps used kmutate --fast with at most
  40 changes and two jobs per file.
* All five dependency examples passed. They were rerun separately
  after the integration merge supplied graph and driver entry points.

Both locked offline Cargo suites passed 2,295 tests including 19 in
exact-agent-mcp, failed 116 and ignored two. Both exited 101. All 2,413
named outcomes matched. The assigned results were 42/42 symbols and
14/16 visible_fields. At visible_fields.rs line 626 the placeholder
test expected rejection and got a plan. At line 46 boot refused an
unrepresented style.background_image alternative. The other 114
failures are outside this assignment.

The differential run initially returned zero for matching failures.
I restored the original final Cargo rejection and reran that gate on
the full recorded results. It reported
`rung 3 blocked by Cargo failures, see oracle/*.log.gz`. Six changes
to the recorded adapter outcomes also failed the comparison. The
expensive builds and suites ran once for this coverage change. See
evidence.json and oracle/{stock,adapter,focused,capture}.log.gz for
commands, failure names and output. The first unoptimized stock run
aborted with `fatal runtime error: stack overflow, aborting` in
stack_depth. See oracle/unoptimized.log.gz. The paired runs used test
opt-level 1 for contract, contract-syntax, contract-analyze and
contract-lower. No Rust test assertions changed.

## Remaining work

| File | Physical lines | Missing capability |
| --- | ---: | --- |
| src/symbols.rs | 1,322 | One revision of authored, expanded and checked documents from the driver with effects and diagnostics |
| tests/it/visible_fields.rs | 630 | An executable compiled plan for Runner::boot |
| src/symbols/hints.rs | 376 | Authored handler ancestry and lexical shadows through expansion |
| src/symbols/types.rs | 243 | Checked member types by occurrence and scope |
| src/symbols/partial.rs | 223 | A fresh declaration check after an exclusion |

Start with the driver and graph handoff in NOTES.md. The graph still
requests an authored walk. The driver requests stages 12 and 11 before
publishing a plan. See BLOCKERS.md and repro/ for each dependency.
Packets must fit a single u32 loan. Packing can panic beyond this limit.
Repeated lookup packing and reverse-order shape insertion can cost
quadratic time.

## Performance and repository checks

Fifteen rotated pairs measured 100 projections of 32 elements per
sample. Against optimized Rust, K including packing had a median time
change of −31.03% with fourth and twelfth ordered changes of −58.15%
and −27.30%. The Rust repeat varied from −41.61% to +19.36% on the same
measure. Peak process RSS was 3,833,856 bytes for Rust and 3,768,320
for K including packing. The noise and missing full-query measurement
leave parity unresolved. See bench.json and research.md.

The combined npm run check passed all seven budget categories and
timed out. The final run reported ETIMEDOUT for caps tests, issues
and LLP references, then `Gate exceeded its 60-second budget.` and
`4 check(s) failed in 60.01s.` Separate runs passed all 22 caps tests,
issue formatting and the reference check over 337 documents and 2,475
references in 74,470 files, with zero errors and zero unchecked.
