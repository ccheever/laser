# Typed fields, validity and private parameters

This is the isolated executable experiment for
[LLP 0068.036.003](../../llp/0068.036.003-typed-memory.rfc.md).
It uses original public models, with no copied consumer data. The normal
compiler and build remain unchanged.

Run on this ARM64 Mac with Clang and the existing block checker built:

```sh
python3 -B one/typed/run.py
python3 -B one/typed/run.py --measure > /tmp/typed-results.json
```

The runner creates and deletes its own temporary directory. Each compilation
uses a private `LASER_CACHE`. `abi.py` copies `r/` there, preserves access to
the same already-built proof checker, and patches three exact C-lowering
anchors. Missing or ambiguous anchors stop the experiment. Nothing patches
the production compiler. The recorded run is in [results.json](results.json).
Its complete paired samples are in [pairs.jsonl](pairs.jsonl). The earlier
[summary](results-initial.json) and [pairs](pairs-initial.jsonl) are retained:
its secondary arithmetic loop had unequal string-dispatch work. The final
caller chooses its function before the timed loop; the earlier secondary
comparison is discarded. The first run's primary results are not silently
deleted or counted as independent confirmation.
A later [correctness-only smoke](smoke.json) passes against the updated
`doubt` driver and coverage reporting. Its compiler hashes are distinct from the preserved timing
record; no timing workloads were rerun for those edits.

`store.lsr` has 64 fixed 20-byte cells and a 12-byte store header. Two runtime
kinds share that layout; this is not yet a port with two distinct physical
object layouts. All primary operations keep access-time domain, bounds,
kind, live and generation checks. Raw offset, named wrapper and scalar paths
read the same field. `ships` retains the inner helper calls. The plain
arithmetic wrapper provides a separate boundary control. In-place field
edits test that two aliases updating separate fields do not copy old state
back over a newer change.

The independent Python value model compares outputs and every state field
after 6,000 operations per compiler. Deterministic controls include foreign
and wrong-kind handles, bounds, free/reuse, generation and epoch exhaustion,
forged matching metadata, unused stale handles and in-place aliases. A tiny
seven-value generation space deliberately revives an old identity in wrapping
mode. Retirement mode instead exhausts all 64 slots after 448 allocations.
Retirement costs capacity; it does not make a reset store globally unique.
Callers must supply a fresh domain when replacing a store, and a finite domain
must eventually stop or move to a distinct identity scheme.

`buffer.lsr` also exercises current `pool` stale/foreign-ID checks and buffer
growth. A fixed slice used after growth is a compile rejection. A borrow of
the list header across the same growth is accepted: the live header can
describe the new allocation. These are different cases. The test does not
remove a borrow rule to permit a dangling pointer. The store's explicit
epoch invalidation is library bookkeeping, not a new compiler effect system.
Even the witness path freshly validates the handle; it proves no check
elision.

The compiler rejects wrong nominal argument types, absent fields, a value
wrapper used as a slot, later-argument mutation of a borrowed wrapper, and
the stale fixed slice. It accepts explicit construction of a slot from a
count and selection of a wrong same-typed field. Wrong named-field and
numeric-offset mutations compile but fail the independent value tests. A
harmless nominal rename passes. Matching public handle metadata is accepted;
these records are not opaque capabilities. A nominal slot alone also reads
a replacement after reuse. Those are measured limits, not safe-reference
guarantees.

The scratch ABI passes a one-field `u32`/`u64` record by C value only for
private, non-inline, pure single-return leaves. It permits field/index reads
and a short wrapping/bitwise expression list. Calls, callbacks, writes,
owning arguments, raw/assembly functions, edited parameters, narrower fields
and multi-field wrappers stay ineligible. The original argument evaluation,
overlap and later-argument mutation checks run before the final call-edge
snapshot. `abi_cases.lsr` checks the exclusions, 32/64-bit boundaries and
byte-identical generated public headers. Public/foreign and result ABI are
outside the patch. This is an eligibility experiment, not a whole-language
effect proof. Separate compilation, stale callers, concurrent mutation,
signals and foreign writes are not established by these tests.

The primary timing workloads are dependent lookup, freshly validated lookup,
and integrated allocate/read/update/read/free with retirement. All arms use
the same checks and outputs. The integrated run resets to a fresh domain
every 448 operations and keeps no old handles. `bench.c` is independently
compiled at `-O3` and linked to each optimized library, avoiding Python-call
overhead and cross-unit inlining. Timers cover the C caller and library work
using thread CPU time. Fifteen alternating paired blocks, a warm-up and a
duplicate scalar noise control were declared before measurement. Raw pairs
and deterministic bootstrap intervals are retained. The arithmetic wrapper
is secondary. Function interval sizes include alignment words and exclude
separate cold symbols; an optimized-away or merged helper receives no
invented instruction count. They do not establish instruction equivalence.

On the recorded Apple M5 Ultra, the scratch value parameter loses against
the ordinary wrapper by 8.90% on lookup (bootstrap interval 6.96–9.72%) and
4.32% on validated lookup (0.55–8.17%). The integrated change is +0.20%
(−0.50–0.79%), which is inconclusive. The corrected secondary arithmetic
change is +20.73% (18.68–22.66%). Positive means more time. Scalar noise
intervals cross zero; even the integrated noise median is +2.43%, so the
small integrated difference supports no performance conclusion. Both
libraries are 35,728 bytes. The fixed store is 1,292 bytes with no dynamic
allocation in its operations. Representative whole-process peak resident
sizes are 2,129,920 and 2,146,304 bytes; these include loader, caller,
libraries and stack and do not isolate a wrapper's allocation cost. One-shot
compiler timings are recorded, not treated as a paired compiler comparison.

The actual ordinary `named_get` begins by comparing `w1` with the bound;
Clang has already promoted the pointer-declared wrapper to a register. Its
valid path uses add/shift address arithmetic. The scratch form compares
`x1` and uses a multiply-add. Its interval shrinks from 12 to 11 words yet
the measured lookup regresses. These are inspected outputs for these
functions, not a programmer guarantee. The arithmetic helper bodies match,
while the scratch public caller gains an instruction. Source-level pointer
parameters cannot be used to infer a wrapper load or a call cost.

Keep the current named fields and explicit fresh validation as the useful
library starting point. The reduced-width retirement model is research,
with finite identity, fixed capacity, single-threaded access and forgeable
constructors. Keep the ABI patch isolated: a model speedup cannot satisfy
the predeclared requirement for a retained useful production call, and it
does not settle separate compilation or caller compatibility. No restoration
of `closed`, unchecked validity witness or production ABI switch follows.
