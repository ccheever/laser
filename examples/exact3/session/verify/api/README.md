# session/verify/api in Laser K

## Interface and ownership

K names use the `sv_` prefix. Schema names denote checked values in the local document store. Fields and variant names follow Rust with its serde renames. Module reexports share the same entries.

| Rust | K counterpart | Owner |
|---|---|---|
| Fact, ALL, name, Display | Fact schema and fact | K V4 order and names |
| Merge, Walked, Display, Evidence, of, kind | Merge, Walked, evidence, walk_display | K merge, cut, degradation and evidence tags |
| Never, Proof, Proved | no constructor or wire tag | K excludes impossible evidence |
| Validation, termination, frame, linear_cert, vm_lowering, validator | validator | K closed validator names |
| Counterexample, replayed, Replayed, observed, with_test_contract | replay, observed, attach | K compares state keys, recorded sequences, observations and checkpoints |
| Outcome, Claim, held, refuted, unknown, authored, assuming | claim and outcome constructors | K joins validated outcome, detail and ordered assumptions |
| Claim::fact, outcome, assumes, detail, verdict, Display | named fields, claim_display | K immutable claim and formatter |
| Scope, as_str, DeferredObligation, VerifyInvocation, GameArchLeg | same named schemas and scope strings | K validated options and ordered lists |
| ExecutionOutcome, CoverageOutcome | execution and coverage fields | K independent verdict axes |
| Receipt, new, with_properties, with_scope | receipt with optional scope, properties and deferred obligations | K validates multiplicity, orders facts, counts both lists |
| host_unavailable, for_game_lane | unavailable, game | K creates seven claims and host or digest evidence |
| scope, deferred_obligations, execution, coverage, claims, verdict, world, properties, claim, exit_ok, Display | named fields, V4 index, exit_ok, display | K canonical receipt, lookup, exit and rendering |

K allocates temporary nodes in an exclusive workspace loan and publishes only the returned output prefix. The caller supplies input bytes, workspace capacity and output storage and releases them after the call. A refusal publishes an error or a status. Retry with fresh loans after a capacity failure. Nothing persists across calls. Rust in `oracle/` is test scaffolding only.
