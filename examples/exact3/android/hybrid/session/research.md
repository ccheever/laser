# Android session study under LLP 0042

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Interop, Verification
**Author:** Codex
**Date:** 2026-12-15

## Loader cursor

[observed] The original loop in android/hybrid/src/core_engine.rs
uses sixteen rounds, followed on progress by a final fenced pump.
The normal application build selects local calls and never compiles
this body. oracle/setup.py copies the original loop into a provider
double. oracle/pump.rs emits ordered operations for zero through
sixteen productive rounds with verdicts, fences, both, alternating
replies and no carrier. The 65 distinct schedules in oracle/vectors.txt
matched all three K builds. The K protocol test covers the additional
retirement operation, cancellation and stale replies. The session
retains an eight-word header (64 bytes), the driver supplies 32 bytes
to begin and 56 to resume. No K heap allocation occurs. Rust retains
the engine, loader, carrier and their allocations. No borrowed pointer
survives a call.

[observed] In oracle/pump_bench.tsv, nine rotating triples of 34,000
schedules after warm-up used the same no-inline stock body and provider
doubles, a reused 50-byte trace and an order-sensitive checksum.
Median times were 1.22 ms for Rust and 8.61 ms for the K driver.
Paired K/Rust median 7.04, range 0.91 to 23.35. Repeat Rust/Rust
median 1.01, range 0.14 to 4.39. These are descriptive ranges on
a busy host. The stock loop has no reply validation. K includes
that extra check and the final forget request with a no-op host.
The difference cannot be attributed to K arithmetic alone.

[inferred] Preserve the state machine for the experiment. Compare
a batched synchronous fence and pump against separate requests once
the engine provider can own both in K. Any batching must preserve
cancellation, auth changes and the final pump. No syntax change
is justified by this result. The explicit mutable prefix form works.
See LLP 0041#parallel-handoff and LLP 0041.004#why-reopen-this.
The brief excludes reviewers. Astra 6.3, Fable and Neon seats
remain open. This assessment is the author's alone.

## First live adapter

[observed] The local-call selection ran 129 positive tests with three
ignored. The capture adds one generated test. All eleven bypass attempts
failed their named tests. In separate carrier-only and carrier-disabled
runs, stock and installed passed five and two tests respectively. The
first disabled run still used the original unlinked check. Only the
carrier-only run replaces the bounded Rust loop directly.
A first mechanical sample accepted four pump edits in 40. The missing
boundaries were the exhausted ticket space and malformed completion
fields. The revised test refused all 40, including all four original
edits. The input tie edit is documented in mutation-survivors.tsv.

[observed] The target loan uses 16 u32 and nine u64 words (136 bytes).
The K predicate borrows both and allocates no heap storage. The native
run in oracle/bench.tsv rotates Rust, K on prepacked words and K with
the live snapshot conversion. Cargo optimizes exact-android alone in
this test profile. The external scene dependency can remain unoptimized.
This is a boundary diagnostic and cannot establish shipping parity.
