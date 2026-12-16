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
| dag::DagArena, new, hash_cons, created, mk, node | vl_run (new), vl_resume, vl_new, vl_mk, vl_node | K session kept in the adapter's loan between calls, intern lookup, ID index, unshared weights and counts |
| mk_ternary, mk_and, mk_not, merge_writes | vl_ternary, vl_and, vl_not, vl_merge | K folding and ordered join |
| structurally_equal | vl_compare | K comparison priority and mismatch text |

Run ./check.sh for correctness and ./check.sh bench for paired release samples.

## Boundary and ownership

vl_run accepts the typed projection in oracle/adapter/project.rs. The
first 80 u32 words carry context and input roots. Zero is the absent
handle. Words 32 to 59 are unused. After a failed allocation vl_alloc
latches word 2 and returns 32, and the run ends in a refusal whatever
is written there. Lists store a count and consecutive u32 items.
Payload bits of numbers travel unchanged. K validates text, owns node identity, size
accounting, lookup, evaluation, comparison and error priority. Inputs
are typed values with valid word offsets and disjoint loans. Raw word
graphs with corrupt offsets are outside that contract.

| Operation in cell 64 | Behavior |
|---|---|
| 0 | Validate derives and actions in source order using mode in cell 65 |
| 1, 2 | Select all issues or just mismatches from a supplied report |
| 3 | Resume an arena image and apply node, merge and comparison operations |

The return is the number of published bytes, or u32::MAX to request
larger loans. Where the Rust panics (an index past the arena, a string id
past its pool, a malformed opcode operand, `created` past usize, a body
range outside the code), K answers the status u32::MAX followed by the
panic's text, which the adapter raises with panic!. Node ids are 64-bit
(two words) end to end. A failed vl_run attempt may modify the work
buffer.

DagArena::new builds the empty arena with vl_run (operation 3, no
command). Every later call goes through vl_resume, which takes the
workspace that holds the arena (ending at word 1) and a request of 80
header words, of which 63 to 68 are read, followed by rows addressed
from word 1 (Tape's origin) and their strings. The top 80 words keep
the header while it runs. After a refusal, a malformed request
(4294967294) or a request that pushes no node (node,
structurally_equal, a shared hit), the nodes the call pushed leave the
hash chains and the header returns, so the arena is as it was; only a
hash table the call grew stays, with the words it took. The adapter
therefore builds its request again from word 1 on every attempt and
grows its loans without copying the arena. Word 6 holds the address of
an index from node ID to handle and word 20 its capacity, doubled when
full; plan validation keeps no index. Shared nodes hang from word 21
hash buckets at word 8 (257 at first, 2n+1 once there are two nodes a
bucket); node word 6 keeps the hash. Each call costs the size of its
request, not of the arena (audit G2; oracle/dag_growth.rs).
The adapter mirrors K's new nodes for the lifetime of references from
node().
Rust presents the user's BTreeMap and Vec results in the public API.
K selects the IDs, contents, order, counts and diagnostics. Unshared
children must exist when weighted. Shared references use the public ID
even if the child has yet to be constructed.

## Reproduction

Source `~/k-port/env.sh` (LASER, LASER_LEAN_CHECK, K_PIN, the pinned
toolchain), set RUST_TREE to the Rust tree at EXACT3_PIN and
CARGO_TARGET_DIR (and LASER_CACHE_DIR) to scratch directories, then run
`./check.sh` here from any checkout. The K builds from sources.txt and
the committed files alone. Each stage fails the check:

1. every vendored file equals its owner's published file (syntax, plan),
   every vendored base file equals the newest snapshot under
   examples/exact3/base, and the Debug escape boundaries regenerated from
   this rustc equal the committed syntax table for every scalar;
2. Lean verification on native64 and wasm32 and the release build;
3. the stock Rust tests; the vectors harvested from stock Rust (fixtures,
   DAG reproductions, pool and table panics, and programs compiled by the
   real Contract compiler) must equal the committed oracle/vectors.txt,
   which K replays natively, on wasm32, under `laser test` with the
   private tests, with ten smaller workspaces per input, at the smallest
   workspace pinned in oracle/workspace.txt, and against the seeded
   mutations;
4. the generated differential (oracle/fuzz.rs): components composed from
   the grammar the validator reads, compiled by the real compiler, run
   unchanged and with their plans corrupted (bytecode bits and bytes,
   operands, string and type pools, write sets, body ranges and slots),
   in both modes, plus the report selections. Results, refusals and the
   text of Rust's panics are compared byte for byte; four seeded shards
   cover at least a million plans and the check fails below that;
5. the crate's Rust test and exact-session-verify through the adapter,
   plus the public adapter comparison; a failure runs the stock control;
6. the same with the binding answering without calling K (an empty
   report): every public request op must then differ from Rust.

Run `./check.sh bench` to refresh oracle/bench.csv.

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
implementation files, or pass one filename after `kmutate`; run
`./check.sh` first, since the audit uses the generated differential it
builds. Run `./check.sh all` for the audit followed by the regular gate.
The audit uses seed 1 and at most 40 faults per file. Each copy joins its
own sources, builds with Lean and forced checks, runs the private tests,
compares the committed Rust vectors byte for byte, requires each answer
at the vector's smallest workspace (oracle/workspace.txt, which the gate
regenerates from the reference K and compares) and probes ten other word
loans per input, and runs d at its minimum, one below, half and zero.
A copy that passes all of that then runs the gate's
generated differential against stock Rust (20,000 plans
from seed 1; PORT_MUTATE_INPUTS changes the count). A mutant that times
out is rebuilt from kmutate's own fault list and rerun once with a
15-minute limit: still unfinished counts as refused (a hang), passing
counts as a survivor. The driver fails on an unexpected survivor or an
obsolete equivalence claim. It writes fresh results under
`$CARGO_TARGET_DIR/port-validate/kmutate`.

The per-file TSVs in oracle/kmutate are the latest run, on compiler
3214567e after the arena rewrite, of every file: 328 faults, 320
refused and 8 survivors, each explained as equivalent in
mutation-survivors.tsv. An earlier sample's survivors were
traced to tests and vectors in oracle/kmutate/recheck.tsv (commit
8bfb84554); that file was dropped because its test names and equivalence
claims no longer match these sources, and it is kept only in git history.
The explicit mutations in oracle/seeds.json run in the ordinary gate.
Their vector indices in evidence.json are zero-based.

## Scaffolding

These counts exclude generated bindings, vectors and data.

| Source | Lines |
|---|---:|
| Rust reference harvest | 904 |
| Rust generated differential | 510 |
| Rust timing | 11 |
| Rust Debug table check | 26 |
| Rust projection and forwarding | 609 |
| Python adapter setup | 142 |
| Python checks, replay and mutation audit | 500 |
| Wasm replay | 27 |
| Private K tests | 201 |
| Shell | 21 |
