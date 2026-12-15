# Checked host completion slots

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Interop
**Author:** Codex
**Date:** 2026-12-15
**Parent:** [Account origin research](research.md)

## Problem

[observed] In [the pump](oracle/adapter/pump.rs), K assigns a request
id and Rust puts a typed flight at the corresponding index. Retirement
shifts two tables. The checker cannot prove that both tables identify
the same callback. The worker must keep its callback alive even after
the UI origin goes away.

## Trial

[inferred] Test a generated, typed host slot binding over the existing
generational pool first. The host owns the payload. K holds a token for
a particular slot, generation and payload kind. Registration returns an
unpublished reservation. Commit publishes once, and abort releases the
reservation. Taking a completion consumes the token. A retryable failure
returns the same token. A cancellation request leaves completion ownership
with the carrier until the carrier answers or the worker relinquishes it.
No pointer, closure or thread identity crosses into K.

Generate the two sides together. If the library cannot prevent a second
take, trial a move-only token with the same runtime generation check at
the ABI. Preserve the host mutex and last-reference release. Reject
stale generations and wrong kinds before entering host code.

## Assessment

[inferred] Compare this proposal with the current paired vectors and
an unchanged-language, stable-index free list. Replay pre-send cancellation,
late wake after destruction, failed dispatch, full capacity, duplicate
take, reuse and cancellation in id order. Require negative ownership
tests, Lean results and agreement on Pilot, native, sanitized native and
Wasm. Measure allocation, close latency, worst-case retained handles and
paired cost with equivalent and shipping Rust. Prefer the library if it
preserves the same guarantees. Keep current K until evidence supports a
change. No compiler modifications or independent review in this lane.
