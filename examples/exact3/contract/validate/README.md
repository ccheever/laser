# Contract lowering validation in Laser K

K accepts a synchronous typed projection of Expanded and Plan, including
the original code bytes. The caller lends immutable inputs and exclusive
workspace and output capacity. K allocates within the loans, resets per
body and publishes ordered verdicts on success. A capacity refusal permits
a fresh retry. A trap discards the attempt. The caller releases backing.

| Rust item | K counterpart | Owner |
|---|---|---|
| BodyVerdict::Validated (body, instructions, dag_nodes), Mismatch (body, detail), Unknown (body, reason) | vl_run result rows | K first error, counts, diagnostic and order |
| PlanValidationReport, verdicts, require_all_validated, mismatches | vl_report | K report and issue selection |
| validate_plan, validate_plan_with_mode | vl_run with sharing enabled or explicit | K plan lookup, AST evaluation, decode, VM and comparison |
| dag::NodeId, DagNode (Number, Str, Bool, None, Unit, Slot, Param, Derive, Resource, Some, Unary, Binary, Concat, Ternary, StdlibCall, List, Record, Field) | K tagged nodes in declaration order | K node storage and identity |
| dag::EffectObs (Send, Command, Refresh), BodyObs (return_val, writes, effects, write_allowlist_ok, instructions, dag_nodes) | K ordered effects and observation rows | K branches, writes, effects and work |
| dag::DagArena, new, hash_cons, created, mk, node | vl_new, vl_mk, vl_node | K session, intern lookup, unshared weights and counts |
| mk_ternary, mk_and, mk_not, merge_writes | vl_ternary, vl_and, vl_not, vl_merge | K folding and ordered join |
| structurally_equal | vl_compare | K comparison priority and mismatch text |

Run ./check.sh for correctness and ./check.sh bench for paired release samples.

## Boundary and ownership

vl_run accepts the typed projection in oracle/adapter/project.rs. The
first 80 u32 words carry context and input roots. Zero is the absent
handle. Lists store a count and consecutive u32 items. Payload bits of
numbers travel unchanged. K validates text, owns node identity, size
accounting, lookup, evaluation, comparison and error priority. Inputs
are typed values with valid word offsets and disjoint loans. Raw word
graphs with corrupt offsets are outside that contract.

| Operation in cell 64 | Behavior |
|---|---|
| 0 | Validate derives and actions in source order using mode in cell 65 |
| 1, 2 | Select all issues or just mismatches from a supplied report |
| 3 | Resume an arena image and apply node, merge and comparison operations |

The return is the number of published bytes. u32::MAX requests larger
loans and u32::MAX minus one signals an invalid node operation. A failed
attempt may modify the work buffer. Keep the prior image for a retry.
The adapter copies the successful K image through the allocation cursor.
It mirrors K's append log for the lifetime of references from node().
Rust presents the user's BTreeMap and Vec results in the public API.
K selects the IDs, contents, order, counts and diagnostics. Unshared
children must exist when weighted. Shared references use the public ID
even if the child has yet to be constructed.

## Reproduction

Set RUST_TREE to the pinned workspace, with LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR and CARGO_TARGET_DIR from the build environment. Run
`./check.sh` here to join sources.txt, verify both targets, refresh
oracle/vectors.txt, test the K builds and mutations, then run the
unchanged Rust tests in a scratch copy. A failing dependent triggers
a stock control, records both results and exits nonzero. Run
`./check.sh bench` to refresh oracle/bench.csv.

The ordinary check also regenerates all Rust Debug escape boundaries
from the selected rustc and compares them with the committed syntax
table. The K library build itself has no Rust input.

## Timing control

After `./check.sh bench`, use the same Rust executable twice per pair
to estimate timing noise separately. Run the following in Python from
this directory. Both binaries in the main benchmark check their full
answers on each iteration. Only the repeated call loop is timed.

```python
from pathlib import Path
import os,subprocess
exe=Path(os.environ['CARGO_TARGET_DIR'])/('port-'+Path.cwd().name)/'rust'
samples=['round,first_ns,second_ns']
for i in range(7):
    pair=[subprocess.check_output([exe],text=True).splitlines() for _ in range(2)]
    assert pair[0][:-1]==pair[1][:-1]
    samples.append(f'{i},{pair[0][-1]},{pair[1][-1]}')
Path('oracle/noise.csv').write_text('\n'.join(samples)+'\n')
```

## Mutation audit

Run `./check.sh kmutate` for the deterministic sample across all local
implementation files, or pass one filename after `kmutate`. Run
`./check.sh all` for that audit followed by the regular gate. The audit
uses seed 1 and at most 40 faults per file. Each copy joins its own
sources, builds with Lean and forced checks, runs private tests, compares
the committed Rust vectors byte for byte and probes ten smaller word
loans per input. The driver fails on timeouts, an unexpected survivor
or an obsolete equivalence claim. It writes fresh results under
`$CARGO_TARGET_DIR/port-validate/kmutate`.

The per-file TSVs in oracle/kmutate preserve the original samples,
including the survivors found as coverage grew. In recheck.tsv each of
those survivors has a one-based line number in oracle/vectors.txt, a
private test name, or an equivalence explanation in mutation-survivors.tsv.
The explicit mutations in oracle/seeds.json run in the ordinary gate.
Their vector indices in evidence.json are zero-based.

## Scaffolding

These counts exclude generated bindings, vectors and data.

| Source | Lines |
|---|---:|
| Rust reference harvest | 494 |
| Rust timing | 11 |
| Rust Debug table check | 26 |
| Rust projection and forwarding | 560 |
| Python adapter setup | 88 |
| Python checks, replay and mutation audit | 345 |
| Wasm replay | 27 |
| Private K tests | 188 |
| Shell | 15 |
