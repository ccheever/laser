# Laws: the turn laws and the dependency gate

Run `./laws/check.sh` from the core directory with the environment in the
[crate README](../README.md). It writes `evidence.json`.

The group covers five Rust test files:

- `tests/turn_laws.rs`, with `turn_laws/generator.rs` and `turn_laws/host.rs`;
- `tests/turn_laws/seeded.rs`, compiled into the library's unit tests
  (`src/lib.rs`, `mod turn_laws`);
- `tests/dep_gate.rs`.

## What K owns

Nothing new. The group has no K source. Its files are tests, and they stay
Rust and stay the oracle (`replayed` in `coverage.csv`). What the group
adds is evidence: these tests run unmodified while K owns the state of
every other group at once.

## What the check does

`oracle/check.py`:

1. Copies the tree to scratch and applies each group's
   `oracle/adapter/setup.py` in `GROUPS.tsv` order: fonts, order, style,
   protocol, geometry, fields, demand, layout, scene, keyed, session and
   isolation. Storage has no adapter of its own. The lead group's overlay
   is not applied. Its adapter (`oracle/adapter/run.sh`) builds a separate
   bridge with an owner type and its own glue, beside an index bridge.
   [inferred] Those bridges would define C symbols the join also defines,
   and combining them is not attempted here. The crate's tests and the
   dependents' sources are checked unchanged.
2. Joins every group's K into one unit (`join.production()`), verifies it
   with Lean, and builds its native ABI. The bridge is instrumented so that
   each K function's calls are counted.
3. Runs the unmodified tests of exact-core (the laws among them), the SDUI
   host, exact-core-plan (`hello`), exact-core-layout (`fresh`) and
   exact-core-engine. Exact-core-engine runs its library and every test
   target but `contract`, which does not compile on the unmodified tree.
4. Audits the run. The turn laws, the seeded laws and the dependency gate
   must pass. Every K function that a group's own check requires of
   exact-core must have run here.
5. Takes, for each group, the first seed of its `seeds.tsv` that the join
   holds once. It rebuilds the bridge with that mutation and reruns
   `tests/turn_laws.rs`. A seed the laws refuse goes in `mutations`, one
   they let pass in `mutations_not_refused`. The laws are not expected to
   reach every branch of every group, so a seed they let pass does not
   fail the check.

Two setups and the demand and layout adapters each add the same helper
when they run alone: the named styles' link field (fonts and style) and
the touch stamp's K conversions (demand and layout). Each setup adds the
helper only if it is absent, so the adapters compose on one tree.

## Evidence weak points

- The lead group's Rust bodies (the 2D window, table work, actions and the
  codec's index) stay Rust in this run. The root check's integrated
  adapter covers them on their own.
- The laws find their sequences through the generator's seeds. A K defect
  that those sequences do not reach passes them. Step 5 measures how many
  of the groups' seeds the laws refuse.

## Result

The run recorded in `evidence.json` took 35 minutes. It applied all twelve
adapters, including the geometry adapter's computed-style row and the
protocol adapter's K journal, with layout's row state as the journal's
tag 18. Lean approved 4,004 of the join's sites, with 3,867 residual. Exact-core passed
233, the SDUI host 17, exact-core-plan 186, exact-core-layout 6 and
exact-core-engine 248. The laws passed 28 tests: 20 in `turn_laws`, 7 in
`dep_gate` and the seeded test. The laws refused 2 of the 12 seeds (order
and scene) and let 10 pass.
