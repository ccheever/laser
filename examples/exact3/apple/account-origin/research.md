# Apple account origin

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Interop, Exact3
**Author:** Codex
**Date:** 2026-12-15

## Deadlines

[observed] The lifecycle idle law uses the maximum u64 for no pump.
With two time samples, K can make the past, equality and absence choices
using a guarded difference. See [wait.lsrk](wait.lsrk) and the
[oracle](oracle/vectors.rs). The host supplies both directions of the
difference since Rust Instant has no common epoch. Nanoseconds wrap
like the original u128 to u64 cast on a future delay. The K function
has no allocation, and the ABI returns a status independently of the
idle sentinel. See LLP 0041.004, Conversions.

[inferred] Retain portable widths and existing syntax. An ordinary
inlined Rust call may cost less than an ABI crossing and two clock
conversions. Compare at the public API including the conversion.
The repeat control estimates timing variation, without isolating
compiler cost. No language change proposed.

## Review

The assignment prohibits independent reviewers and remote commands.
Astra 6.3, Fable and Neon remain open. All assessments here are the
author's. Shipping Rust stays in place.

[observed] [Initial pairs](oracle/baseline.json), measured on macOS
arm64 with the pins in evidence.json, give 2.35 ns per call for Rust,
8.05 for the adapter and K, 2.30 for Rust repeated. The median paired
ratio is 3.283 (95% percentile bootstrap 2.813–3.491, 10,000 resamples
with seed 417). Control 0.982 (0.932–1.026). Peak RSS 6,586,368 bytes
covers the entire process. Neither wait function allocates. This tests
the shipping function with optimization level 3 in a dev workspace,
without release LTO. The results preclude adoption. No inference about
end-to-end lifecycle time follows. To recompute, capture both streams
of check.sh bench and pass that file to oracle/measure.py.

## Carrier and Apple completion

[observed] The existing header and redirect fixtures replay on all
three arms and Wasm. The first private test of the form media type
failed on all three arms (126 passed, test_ao_http returned 0). Its
buffer and expected length were 32. The Rust literal has 33 bytes.
Correcting both gave 127 passes. The integrated overlay passed 43
tests, with 34 test threads reaching the binding. Counts exclude
worker names. No timing conclusion for network or scheduler work.

[inferred] Keep the gate lock through send. The experiment holds the
queue lock over both debt accounting and payload publication, removing
a transient gap in the reference between its atomic decrement and
queue push. This is a behavior difference under races. The carrier
still owns the actual vector of opaque replies and OS resources.
Locations in the byte input fit in one u64 per field. The adapter
reserves up to two bytes of index storage per input byte then allocates
Rust strings. Substantial waste on long fields warrants a later sizing
pass. The gr_utf8 and gr_put helpers come from grants, base text from
snapshot 006 and the grant policy from secrets. No compiler change is
needed for this representation.

## Launch

[observed] read_record and write_record work over borrowed byte banks
and integer spans. A global CR or NUL error wins before missing fields,
then the OAuth validation runs, then grants. The configuration validator
imports the existing auth/oauth declarations and the grants Unicode and
origin helpers. The module join in oracle/join.py selects whole declarations
from unchanged files following the OAuth lane. It needs oa_digits from
record and base_digits from number. Initial incomplete joins reported
LSR0102 on each in turn. Joining the entire number module without fields
also reported LSR0101 on base_Width and base_Decimal. Selecting the
one needed declaration avoided a duplicate types file.

[observed] The first wait mutation run accepted addition instead of
subtraction because all earlier samples had a zero operand. The expanded
fixture includes nonzero origins. Including both samples in the test
name resolved an LSR0102 duplicate at delta 1. On the launch overlay,
211 checks passed on the three native/Pilot arms and Wasm. The Rust suite
passed with 37 test threads entering K. The original host creates the
product, path, handles and entropy and renders the public String results.
Scratch for validation scales with the input, up to 54 times the byte
length plus framing and spans in the adapter. This has no demonstrated
memory or speed parity. Treat the 32-bit workspace limit and the OAuth
port's URL coverage as unresolved. No new language proposal.

## Origin and lifetime

[observed] The frame uses 96 bytes per origin. Each registered flight
uses another 16 bytes plus the opaque Rust ticket object and vector
capacity. Dispatch reserves the next id without charging a failed send.
K keeps the table in issue order, shifts on removal, clears the visible
mount while waiting on the first partition read, and checks the old
mount on every view access. The oracle actually runs World::local
with both startup modes and records the reference observations. The
activation fixture does not capture an arbitrary interleaving of
completions. No credential values are recorded.

