# Conformance fixtures

[observed] `cargo test -p laser-cli --test conformance -- --nocapture` runs
**130 verified fixtures**, **one unverified acceptance input** here, and **12 subscription counterexamples** under
`examples/subscription/negative/`. `laser --list-fixtures` reports the main
corpus by area, mode and expectation. Every fixture executes; independent
failures are collected. Unverified fixtures never count as verified passes.

Every fixture begins with `//! mode:`, repeatable `//! expect:`, and `//! note:`.
Only error expectations may repeat. `error CODE@line:col` checks one-based
Unicode scalar coordinates. Errors are a multiset: missing, extra and repeated
diagnostics are checked, with position-constrained expectations matched first.
Warnings cannot satisfy errors. `ok` requires a successful terminal record;
`failed` requires exit 1 and a failed run/test result. Runtime traps require
the named trap and the corresponding failed terminal result.

For `run` and `test`, the sibling `.expected.jsonl` compares every ordered
record, ignoring object key order and only top-level `revision` and
`elapsed_ms`. Nested application fields with those names remain significant.
Every golden must agree with its expectation header, including unverified
fixtures. The runner invokes each fixture by basename from its own directory,
keeping source spans independent of the checkout path.

Run mode requests `--records /dev/stderr`; the records stream contains
structured trace and diagnostic records. Application stdout is compared
separately, byte for byte. An omitted stdout header expects empty output.
These two forms are supported:

```text
//! stdout: "inline text\n"
//! stdout: relative/path/to/expected.txt
```

The first is a JSON string (so escaping is explicit); the second is a file
relative to the fixture. Only run mode accepts this header. The no-op mutator
expects `0`, the real mutator expects `1`, and `determinism/stdout` checks UTF-8,
an embedded newline and no final newline using a file. Determinism fixtures
replay exit status, records and application stdout byte for byte. The runner
regressions reject a changed stdout stream even when all records match.

[observed] There are **89 runtime goldens** across both directories (81 here,
eight subscription negatives). The 17 new composition goldens were reviewed
against their notes before recording; the 72 inherited goldens replay unchanged. They retain enforcement records,
full traces, traps and assertion subexpressions, diagnostics and terminal
results. Formatting changes source coordinates; these remain pinned rather
than normalized away. The printer writes record forms and identities, and the
CLI preserves fixture headers across `fmt` and `fmt --package`. Three deliberate
lexical errors cannot be formatted and remain unchanged.

[observed] Census records now pin `unreachable_cycles`,
`unreachable_cycle_objects`, `reachable`, `pending_ops`, `pending_retained`,
and named roots including `root_sets.unresolved`. An unreachable object cycle
is garbage and does not fail a run. `orphan_cycle` pins one cycle and zero
reachable objects while expecting success. `detach` still measures reachable
counts 2, 7, 4, 2, 0; cancellation/late-completion fixtures still distinguish
logical close from physical retirement. Fatal traps do not claim orderly
resource cleanup.

The iteration-two additions cover:

| Area | Evidence |
| --- | --- |
| Record update and callbacks | Three forms, fresh object identity, cloned omitted collections, borrowed callbacks with views, own callbacks retained, both illegal directions |
| Discards and collections | Result/Option rejection and explicit `let _`, required collision policy, all three policies on all four collections, hash insertion order, stable helpers, Patch clearing |
| Nominal types and contracts | `new`, `try_new`, `inner`, nominal rejection, `E_REFINEMENT`, requires/ensures/old, `E_CONTRACT`, asserted warning |
| Intrinsics and text | popcount, ctz, clz, fused rounding, scalar padding, Unicode case conversion, fixed rounding |
| Capabilities and async | Random/Env fakes, filesystem rights and anchored Escapes, Timer, Scope deadline/drain/run_until_cancelled |
| Diagnostics and tools | Short-circuit assertion observations; D020/D021/D022 fixtures, ledger query and human hints; CLI tests for oracle storage/access/context and package formatting |
| JSON | Token/number-lexeme forwarding, explicit conversions, typed Schema round trips and limits |
| Write obligations | Subscription suite's five outcome tests; Unknown dropped at scope exit and cancelled-write/not-sent counterexamples |

[observed] `E_INFERENCE_BUDGET` has only a checker-internal test override,
not a CLI override; the checker suite tests deterministic exhaustion. Typed
JSON decode/from_value fixtures use explicit type arguments; this corpus
does not establish inferred decoder behavior. No compiler implementation
was changed by this corpus lane.

[observed] The `.session.jsonl` proposal scripts remain unverified as standalone
files. Live-pipe CLI integration tests adapt their requests and verify generation
fences, refusal after a trap, explicit completion delivery, and pending/drained
retention. Ordinary successful execution makes no additional session claim.


## Composition fixtures

[observed] Iteration three adds 33 inputs: 32 verified and one explicitly
unverified. New coverage includes single-origin results and their storage,
await, handle-crossing, alias-write, and return-delivery restrictions; Slice
and Cursor bounds and advancement; read aliases, listener reentry, helper and
clone escapes, exclusive callback conflicts, inference, and unread siblings;
nominal projections, nested conversions, patch JSON, derived From and `?`;
authority bounds, trait adapters, and instance boundary/fault/restart behavior.

[observed] CLI regressions inspect generated sources, derived purity, unknown
callback footprints, real W_READ_REDUNDANT production and formatting, and
parent-root preservation across a child fault. The existing seven-facet query
regression checks byte stability and body-only hash stability. A checked
Pilot session test compares Arc backing identities for Slice/sub and verifies
that a small subrange retains the whole backing. These are Pilot semantics,
not native allocation or latency measurements.

[observed] `views/result_return_delivery` implements an explicit queued
listener resource whose close delivers at function return. Its golden orders
view reservation, notification, then E_ACCESS_CONFLICT before the caller's
first use. `read/listener_write` pins first-touch reservation, reentrant
notification, then the same conflict. Fatal-trap retention is not normal
cleanup and is not reinterpreted as a successful drain.

[observed] `instances/fault_restart` pins identical live/reachable counts (6),
zero pending operations, and unchanged root sets before/after the fault.
Temporary result allocations change collectable counts. It verifies Trapped
with an empty abandoned list, Closed on the next call, and fresh state after
restart. It does not claim pending-I/O retirement.

[observed] `instances/pending_fault` is an **unverified check-mode acceptance
input**, retaining an expected-success contract. The async handler is rejected
with E_TYPE_MISMATCH by the fixed synchronous spawn signature, so the complete
pending write/read retirement falsifier cannot execute. No successful golden
was invented and no unchecked evaluator is used. The runner reports this
mismatch separately from verified passes. After the owner resolves the handler
contract, change it to test mode, verify the separate child trace and parent
census, and only then record its runtime golden. Private inferred methods also
lack interface facets; `query context` reports their purity, but `query
interface` currently returns unknown. Both gaps are detailed in `REPORT.md`.
