# Contract certification in Laser K

The public interface uses a synchronous typed projection of Contract data.
The caller lends syntax trees, debug spellings from the syntax dependency
and exclusive storage. K owns logical allocation, work counts, publication
and reset. Only results of successful calls may be read. Retry a capacity
refusal with larger loans. Drop all unpublished storage after a trap.

| Rust item | K counterpart | Owner |
|---|---|---|
| MAX_CERT_STEPS, CHECKER_VERSION | cc_MAX_STEPS, cc_VERSION | K constants |
| CacheKey (ir_digest, claim_digest, step_limit, checker_version) | cc_key | K SHA-256, version and budget |
| CertVerdict::Checked (certificates, vc_nodes_visited, steps_used, cached), Unknown (reason, vc_nodes_visited, steps_used) | cc_run result | K ordered proof bytes or first error and costs |
| CertifySession, Default, new, with_step_limit, step_limit | cc_session, limit argument (zero by default, MAX_CERT_STEPS for new) | K cache in session storage, caller releases backing on drop |
| CertifySession::certify_component_property, certify_property | cc_run, fresh session for one shot | K hit accounting, line order, boot and postconditions |
| requires_discharged | cc_requires | K entry checks, caller search and proof |

Private modules expose these helpers within the joined library.

| Rust helper | K owner |
|---|---|
| farkas::solve_farkas, infer_bounds | cc_solve and cc_infer own elimination rows, weights, work and intervals |
| vc::Res, Env, Meta, Budget, LinForm, add_scaled, cmp_ineq, SymVal | K status, bindings, context, wide forms and comparisons |
| check_supported, const_int, split_conjuncts | K expression traversal |
| BranchState, assume_expr, eval_expr, exec, prove_all, prove, into_cert, pre_state_for_action | K branch snapshots, environments, premises, safe arithmetic, certificates and independent validation |

Run ./check.sh for correctness and ./check.sh bench for paired release samples.

## Boundary and ownership

The adapter packs syntax values without parsing the Contract source again.
It passes the component and property Debug bytes used by the upstream
cache key, scoped operands and view attributes. Rust still formats those
two Debug strings (`format!("{c:?}")`, `format!("{p:?}")`); that is the
one piece of lib.rs Rust owns, and its coverage row is partial for it.
K validates the text, computes both digests, selects and charges the
claims and encodes the certificate in JSON, which the vendored K checker
reads and validates. After the checker accepts it, K publishes the same
certificate as words in field order (strings length-prefixed, integers
little-endian, i128 as 16 bytes, node tags 0 Farkas, 1 Equality,
2 BoolContradiction, 3 SafeArith, 5 FrameOnlyWrites). The adapter only
assembles the public Certificate value from those words; it has no serde.

The caller supplies 80 header words followed by typed rows and lists.
See oracle/adapter/project.rs for the projection. All handles are u32
word offsets. Zero means absent. This interface assumes a typed input,
including valid offsets, and exclusive nonoverlapping loans. It is not
a decoder for arbitrary untrusted word graphs. The entry is cc_run.

| Operation | Inputs starting at cell 65 | Output |
|---|---|---|
| 0 | component, expanded component offset, property name, kind, action, lines, captures, split position, step limit low/high | verdict tag (0 checked, 1 unknown, 2 cached), visit count, 64-bit cost, then the reason or each certificate as words |
| 1 | component, action | requires result |
| 2 | certificate JSON after the header | 0 and `[obligation,steps]` when validate accepts, 1 and the error text when it refuses, the word 0xFFFFFFFE when serde_json would not decode it as a Certificate |
| 3 | same as 0 | verdict on immediate repeat |
| 4 | inequalities, variable and limit at 73 | 0, credit, optional bounds and ordered witness |

Every operation answers `[0xFFFFFFFE, length, message]` where the Rust,
built as cargo test builds it, panics: the solver's debug overflow checks
(`attempt to add with overflow` on a duplicate term, `attempt to negate
with overflow` on an i128::MIN pivot or right-hand side, `attempt to
subtract with overflow` in infer_bounds). K reaches each one in Rust's
order and only where Rust evaluates it; the adapter panics with the
message.

The component is a word handle. Offsets 66, 76 and 77 point into the
borrowed analyze document at the end of the input. They identify the
expanded component, source component and requested action. The component
and property Debug fields end at offsets 72 and 75 in the raw payload.
Each expression line also holds a document offset for its scoped reads.
The caller supplies those syntax fields and no read or write sets. K
selects and traverses the relevant action, computes the sets and checks
the frame through the vendored analyze implementation.

