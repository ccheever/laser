# Artifacts in the parallel Exact3 study

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Compiler, Verification
**Author:** Codex
**Date:** 2026-12-15

## Libtest counts

[observed] The paired log scan in oracle/baseline.json runs the shipping
functions extracted unchanged from evidence.rs with rustc -O and calls
the Lean release archive through generated Rust bindings. Each of twelve
trials rotates Rust, K and a second Rust control. Both consume 11,136
shared bytes 500 times and return 8,000,000. No per-call heap allocation
appears in either counter. The median K/Rust ratio was 10.87, range
7.59–14.03. Median absolute Rust control drift was 0.55%. These extrema
describe samples on a loaded host, not confidence limits.

[inferred] The full UTF-8 validation walk at the K boundary is a likely
cost. Rust receives validated str. Measure validation separately before
attempting an integrated optimization. Keep fixed-width checked decimal
parsing and explicit checked or wrapping addition. Calling K for each log
also costs an ABI crossing. No integrated performance claim.

[observed] The imported UTF-8 and whitespace functions come unchanged
from base. The parser uses short byte windows and a private record to
distinguish a valid zero count from a malformed line. No new syntax is
needed for this section. The lane brief excludes reviewers and remote
commands. Astra 6.3, Fable and Neon seats remain open.

## Workspace identities

[observed] Native and Wasm Lean builds accept the stack of normalized
components and the length-prefixed SHA-256 frame. The path caller lends
one byte per input byte. Directory hashing uses a local arena for 25
framing bytes plus the path, a 32-byte hash and a 64-byte output. Every
push can fail. The digest comes unchanged from snapshot 007. The host
still performs discovery. No parity claim for this operation.

## Commands and evidence

[observed] An explicit frame stack replaces recursive shlex splitting.
The lexer retains its source separately from token output. The step
table holds three words per step plus one per argument and assignment.
Each layer can increase temporary byte storage. The Rust projection
keeps target declaration strings and K resolves conflicting target
kinds at lookup. K retains one current match bit per filter until
the final summary of a run. Quiet runs can split at a count line.
Bun's last terminal summary is independent of earlier printed counts.
The original eleven evidence tests passed through the adapter after
refreshing the bindings. An earlier adapter build had failed with
E0425 for lo_artifacts_chain because it used the preceding archive.
The original unindexed stock run is in oracle/unindexed.log.

[inferred] Repeated metadata scans trade CPU for a simpler projection.
An indexed target table and a measured comparison with the complete
dispatch path are still needed before adoption. A local iterative
parser suffices without a change to K.

## Cargo commands and cache identity

[observed] The shell lexer is shared with evidence. Cargo disables
separator expansion, canonicalizes the manifest word after closing
its shared byte view and inserts environment pairs in sorted order.
The word table has nine header words plus one span per argument and
two per distinct variable. The key uses snapshot 007 JSON quoting.
The three test arms and the production Wasm ABI matched 454 vectors.
The pinned Rust parser remains the oracle. The first direct graph
build reported 983 approved and 741 residual checks per target.
A wide end-to-end ownership claim would be premature while Rust
still acquires targets and snapshots and drives child execution.

[inferred] A shorter borrow ending at last use would save one saved
manifest slot. The deferred append avoids any alias and needs only
one index. Keep the existing lifetime rule until measurements justify
a language change. The sorted insertion loop can cost quadratic time
in assignment count. No integrated speed claim.
