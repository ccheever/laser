# Operation boundary

| Rust interface | K counterpart | State and owner |
|---|---|---|
| ENVELOPE_VERSION | OP_VERSION | Constant 1 |
| Handler | Static calling convention only. Rust owns the function pointer | Operation implementation belongs to the calling crate |
| Arg, Request | OpBinding, OpSelection | Rust lends request fields and ordered rows. K selects arguments by key and checks string, path and integer tags |
| flag, arg, string, path, integer | op_select, op_lookup, op_path | K checks declaration and type and joins paths. Missing values differ from undeclared keys |
| input | op_input | K orders maps, unwraps arguments and writes JSON |
| Next, Artifact | op next and artifact schemas | K stores argv, why, applicability and path, revision, bytes |
| Outcome, default, new, refused | op_outcome | K selects result, text, findings, next and artifacts, including null on refusal |
| Verdict, of, exit_code, word | op_verdict, op_exit, op_word | K ranks pass, findings, usage, environment and internal and applies strict warnings |
| every | op_every, op_visits | K depth-first iteration of consequences |
| Receipt | op receipt schema | K stores tool, version, argv, input and elapsed_ms |
| Envelope, new, Serialize | op_envelope, op_record | K orders and deduplicates fixes, derives verdict and exit code, writes the versioned envelope and keeps text separate |

The caller lends input and output buffers. K owns allocations within the workspace
and publishes only successful results. The oracle directory is test scaffolding.

## Reproduction

Run `./check.sh k` here to verify and build committed K without a Rust
tree. Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR
to absolute paths. Use clang and Node on PATH. Wasm linking and execution
require wasm-ld. Both targets undergo Lean verification even if it is absent.

For `./check.sh` also set RUST_TREE to the Exact3 pin and provide Rust
1.100.1, Cargo with a populated offline cache, Python 3, Git and llvm-ar.
The driver honors CARGO_HOME or uses Cargo's default. It creates private
workspaces under CARGO_TARGET_DIR/exact3-check, resolves the package
subset offline and builds with --offline --locked. It rewrites evidence.json.
Run `./check.sh bench` for paired samples. Shared drivers live under
engine/wire/oracle relative to examples/exact3.

The integration step runs both the adapter and stock control in private
inventories. It compares outcomes by binary and test name, including
the failing cases. A different outcome, missing result or crash fails
the comparison. See integration_comparison in evidence.json and the
two logs under CARGO_TARGET_DIR/exact3-check/op. Matching failures
keep the integration below rung 3.

## Calling convention

A handler accepts a request slice and writes an outcome tuple to caller
storage. Bind a concrete function statically. This crate defines no
handler or dispatch table. Only the adapter preserves a Rust function
pointer type. The operation boundary uses UTF-8 JSON. K canonicalizes
strings, tracks parents, visits children, orders maps and writes records.
The caller supplies typed values, including a Diagnostic projection with
all fields in declaration order. The K reader validates JSON and UTF-8
and assumes the schema of those pretyped values, as does the Rust API.

Pass op_run a mode, strict flag, input and lookup key, plus distinct
buffers. For n input bytes, lend n bytes for normalization, 4(n+1) u32
words for tokens and n+4 words for order. The adapter lends 8n+256
bytes for output. Zero means malformed input, u32::MAX means short
storage, MAX-1 means wrong argument type and MAX-2 means undeclared
name. Discard unpublished output on failure. The return count otherwise
selects a byte prefix, except for traversal.

| Mode | Input and result |
|---|---|
| 0, 7 | [verb, result, text, findings, next, artifacts, receipt] to envelope or terminal text |
| 1–6 | [verb, host, target, flags, args, argv, cwd] to input, flag, tagged arg, string, path or integer. Tags 1, 2, 3 pair with values. Null denotes absence |
| 8 | Findings to [verdict, exit code] |
| 9–11 | [result, text], findings or [] to [result, text, findings, next, artifacts] |
| 12–15 | Declaration-order tuples to Next, Artifact, Receipt or Envelope JSON |
| 16 | [root] to a count and triples of token, parent ordinal and child index in order |
| 17 | Envelope bytes and command ordinals. Entries 0 through 2 give count, verdict rank and version. Read original fix ordinals from the end, with u32::MAX for an existing handler command |

The adapter lends one ordered OpBinding per flag or argument. Raw path
and text bytes occupy separate ranges of the same byte slice. op_select
binary-searches the name, checks the argument tag and returns the row
ordinal. Rust materializes the borrowed reference. K formats declaration
and type errors, including signed i64 limits and invalid path bytes.
The host raises the panic using that exact string. The debug table is
regenerated from Rust 1.100.1 during the check. Shared text is from 007.

For OS paths op_path takes raw Unix bytes. Display mode replaces malformed
sequences, while joining preserves all bytes. The Rust adapter lends input
and recovers references by K's ordinals, maps refusal codes to panics, and
projects between Rust declarations and JSON. The contract covers serde_json,
including exact field order in compact output. Other serializers, formatting
of pretty output and Rust trait implementations are outside the K ABI.

## Scaffolding

The local oracle has 942 lines including vectors, manifests and test
drivers. A further 402 lines under oracle/adapter provide integration
scaffolding. Both counts exclude ported code. Shared drivers are counted
once under wire. See [the audit response](AUDIT-RESPONSE.md) for limits.
