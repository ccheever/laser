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
| farkas::solve_farkas, infer_bounds | cc_solve and cc_bounds own elimination rows, weights, work and intervals |
| vc::Res, Env, Meta, Budget, LinForm, add_scaled, cmp_ineq, SymVal | K status, bindings, context, wide forms and comparisons |
| check_supported, const_int, split_conjuncts | K expression traversal |
| BranchState, assume_expr, eval_expr, exec, prove_all, prove, into_cert, pre_state_for_action | K branch snapshots, environments, premises, safe arithmetic, certificates and independent validation |

Run ./check.sh for correctness and ./check.sh bench for paired release samples.
