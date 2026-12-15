# Operation boundary

| Rust interface | K counterpart | State and owner |
|---|---|---|
| ENVELOPE_VERSION | OP_VERSION | Constant 1 |
| Handler | K function from request to outcome | Operation implementation belongs to the calling crate |
| Arg, Request | op request schema | K stores verb, nullable host and target, flag and argument maps, argv and cwd. Arguments have string, path or integer tags |
| flag, arg, string, path, integer | op_lookup, op_path | K checks declaration and type and joins paths. Missing values differ from undeclared keys |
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

Run `./check.sh` in this directory after sourcing lane-env.sh. The driver
in ../../engine/wire/oracle uses the populated scratch Cargo registry.
It writes evidence.json through the last passing rung and exits nonzero
on integration failure. See research.md for the repository audit control.
Use `./check.sh bench` for the one verdict workload. Generated answers,
builds and control logs live under scratch/op. This crate has 466 local
oracle lines and 309 adapter lines, including its audit runner and smoke
test. Neither contributes to coverage.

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

For OS paths op_path takes raw Unix bytes. Display mode replaces malformed
sequences, while joining preserves all bytes. The Rust adapter lends input
and recovers references by K's ordinals, maps refusal codes to panics, and
projects between Rust declarations and JSON. The contract covers serde_json,
including exact field order in compact output. Other serializers, formatting
of pretty output and Rust trait implementations are outside the K ABI.