[inferred] Compared with the original HashMap plus a sorted cancel list,
stable compaction has a quadratic worst case for mass retirement.
Measure concurrent flights and close latency separately before retaining
this design. K and Rust share no host pointer. Rust keeps the mutexes,
typed payloads, worker and door object dispatch, including its generic
lifetimes. No performance conclusion for integrated origin work.

## Startup

[observed] A single u32 per completion under the host mutex transfers
the prepared value once. The loser cannot take it again. A typed
payload stays with the Rust worker. K selects the lease action, cache
lookup, busy error, write update and invalidation. The oracle probes
Trying against the reference test backend with absent, successful and
refused cached answers. All four million generated comparisons for
record and header codecs agreed on this host, with 419,884 accepted
header lists and 69,557 accepted records (seed 417). These grammars
sample the application's configuration shape. They do not establish
URL equivalence over the entire OAuth domain.

[inferred] The virtual lease needs both thread identity and scope.
Pass the equality observation across the boundary. Encoding a ThreadId
as an integer would require a separate identity map. The host still
owns the typed HashMap, Try scope cleanup and synchronization. Each
lookup takes an extra ABI call, and a through read now probes the
answer map. These are unresolved overheads. No K syntax change proposed.

## View and module boundary

[observed] The direct engine and the reference view give the resize
verdict and acceptance on fresh instances of the local test world.
The K verdict matrix also checks posts, runs and wakes. The view clock
uses f64 in the same order as view.rs. The time edge tests cover overdue,
future and equal times, limited to ordinary finite values. There is no
demonstrated timer performance win. Swift, raw pointer lifetimes,
error buffers, input boxing, identifiers and revision transfer are
host code. No new syntax needed for clock arithmetic. See the lane
blocker for the failed use of the name when.

## Negative controls and timing limits

[observed] The final seeded campaigns are in [oracle/kmutate.tsv](oracle/kmutate.tsv).
A scope write with no room used to survive because the ordinary scratch
was always large enough. The four-byte loan for a one-byte scope catches
the missing refusal. View comparisons at equal time and equal tolerance
survived under value equality. A pinned rustc probe evaluated
`(due_at-now).max(0.)` followed by `tolerance.max(wait/10.)` with
negative zero separately in due_at and tolerance. Both results had
positive zero bits here. Correcting the tolerance comparison and adding
two bit assertions caught both edits. [One survivor](mutation-survivors.tsv)
in wait has identical behavior for all u64 pairs. Each campaign sampled
up to 40 sites, so untested substitutions remain possible.

[observed] The integrated batch now requests the inbox drain, door pump,
sign-in steps, refreshes, sends, canceled ticket snapshot, app refusals,
two cancellation passes and mount follow in K order. An inline callback
cannot be delivered within the same batch. The K flight table is still
lent by the adapter. Rust executes capability dispatch, materializes
requests, retains in-flight handles and formats app failures. One
sign-out in the real loopback fixture canceled request 2 at generation
change 1 to 2. Its late completion counted stale once. The replay uses
the observed id, generations, cancellation count and stale count.

[inferred] Keep the experimental overlay. The remaining typed work and
a real dependent comparison are unresolved. The wait baseline includes
the ABI and a mixed clock conversion. No result here supports replacing
the whole crate or extrapolating the wait slowdown to actual app launch.

## Proposed follow-up

[inferred] [Checked host completion slots](host-handles.rfc.md) isolates
the remaining ownership question. Test generated bindings over existing
pools before adding language support. This is a local draft under the
port fence. No change to Laser is authorized by this experiment.

## Final comparison

[observed] The [final 21 pairs](oracle/final-benchmark.json) repeat the
wait workload with the expanded library. The medians in ns per call are
2.182 Rust, 7.186 K with adapter and 2.156 Rust control. Median paired
K/Rust is 3.196 (95% bootstrap interval 2.767–3.378), repeat/Rust
0.998 (0.982–1.027). Maximum combined process RSS is 6,586,368 bytes.
The baseline and repeat both show a regression. No rollout. There is
no integrated cost comparison or separate peak RSS per implementation.

[observed] The final check regenerated 239 reference vectors and ran
21 private tests. The 260 passed in each of optimized native,
forced checks with sanitizers, Pilot and Wasm. Lean approved 643 of
1,262 sites and retained 619 checks, including dependencies. The
original and overlay runs passed the same 43 tests. Of those, 38
directly reached a binding on their own test thread. Three additional
Swift checks with doubles passed. The scratch bypass disabled all 42
origin and sheet entry wrappers together. The unmodified header round
trip rejected it. This joint check does not prove individual sensitivity
to bypass for every entry. See [evidence](evidence.json), including
the explicit negative run statuses. An initial link failure of the
grammar example, syntax probes and adaptations are in the lane blockers.
