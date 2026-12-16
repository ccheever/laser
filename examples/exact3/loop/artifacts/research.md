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