cc_run returns a byte length, u32::MAX to ask for larger workspaces or
0xFFFFFFFD to ask for a larger cache. Initialize the cache with zeros,
preserve its bytes between calls and grow it by keeping the prefix and
zeroing the rest (Vec::resize). The cache is [used, indexed length,
buckets, records..., bucket heads]: the bucket heads sit at the end of the
buffer and K rebuilds them whenever the length changes, so a lookup walks
one short chain (Rust's BTreeMap takes O(log N) comparisons) and growth
costs one pass over the records. Only cc_publish advances the committed
length. On a hit, cc_session copies the original payload, clears both
costs and marks a successful answer cached. A refused attempt can touch scratch and
output. Discard these before retrying. The K solver represents i128 and
u128 with two u64 limbs. It discards overflowing elimination candidates
after charging them.

## Reproduction

Source `~/k-port/env.sh` (LASER, LASER_LEAN_CHECK, K_PIN, the pinned
toolchain), set RUST_TREE to the Rust tree at EXACT3_PIN and
CARGO_TARGET_DIR (and LASER_CACHE_DIR) to scratch directories, then run
`./check.sh` here from any checkout. The K builds from sources.txt and
the committed files alone. The stages, each of which fails the check:

1. every vendored file equals its owner's published file, every vendored
   base file equals the newest snapshot under examples/exact3/base, and
   the debug-escape table equals this rustc for every scalar;
2. Lean verification on native64 and wasm32 and the release build;
3. the stock Rust tests; the vectors harvested from stock Rust must equal
   the committed oracle/vectors.txt, which K replays natively, on wasm32,
   under `laser test` with the private tests, with ten smaller workspaces
   per input, at the smallest workspace pinned in oracle/workspace.txt,
   and against the seeded mutations;
4. the generated differential (oracle/fuzz.rs, below);
5. the crate's Rust tests and exact-session-verify through the adapter,
   plus the public adapter comparison; a failure runs the stock control;
6. the same with the binding answering without calling K (Unknown with an
   empty reason): every public request op must then differ from Rust.

The integration copy gains serde_json only as a dev-dependency, for the
comparison example that reuses the harvest code; the adapter library does
not use it.

The generated differential composes components (number, bool and string
states, persisted state, derives, actions with parameters, requires,
assignments, lets, branches and calls, always/after/clock/frame/legacy
properties, captures, step limits from 0 to usize::MAX) and certifies each
property twice through one CertifySession, so the cache's hits, misses and
growth are compared too. It runs requires_discharged on every action with
requires, corrupts serialized certificates (bit flips, numbers past i128
and u64, strings, duplicated keys, nesting past serde's limit) for op 2,
and sends random linear systems with i128 extremes through Rust's private
solver for op 4. Rust is the dev profile, so its overflow panics are
compared as results. Four seeded shards cover at least a million inputs
per entry; PORT_FUZZ_INPUTS and PORT_FUZZ_SHARDS change that for a
development run, and the check fails below a million. `./check.sh bench` runs
the bounded multiplication workload and writes oracle/bench.csv.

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
loans per input, and runs every other loan at its minimum, one below,
half and zero. A copy that passes all of that then runs the gate's
generated differential against stock Rust (1,000 inputs per entry
from seed 1; PORT_MUTATE_INPUTS changes the count). A mutant that times
out is rebuilt from kmutate's own fault list and rerun once with a
15-minute limit: still unfinished counts as refused (a hang), passing
counts as a survivor. The driver fails on an unexpected survivor or an
obsolete equivalence claim. It writes fresh results under
`$CARGO_TARGET_DIR/port-certify/kmutate`.

The per-file TSVs in oracle/kmutate are the latest run, on compiler
3214567e after the G1 changes, of every file: 391 faults, 374 refused
and 17 survivors, each explained as equivalent in
mutation-survivors.tsv. Each loan other than h is also probed at half
its minimum and at zero, where a mutant must answer correctly or refuse
without trapping. An earlier sample's survivors were
traced to tests and vectors in oracle/kmutate/recheck.tsv (commit
26ccaa895); that file was dropped because its test names and equivalence
claims no longer match these sources, and it is kept only in git history.
The explicit mutations in oracle/seeds.json run in the ordinary gate.
Their vector indices in evidence.json are zero-based.

## Scaffolding

These counts exclude generated bindings, vectors and data.

| Source | Lines |
|---|---:|
| Rust reference harvest | 648 |
| Rust generated differential | 765 |
| Rust timing | 16 |
| Rust Debug table check | 26 |
| Rust projection and forwarding | 625 |
| Python adapter setup | 142 |
| Python checks, replay and mutation audit | 500 |
| Wasm replay | 27 |
| Private K tests | 553 |
| Shell | 21 |
