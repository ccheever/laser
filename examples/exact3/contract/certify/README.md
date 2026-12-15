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
cache key, scoped operands and view attributes. K validates text, computes
both digests, selects and charges the claims, and encodes the complete
certificate in JSON. The vendored K checker reads that encoding before
publication. Rust converts published bytes into the external Rust
Certificate shape with serde_json. The checker and solver run in K.

The caller supplies 80 header words followed by typed rows and lists.
See oracle/adapter/project.rs for the projection. All handles are u32
word offsets. Zero means absent. This interface assumes a typed input,
including valid offsets, and exclusive nonoverlapping loans. It is not
a decoder for arbitrary untrusted word graphs. The entry is cc_run.

| Operation | Inputs starting at cell 65 | Output |
|---|---|---|
| 0 | component, expanded root, property name, kind, action, lines, captures, split position, step limit low/high | verdict tag, visit count, 64-bit cost and length-prefixed UTF-8 fields |
| 1 | component, action | requires result |
| 2 | independent checker fixture after the header | diagnostic |
| 3 | same as 0 | verdict on immediate repeat |
| 4 | inequalities, variable and limit at 73 | credit, optional bounds and ordered witness |

cc_run returns a byte length or u32::MAX for capacity refusal. Initialize
the cache with zeros, preserve its bytes between calls and grow by copying
the used prefix. Only cc_publish advances the committed length. On a
hit, cc_session copies the original payload, clears both costs and marks
a successful answer cached. A refused attempt can touch scratch and
output. Discard these before retrying. The K solver represents i128 and
u128 with two u64 limbs. It discards overflowing elimination candidates
after charging them.

## Reproduction

Set RUST_TREE to the pinned workspace and use the pinned LASER,
LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR. Run
`./check.sh` here. It builds K from sources.txt without generating any
K logic from Rust. It also regenerates oracle/vectors.txt from the
reference tests and examples. The integration copy retains the public
Rust types and tests. Only the copy gains the serde_json dependency.
A nonzero dependent result triggers the stock control and a nonzero exit.
The evidence includes both sets of diagnostics. `./check.sh bench` runs
the bounded multiplication workload and writes oracle/bench.csv.

Scaffolding outside the port includes 282 lines of Rust harvesting, 16
of timing, 392 of Rust projection and forwarding, 84 of Python adapter
setup, 216 of Python orchestration and replay, 27 of Wasm replay and
7 of shell. These counts exclude generated bindings, vectors and data.
