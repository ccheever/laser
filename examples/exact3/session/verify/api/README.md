# session/verify/api in Laser K

## Interface and ownership

K names use the `sv_` prefix. Schema names denote checked values in the local document store. Fields and variant names follow Rust with its serde renames. Module reexports share the same entries.

| Rust | K counterpart | Owner |
|---|---|---|
| Fact, ALL, name, Display | sv_fact and sv_fact_id | K V4 order and names |
| Merge, Walked, Display, Evidence, of, kind | sv_walk, sv_evidence, sv_provenance | K merge, cut, degradation and evidence tags |
| Never, Proof, Proved | no constructor or wire tag | K excludes impossible evidence |
| Validation, termination, frame, linear_cert, vm_lowering, validator | sv_validator and sv_validator_id | K closed validator names |
| Counterexample, replayed, Replayed, observed, with_test_contract | sv_replay with optional observations and test | K compares state keys, recorded sequences, observations and checkpoints |
| Outcome, Claim, held, refuted, unknown, authored, assuming | sv_claim with a verdict tag | K joins validated outcome, detail and ordered assumptions |
| Claim::fact, outcome, assumes, detail, verdict, Display | named fields and sv_claim with display | K immutable claim and formatter |
| Scope, as_str, DeferredObligation, VerifyInvocation, GameArchLeg | sv_scope, sv_receipt, sv_dispatch and sv_game | K validated options and ordered lists |
| ExecutionOutcome, CoverageOutcome | execution and coverage fields | K independent verdict axes |
| Receipt, new, with_properties, with_scope | sv_receipt with optional scope, properties and deferred obligations | K validates multiplicity, orders facts, counts both lists |
| host_unavailable, for_game_lane | sv_game in both modes | K creates seven claims and host or digest evidence |
| scope, deferred_obligations, execution, coverage, claims, verdict, world, properties, claim, exit_ok, Display | named fields, V4 index, sv_exit_ok, sv_verdict and sv_receipt with display | K canonical receipt, lookup, exit and rendering |

## Calling K

`sv_run(t: Slice[u8], edit s: Slice[u32], edit tmp: Slice[u8], edit d: Slice[u8]) -> u64`

The caller lends UTF-8 JSON bytes in `t` and three disjoint, exclusive buffers. K validates UTF-8, allocates a flat tree in `s`, runs the operation and counts output bytes even after `d` fills. A zero return rejects the input. All one bits mean the workspace ran out. Otherwise subtract one for the required byte count, including for domain errors. Publish that many bytes of `d` only if they fit. On shortage discard the entire attempt and retry with larger buffers. On a trap discard the attempt with unknown charge. The caller accounts for the call and releases all buffers. K retains no references or heap state.

Use `op` with `walk`, `evidence` or `claim` and a nested `value`, or supply top-level fields for `invocation`, `replay`, `receipt`, `unavailable` and `game`. The last two construct an intermediate receipt in `tmp`. The `display` flag selects text and `exit` requests the receipt exit decision. Read immutable fields from the published JSON. For example, the claims array is indexed in Fact order. The scalar `sv_evidence` returns 0 for an invalid merge, 1 for exhaustive evidence and 2 for tested evidence.

The integration adapter retains Rust public types, field accessors and generic value packaging. The caller supplies equality of opaque observations for `observed<T: Eq>`. K checks input sequences, state keys, observations and the attached contract before publication. Test-only deserialization marshals checked values back into the API.

## Reproduction

```bash
source /home/ccheever/k-port/lanes/api-small/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/session/verify/api"
./check.sh
./check.sh bench
```

The check joins K modules in the order in `oracle/check.py`, regenerates the Rust vectors offline, compares them with `oracle/vectors.jsonl` and writes `evidence.json`. Each vector stores the input object and the exact answer string or null. Use the generator in `oracle/cases.py` for examples. The native, Wasm, three-arm, mutation and integration runs use the lane scratch tree. The independent bench command times the first vector and leaves evidence unchanged.

The harness has 765 source lines directly in `oracle/`. The integration adapter has 176 in `oracle/adapter/`. These physical counts include Python, JavaScript and Rust, excluding manifests, lockfiles, generated bindings, data and the 7-line shell launcher. None count toward coverage. Rust and serde run in the test scaffolding. K implements the concrete wire formats used here.

The dependent currently exits 101. The check automatically reruns the failing tests against stock Rust. After a full run, `./check.sh stock` repeats that control alone. See research.md for the six failures.
