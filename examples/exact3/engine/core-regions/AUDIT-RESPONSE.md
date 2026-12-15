# Response to the independent audit of core-regions

The original verdict was **REFUTED**. The new [coverage](coverage.csv)
retains four partial rows and lowers two rows to rung 2. This is an
experimental adapter pending independent review. Shipping Rust stays
in place.

Commit `97e854601` adds the failing cases before the implementation
changes in `bf791a323`. Against the previous K, the isolated tests
`wide_branch`, `full_node`, `wide_1` and `wide_2` each reported
`"ok":false,"passed":0,"failed":1`. Run [check.sh](check.sh) to retest
the fixes, regenerate the pinned Rust vectors and replay them through
the adapter. The [README](README.md) describes the environment. The
[evidence](evidence.json) separates original Rust tests, differential
cases, generated inputs and mutation replays.

## F1 · Branch containment

[forest.lsrk](forest.lsrk) now budgets a descent and return per arm
in addition to the edge allowance. Empty arms still cost both steps.
The [private test](oracle/private.lsrk) `test_cr_wide_branch` checks the
10-arm control, the exact 11-arm graph with node 99 last, and missing
node 98. Restoring the former budget fails its seed. The Rust
`leaf_descent` case in [vectors.rs](oracle/vectors.rs) also drives
`prepare_leaf_plan` through a nested branch, with and without external
reads. This reaches `cr_contains` and `cr_external` in the differential
adapter. Those bodies have rung 2 evidence.

## F2 · Maximum node ID

[mounted.lsrk](mounted.lsrk) stores every u32 node ID. Lookup returns
zero for absence and the ID plus one in a u64 for presence. A separate
lookup supplies the control ID. `test_cr_full_node` mounts
`NodesId(u32::MAX)` at initial slot zero and expects 4,294,967,296 on
the wire. Both copies of the Rust example check the public lookup.
The corresponding seed restores rejection of that node.

## F3 · Kept ordinals

[lib.lsrk](lib.lsrk) uses two u64 words per occupied count bucket, one
for the key span and one for the count. [The adapter](oracle/adapter/lib.rs)
reserves space for 20 digits and both delimiters. The `wide_1` and
`wide_2` vectors exercise a nonunique kept key and two copies of "a".
The returned identities are `d4294967296:s:a` and `d4294967297:s:a`.
The adjacent cases cover the lower neighbor, a leading plus, the last
successful increment pair and an out-of-range decimal prefix. The Rust
example checks both overflow sites with a kept ordinal of u64::MAX or
u64::MAX minus one. K returns -4 and the debug adapter raises the same
checked-add panic. The comparison targets 64-bit Rust with overflow
checks. Release wrapping on overflow remains outside this claim.

## F4 · Surviving seeds

[mutations.tsv](oracle/mutations.tsv) reintroduces both versions of
M2's obsolete 32-bit cut-off against the new increment guard. The wide
vectors reject both. `test_cr_trim_budget` first mismatches the prefix,
then matches at the front trim and checks the charge and response at
67,108,864 and 67,108,865 bytes. Removing the trim clause as in M7
fails this test. Each mutation runs its assigned case in isolation.

## F5 · Site indexing and named events

The sorted vector and its suffix shifts are gone. K maintains a
compressed binary trie keyed by the 64-bit slot and generation. Masks
strictly decrease, bounding a lookup by 64 branch decisions. Insertion
walks at most twice and copies one triple per split. Rust provides
growable backing. The descending case inserts 4,096 sites through
Rust and the adapter. K replay also checks a 64-site descending sequence.
`test_cr_mut_mounted` covers replacement, capacity and invalid links.

**mounted.rs stays partial at rung 2.** [named.rs](oracle/adapter/named.rs)
calls Rust `PlanShapes::shape` to validate the complete type graph,
including cycles, unvisited option children and field name bounds.
One detail of the finding differs at the pin. Rust preserves duplicate
declared names. The [standalone Rust probe](repro/plan_shapes.rs)
checks both copies survive, then checks a bad name reference and a cycle
through an option. Copy it into the pinned crate's examples directory in
a disposable checkout and run
`cargo run --offline --locked -p exact-core-regions --features app-modules --example plan_shapes`.
See `js/value/src/lib.rs` lines 236–262 and 403–420 for the distinct
shape construction and member-count checks.

K parses the envelope and JSON and emits typed constructors. The named
event path is only exercised by the app-modules example. The generated
record case `record_oracle` and its seed now exercise `cr_member`.

## F6 · Integrated reach and skipped K

**template/components.rs stays complete at rung 2.** The unchanged
suites never call `cr_component_fills`. The [function table](functions.csv)
lists each stage separately. `cr_survivor` is internal to K and
`cr_gated_render` is a private replay helper. Neither is exported.
F1 adds the two missing real adapter calls.

[runtime.py](oracle/runtime.py) instruments the disposable bindings.
It requires a successful return for every export and checks the stages
listed in the committed inventory. It then reruns an observed caller
for each export with an early error before entering K. For each run it
requires a bypass marker, absence of a completed call for that binding,
and failure of the caller. The results cover 70 exports. The unchanged
suites reach 64 of them. The other six have differential evidence only.

## F7 · Compiler identity and portability

[run.py](oracle/run.py) uses the supplied K_PIN or LASER_PIN and checks
the executable SHA-256 before and after the run. It also records the
actual rustc version. A second K build with only LASER_PIN and fresh caches produced the
same compiler identity and Lean counts. Both modes ran from outside a fresh source archive
with the lane variables unset. The second built the committed K with
RUST_TREE unset. Neither mode needs a coordinator manifest.
Both modes check published snapshot bytes. All eight vendored base
files match 006. An extra line in a disposable copy of text.lsrk
stopped the driver before compilation.

## F8 · Generated parser comparisons

[generated.rs](oracle/generated.rs) runs two million seeded rounds per
bytecode predicate, address parser, ordinal parser, event envelope and
JSON preparation path. Of those rounds 1,743,189 reached typed argument
decoding. The driver enforces the million-input floor. Comparisons
include failures, consumed spans, canonical bytes, constructor order,
record names and numeric bits with NaNs compared by class. Rust
serde_json and from_json provide the independent reference. The adapter
uses K for the decoding. This does not establish K ownership of the
plan validator described in F5.

## F9 · Survivor accounting

The two historical runs had 15 and 17 equivalent survivors respectively,
with **18 distinct** equivalences across them. The [third run](mutation-update3.tsv)
sampled 40 changes in each of 14 files. Of 560 changes, 533 failed,
one timed out and 26 survived. Added tests reject ten of those 26.
The other 16 have equivalence explanations. Across all three campaigns
[the ledger](mutation-survivors.tsv) has **19 distinct entries**.
[recheck.py](oracle/recheck.py) replays 109 nonequivalent observations
at 119 candidate token positions. It relocates historical source lines
and maps the retired packed-count refusal to the new full-table guard.
The sampler reports no column. Timeouts are separate from test failures.
