# Resumed and synchronous block layout

Run `./reuse/check.sh` from the block directory. The check rebuilds
the reference traces, checks their bytes, and tests the K decisions in
the three Laser builds and in Wasm. The native library then replaces
the three production modules. The Rust source tree is read only.

## Protocol

The private interface is `lb_reuse_call`. Its input is 40 little-endian
32-bit words and its output is 16 words. Unused reply words are zero.
These sizes describe one transition. Neither a child list nor the
observation history is copied into a fixed buffer. Word zero in the
request selects the transition in wire.lsrk. The packers in
oracle/adapter/pack.rs document the order within each request.

| Operations | K decisions |
|---|---|
| 0–8 | Container, child and leaf eligibility, display dispatch, clipping, overflow and placement proof |
| 9–15 | Frame kind, cold admission, transient decline, credit, child scan and absolute-only selection |
| 16–28 | Baseline probes, saved prefix, placement, pending margins, wide cursor, resume phase and tail decisions |
| 29–36 | Reuse of serials, child source, decline caching, list ownership, observations, baselines, collapse and publication |
| 37–41 | Leaf content bounds, remeasure requests, baseline correction and empty leaf geometry |
| 42–45 | Absolute basis, child style, fill and positioned offset |
| 46–53 | Patch compatibility, dirty window, credit and charges, observation rollback, host requests and release |

Rust lends the frame and each API object by value or by handle. It
executes the requested tree, arena, style, calculation, cold cache,
solver and leaf services. It also constructs the typed Rust question,
fragment and answer, keeps trait objects and references alive between
requests, and applies the requested list edits, holds and releases.
The base frame and its graph stay with their respective groups.
The fast path can decline without changing the accepted root. If a saved
tail cannot be placed, the K reply either asks another child or discards
the draft and restarts normal flow.

## Evidence limits

The recorder instruments a disposable copy of the pinned production
bodies. Supplemental Rust cases exercise private predicates and
individual transitions with both boundary and seeded data. These
isolated stage cases use the Rust expressions for each stage and
complement the whole-job differential. They do not assert independent
end-to-end coverage of every combination of private flags.

The two ignored hourly tests in end_to_end_reuse_and_receipts run
separately. The mixed-tree insertion case fails in the unmodified
reference at the uncached comparison for seed 1. The check compares
the full failed tree pair, including IDs, with the integrated run. It
reports the failure separately. Seeds 2 through 128 are unreachable
in this pinned test.

The bypass controls compare caller-observed resume decisions, cold
answers and budget traces for the same Wave 8 test. The fallback solver
can produce an identical final tree if the whole fast path is skipped.
A separate control routes both frame factories to the raw frame and
must fail the private frame-size assertion.
