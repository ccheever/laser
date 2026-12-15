# Core regions experiment

**Type:** Research  
**Status:** Draft  
**Systems:** Language, Exact3, Interop  
**Author:** Codex  
**Date:** 2026-12-15

Local extension of [LLP 0042](../../../../llp/0042-parallel-exact3-port.research.md).
BRIEF.md restricts this lane to one author and local commands. Astra 6.3,
Fable and Neon seats remain open. No adoption decision.

## Address round trip

[observed] The Rust address test has three examples and seven additional
counts, including usize::MAX. The first replay added malformed addresses,
UTF-8 boundaries, seeded lengths and short-buffer retry. All 83 comparisons
passed on three arms and Wasm. Two mutants failed. Lean approved 25 sites
and left 37 checked. See [evidence](evidence.json). The fixed-width count
uses base snapshot 002 digits and plan_utf8. K owns offsets and formatting.
The caller owns the byte allocation, publishes the prefix and drops it.
No new syntax needed for borrowed byte spans.

[inferred] Measure address creation and scanning together on 100,000
calls per sample. Compare shipping release Rust, a second identical Rust
run for noise, Rust validating the same UTF-8 boundaries and K via its
safe bindings. Require identical sums and compare paired medians and
middle halves over 15 alternating rounds. Include allocation in both
paths. Treat these as baselines only. Retain Rust pending integrated
timings and memory evidence.

[observed] [First timings](oracle/address.csv) include one 47-byte
destination per iteration in both paths. The K decimal temporary is
20 bytes on the stack. K also zeroes the output and converts the checked
result to a Rust String. Median elapsed times for 100,000 round trips
were about 6.2 ms K, 3.6 ms validating Rust and 2.0 ms shipping Rust.
The adapter crosses the ABI four times. No parity. The Rust comparison
does not duplicate K's zero fill or every check.

## Delivered keys

[observed] The test generator extracts the original body constructor
and runs it over every opcode and library index. The Rust crate supplies
the resource and independence verdicts. The 519 comparisons include
truncated operands and random trailing instructions. Six tests passed
all three arms and Wasm, five mutations failed. The wire decoder comes
unchanged from core-eval. Its four-word temporary holds an opcode and
three operands. No heap or escaping views. See the address baseline for
the shared benchmark. No standalone bytecode speed claim.

[inferred] A positive wire list plus exhaustive replay makes additions
fail closed. Keep the present syntax. Avoid calling an item-only key
index independent solely because the caller happened to pass zero.

## Component scopes

[observed] A first-frame scan feeds a reachability search through caller
fills. An outlet can enable a previously unreachable parent. Eight
combinations cover reverse dependencies, duplicate frames, inherited
capture and blocked fills. The caller lends one u32 per use and
one per definition plus two per arm for the search. The old Rust
worklist stores waiting lists instead. The K fixed point can revisit
the graph and may be slower. Binding the half-length to a local
resolved a Lean cutpoint failure. See the lane friction log.
No new language proposal beyond [LLP 0037.001](../../../../llp/0037.001-lean-feedback.rfc.md).
The K path stops at scope selection. Retained arguments, slot initialization
and caller context still require the missing Core instance store.

## Mounted sites

[observed] The K table stores two u64 words per site, sorted by packed
generation and slot. Rust supplies backing storage and calls Names.show
before insertion. The K table controls insert, replacement, search and
capacity refusal. It does more work than a tree for reverse insertion.
The adapter materializes one byte per handler before a query. K decides
which event matches and when to ask the evaluator, reject a control
payload, dispatch a typed event or append the payload. Rust retains
the lowered steps and Value objects. Typed JSON events under app-modules
remain outside this measurement. The js/value port reports incomplete
direct visitors and shape diagnostics. A foreign Value graph is not
interchangeable with its arena representation.

[observed] Restricting each mutant to its relevant test initially let
the reversed reachability condition through on case 3. The blocked
outlet in case 1 detects this mutation. The full positive replay still
covers all eight combinations. Keep the open and closed cases.
