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
