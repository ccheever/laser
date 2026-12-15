# contract/certify-validator in Laser K

## Interface and ownership

K names use the `cv_` prefix. Schema names denote checked values in the local document store. Fields and variant names follow Rust with its serde renames. Module reexports share the same entries.

| Rust | K counterpart | Owner |
|---|---|---|
| SAFE_INT_MAX, SAFE_INT_MIN | cv_MAX and negative counterpart | K binary64 integral limits |
| VarDomain, LinearIneq | same named schemas | K domain lookup, terms and signed two-limb integers |
| ArithOp, SafeArithCheck | same named schemas and arith | K bound refinement and checked arithmetic |
| SplitRule, CertNode | same named schemas and node traversal | K branch assumptions, stack and rollback |
| Certificate, validate | Certificate schema, validate | K header, premises, step budget and proof rules |
| Validated, ValidationError, Display | obligation and steps_checked or error text | K result publication |

K allocates temporary nodes in an exclusive workspace loan and publishes only the returned output prefix. The caller supplies input bytes, workspace capacity and output storage and releases them after the call. A refusal publishes an error or a status. Retry with fresh loans after a capacity failure. Nothing persists across calls. Rust in `oracle/` is test scaffolding only.
