# Synchronous calls through a borrowed scope

**Type:** RFC
**Status:** Draft
**Systems:** Language, Exact3, Interop
**Author:** Codex
**Date:** 2026-12-15

Local subproposal of [the regions study](research.md). The lane permits
no reviewer calls or edits to the central LLP tree.

## Problem

[observed] A component owns a lazy argument cache. Evaluating a missing
entry can read an outer slot, update the active read set and trap.
An enclosing window can enter that scope again. The Rust call stack
keeps each mutable loan exclusive until return. The earlier compiler rejected a parameter
of type `fn(u32) -> u32` with LSR0005 and a stored Slice field with
LSR1001. The gate and delivered implementations instead suspend a
caller at each request and consume a reply.

## Update 6

[observed] Compiler 335a4d45 accepts a named predicate passed to a
private function. The probe passed on all three native test arms.
A record field of type `fn(u32) -> bool` still fails with
`expected one typed field per line`. The gate hook must retain
caller state while a child has exclusive use of the same writer.
A private predicate suffices for a fixed decision. The remaining
experiment concerns suspension and restoration across a child call.
Keep the restrictions on storing, capturing or returning operations.

## Proposed experiment

[inferred] Trial a synchronous, nonescaping call parameter for statically
known K callees. Specialize at the call site. Suspend the caller's edit
loan during the call, charge all nested work to the same fuel, reject
capture in a record, reject use after return and reject aliasing two
edit paths to the same owner. Require explicit outcomes on refusal and
restore the caller's read context on all exits. Leave opaque foreign
callbacks at the request boundary. No syntax or ABI is selected here.

Compare with an explicit stack of owner-relative program spans and
reply tags over the same K instance store. Exercise a lazy miss, a
cache hit, a nested trap and a reentrant fill with shadowed slots.
Mutate restoration, alias checks and fuel accounting individually.
Require native, sanitizer, Pilot and Wasm agreement and Lean certification.
Measure the entire walk against optimized Rust with equivalent checks
and shipping Rust, recording calls, stack high water, retained bytes
and paired timings. Keep the explicit protocol if specialization adds
code or proof cost without a measurable benefit. Neither route resolves
the shared owner dependency by itself.
