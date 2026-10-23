# Complete integer branch: requirements and proof boundary

[confirmed] ccheever, 2026-10-23: set the active goal to achieve a trustworthy
proof of the complete integer-codec branch by strengthening source correspondence,
proving surrounding behavior, and exercising real reuse with measured maintenance
cost. This follow-up preserves the earlier pilot and its evidence.

[observed] The source is `examples/key_encoder/codec.lsr`. The selected units
are the complete `Value.Int` encoder arm and tag-2 decoder arm, together with
the checked entry/exit connection to their enclosing functions. They are not
the string codec or an arbitrary compiler correctness theorem.

## Required completion evidence

1. The actual parsed, typechecked source yields an explicit statement model.
   Guards, absolute cursor/index expressions, returns, arithmetic traps, and
   append operations retain their evaluation order. Unsupported constructs
   reject extraction; accepted semantic mutations must change execution and
   verification results. Old source hashes alone are insufficient evidence.
2. Universal obligations cover all `i64` integers, arbitrary input bytes and
   prefixes, and target-representable lengths. The selected branch's normal,
   `None`, and Laser-trap outcomes are explicit. Numeric roundtrip and order,
   read safety, truncation rejection, exact append, and prefix/input preservation
   must all be checked. No sampled input-length limit substitutes for a proof.
3. Host allocation failure and type/ownership premises have an explicit boundary
   tied to Pilot implementation. No proof silently assumes away an observable
   checked failure or promises a catchable out-of-memory exception that Pilot
   does not implement.
4. Independent Pilot comparisons exercise actual source, including valid,
   truncated, overflow-sensitive and deliberately mutated programs. Tests of
   correspondence are labeled tests; they are not a theorem about Rust/Pilot.
5. A real application consumer uses the proved laws. The candidate is the
   integer `gte`/`lt` case of Snapback's existing ordered-index `scan_range`,
   with arbitrary encoded prefix and row suffix. Preserve provenance and test
   original application behavior. A synthetic minimum helper does not satisfy
   this requirement. No production deployment or wire compatibility is implied
   by an experimental port.
6. Direct expansion and law reuse prove the same consumer claim under the same
   assumptions. Record shared setup, extraction, checking, reviews, repairs,
   and failures, with several legitimate source edits. Report measured costs
   and unavailable costs separately; solver latency is not total labor.
7. Fresh results bind all executable source/tool dependencies. Unsupported,
   timeout, failed launch, malformed report and stale evidence cannot produce
   a successful verification classification. Independent reviews and actual
   negative controls must support the final completion audit.
8. Update the covering LLP and report, preserve earlier contrary evidence, and
   run the relevant Rust/Laser checks and `npm run check` with new files tracked.

## Governing context

[observed] Foundation is empty. The applicable current documents are
[LLP 0002.002 §§6,10](../../../llp/0002.002-cheaper-formal-verification.research.md),
[numeric semantics](../../../llp/0001.002-fire-language.spec.md#6-numeric-semantics),
and the implemented v0 behavior recorded in
[LLP 0007](../../../llp/0007-v0-implementation.plan.md). Draft proposals do not
override implementation evidence. The root goal and previous experiment
authorize isolated verification tooling; no production solver or new CI gate
is added by implication.

## Semantic decisions to preserve

[observed] Pilot checks each numeric operation and cast. `i53` ranges from
`-(2^53-1)` through `2^53-1`, `size` from zero through `2^53-1`, and `i64` has
the usual signed 64-bit range. Source right shifts are arithmetic, with checked
shift counts. Decoder multiplication occurs and is checked before addition.

[observed] `Value::size(usize)` constructs a value without checking its numeric
range. Consequently a host list length can mathematically exceed `size`'s
range on a 64-bit host. The complete model must represent that positive length
and the actual subsequent checked-overflow outcome. It cannot use a signed
64-bit interpretation that turns a large host length negative. Such abstract
lengths do not assert that the local machine can allocate those buffers.

[observed] `list.push` uses Rust `Vec::push`; Pilot does not expose a fallible
allocation result for this operation. Allocation may also occur while preparing
arguments and evaluator state. Resource exhaustion is a possible fatal host
abort, not an invented recoverable Laser trap. Any abstract abort model must
be clearly distinguished from normal and language-trap postconditions and
cannot claim an externally observable post-abort state.

[inferred] Use one complete symbolic-execution route for this follow-up. The
prior arithmetic/unrolling comparison remains historical evidence. The new
comparison is direct caller expansion versus reuse of a successfully checked
branch law, with common setup charged to both.

[inferred] Keep the source parser/typechecker, statement translator, primitive
contracts, and pinned solver visible in the trusted computing base. Seek
independent checks of each connection and minimize what is assumed. This task
does not claim to prove the entire Rust compiler or remove every trusted
component; it must nevertheless cover every selected branch statement and
every promised outcome rather than relabeling the old numeric-only result.
