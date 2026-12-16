# Core Tools handoff

The assigned projections are integrated at rung 3. Five source rows
are partial. Two test rows are replayed. A self-contained game
simulation in K is still blocked by the live owners below.

| Highest rung | Files | Assigned Rust lines |
|---|---:|---:|
| 0, 1, 2 | 0 | 0 |
| 3, partial source | 5 | 1,207 |
| 3, replayed tests | 2 | 1,467 |
| 4 | 0 | 0 |
| Total | 7 | 2,674 |

These are physical newline counts. The lead also counts one terminal
empty line per file. No adapter or fixture lines count as ported Rust.

## Results

Compiler 3214567e49a7c269f30b969994aa3e2fde1541a2 and Exact3
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. The complete check ran
before the port changes and again for the revised ledger. The first
run approved 918 sites with 659 residuals per target, exercised 32
direct bindings and passed the original suites. The five new K files
combine operations behind fewer native calls.

* Both release builds passed Lean checks. Each of native64 and wasm32
  had 1,063 approved sites and 776 residuals. The 325-source
  joined Core verified on native64 with 10,135 approved and 8,143
  residual sites. A fresh standalone build with RUST_TREE unset gave
  byte-identical native and Wasm artifacts.
* The original 117 stock observations and 21 private cases passed
  all three Laser arms and release Wasm. Three further selector cases
  passed on both. The five additional programs passed 44 tests on
  all three arms and development Wasm. They reuse some stock inputs.
* All 17 targeted changes failed their tests. The sampled sweeps
  refused 310 of 324 changes directly and four more through the
  selector follow-up. The ten equivalent edits are listed with reasons
  in mutation-survivors.tsv. The ten unchanged programs retained their
  sealed sweeps. Of 74 newly sampled changes, 73 were refused.
* One million generated inputs per selector matched the Rust result
  class, including 437,505 save refusals and all 256 shape tags.
  The same loop compared deep answer bytes, applicable error offsets,
  nested values, component and allocator rows and watch renders. There
  were 551,985 render refusals. Each floating-point width had one
  million raw inputs including both zeros, both infinities, signaling
  and quiet NaN and a subnormal. Rendered bytes and refusals were
  compared. All 1,831 Unicode escape boundaries matched an
  exhaustive scalar scan using the pinned toolchain.
* Unchanged Core tests passed 887 with 19 ignored. Scenario
  passed 68 with none ignored. The stock and adapted probes
  each passed 42 focused tests. All 41 assigned cases
  reached K. 256 seeded live simulations matched on warning and
  watch histories, activity reports and trial outcomes. The separate
  outside-read comparison matched the exact warning including the
  engine site at warn.rs line 134 column 17.
* All 24 binding omission controls and 24 stock substitution
  controls were refused. The latter reject a passing Rust result
  without an observed native call. The binding manifest is independent
  of the adapter source. The repository checks and the group ledger
  audit passed.
* Seven fresh pairs of 10,000 long-prefix clips measured medians of
  11.388 ms for Rust and 177.025 ms for K. The median paired ratio
  was 15.92. Both arms reported 21,504 KiB peak RSS including the
  launcher. The earlier baseline remains in bench.csv and this run
  is in bench-steer.csv. The clip loop itself did not change.

## Ownership and blockers

No row changed rung or reached complete. The lead supplies the parsed
section helper. Group-specific records are defined once and the
manifest supplies them in dependency order. The adapters keep real
simulation loans and convert original Rust values.

| Source | Moved into K in this pass | Why the row remains partial |
|---|---|---|
| diff.rs | Detail assembly, compressed section loans, path and text ranges, error data, id search and section description | Typed retained page comparison and Pending extension decode, equality and Debug still use Rust. |
| watch.rs | Subscription rows, schema and label storage, byte cursors, counts, codec selection, traversal and removal | Live column hooks, lifetime checks and the borrowed RowChange mirror depend on Store. |
| warn.rs | Source and dependency text, held action payloads, resource scan and suppression | The host supplies original static sites, resource encoding and the tied, held and outside-read observations. |
| why.rs | Ordered mark groups, first eight live entities, deadline scope and look lookup | Live iterators and original Rc instance keys still belong to the simulation. |
| order.rs | Trial cursor, paired permutation requests and replay batches | History still owns both private copies, the input payloads and registered Game dispatch. |

[BLOCKERS.md](BLOCKERS.md) links one verified reproducer per source
file and gives the affected line counts. [NOTES.md](NOTES.md) specifies
the live owner bindings requested from the lead. The Rust adapter
is test scaffolding. It is excluded from coverage.

## Failures found during development

The first Core registration failure reported “error: Bun 1.3.14 is
older than the pinned Bun 1.4.5”. The adapter now selects the installed
pinned executable. The first five-file suite reported “test result:
FAILED. 557 passed; 2 failed; 17 ignored”. Both hier::reads failures
identified an extra ("labels", false) in the public free function
inventory. The helper is now parent-visible. The omission probe first
reported “AssertionError: ({'gc_tools_pair_text'}, set())” and now
exercises identity formatting. The generated differential first
reported “UnknownStorage { id: 11865584240307470336, storage: 59 }”.
The oracle now compares that refusal explicitly. See research.md
for the evidence boundaries, earlier harness failures and timing method.

This pass also caught a missing borrow of GcToolsRead, an unsupported
writable record window, a changed mutation fingerprint and a shifted
source location for PresentOutside. The exact failures and fixes
are in research.md. Cargo now warns that the external engine's original
activity grouping helper is unused. It belongs to another group.

## Reproduction notes

Run ./check.sh in the Tools directory with the environment in README.md.
The receipt, mutation records and raw timing pairs are committed with
the implementation. The branch is local.

The committed check runs the main gate, the selector follow-up and
the exhaustive Unicode comparison in sequence. The rejected compiler
probes in repro/ run separately as described in BLOCKERS.md.

An extra git diff --check against the integration branch reported
“trailing whitespace” on 19 stock.tsv rows ending with empty fields
and vectors.py lines 23 and 42. The final tabs are required TSV
delimiters. The two incidental Python spaces remain in the exact
script hashed for the recorded sweeps.
