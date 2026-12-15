# Operation boundary

| Rust interface | K counterpart | State and owner |
|---|---|---|
| ENVELOPE_VERSION | OP_VERSION | Constant 1 |
| Handler | K function from request to outcome | Operation implementation belongs to the calling crate |
| Arg, Request | op request schema | K stores verb, nullable host and target, flag and argument maps, argv and cwd. Arguments have string, path or integer tags |
| flag, arg, string, path, integer | op_lookup | K checks declaration and type and joins paths. Missing values differ from undeclared keys |
| input | op_input | K orders maps, unwraps arguments and writes JSON |
| Next, Artifact | op next and artifact schemas | K stores argv, why, applicability and path, revision, bytes |
| Outcome, default, new, refused | op_outcome | K selects result, text, findings, next and artifacts, including null on refusal |
| Verdict, of, exit_code, word | op_verdict, op_word | K ranks pass, findings, usage, environment and internal and applies strict warnings |
| every | op_every | K depth-first iteration of consequences |
| Receipt | op receipt schema | K stores tool, version, argv, input and elapsed_ms |
| Envelope, new, Serialize | op_envelope | K orders and deduplicates fixes, derives verdict and exit code, writes the versioned envelope and keeps text separate |

The caller lends input and output buffers. K owns allocations within the workspace
and publishes only successful results. The oracle directory is test scaffolding.
