# Bounded checked construction pilot

**Preregistered protocol, 2026-10-20; written before subject model calls.**
This Python standard-library experiment studies LLP 0006.029, including its
continuous/Jev variant. It is a host-language toy, not a Laser implementation.
The parent study freezes source hashes before launching subjects.

[inferred] Hypotheses: revision-checked structural batches can reduce invalid
edits; feedback can aid repair; a complete typed program can still implement
the wrong behavior. Checker responsiveness alone cannot establish programming
speed or an interactive benefit. Compare the same subject with the same task,
typed API, examples, total deadline, and output budget in both arms. Whole
expressions and structural actions can express the same bounded language.

Six frozen tasks, each in whole-expression and checked-batch arms, concern
integer clamping, a single-digit codec, list callbacks, two resource cleanup
functions, and modification of a working arithmetic function. Private finite
fixtures and independent Python oracles grade behavior. Public examples are
shared by both arms. Do not send private oracle results as repair feedback.
The two one-shot arms measure generation only. A parent may instead use
`begin(case_id)`, `step(case_id, state, response_text)`, and `finish(case_id,
state)` for at most three calls under one 180-second deadline. Static completion
does not imply private acceptance. Record first accepted edit, first complete
checked expression, private acceptance, all model calls/tokens, transport, and
end-to-end latency independently. No specialist/planner benefit is measured.

The language has typed bounded expression trees, integer/string/list inputs,
conditionals, arithmetic/comparisons, lexical binding, map/filter callbacks,
digit decoding, and a simulated owned handle. `release` evaluates its value
then closes the handle; `read` borrows without consuming. Only fake resources
exist; no generated expression invokes Python, filesystem, network, or effects.
Trees are limited to 128 nodes and depth 20, batches to 32 edits, response JSON
to 32 KiB, lists to 16 items, and integers to +/-1,000,000 at runtime.
Holes cannot execute. Resource joins must agree in complete branches; facts
after an unresolved earlier hole are explicitly unknown. Latest editor,
latest checked expression, and revision-bound test records are distinct.

Frontier suggestions are generic type-directed templates, not answers. They
omit legal `filter`, `mod`, and `let` constructs; an ordinary checked patch
accepts them. The validation report measures this offered/supported distinction
and the unsupported `fold` boundary. This deliberately tests coverage rather
than silently excluding hard programs. Nothing outside this subset is claimed
illegal Laser.

`python3 run.py` runs 24 deterministic edit sequences, deliberately broken
checker/evidence controls, and warm repetitions. It writes raw JSON containing
every sequence result, timing sample, source hashes, Python/platform/CPU/load
metadata, and descriptive p50/p95/p99. It measures checker CPU/wall response
only, no model latency or sleep-based assumptions. Cold process timing is
recorded separately by the parent if measured. Queue depth is one; the checker
rechecks the bounded expression, so no incremental algorithm claim is made.
`suite.py` exposes `cases`, `grade`, `validate`, the interaction helpers above,
and low-level `start`/`apply`. A malformed response fails safely. The model
cannot change requirements, oracle, capability grants, or test inputs.

One-shot outcomes, live repair outcomes, negative controls, missing measurements,
and toy-language limits must be reported separately. No speedup hypothesis is
accepted from checker timing alone; no Laser ownership theorem is transferred.
