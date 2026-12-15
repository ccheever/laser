# Synchronous flex layout

Run `./simple/check.sh` from the flex directory. It rebuilds the
native binding, checks both targets through Lean and compares a
fresh observation of the pinned Rust sources to the exact sorted
[fixture](oracle/simple.xz). It runs each row on Wasm and in blocks
on native O3, native ASan and UBSan, and Pilot. The release suite
must also fail with the K calls disabled. Run `./simple/check.sh mutate`
to repeat the sample and `./simple/check.sh bench` for paired time and
memory. See [the experiment](research.md).

| K file | Trace operations | Owned decisions |
| --- | --- | --- |
| gate | 0–6 | Select the solver, handle transient declines, choose the patch attempt, charge threshold, allocation class and rollback |
| metrics | 7 | Resolve both axes, ignore flags, fit offers, gaps, basis masks and sole child eligibility |
| child | 8 | Resolve item edges, min and max sizes, explicit basis, transfer by aspect ratio and automatic minimum |
| natural | 9 | Request leaf measurements or a container loan, install a cached size or decline, then compute the hypothetical size |
| lines | 10–14 | Wrap items, accumulate growth, choose direct shares or the freeze solver, fit both extents and pack lines |
| cross | 15–16 | Reuse or replace a loan, check percentage dependencies, accumulate ascent, descent and cross extent |
| place | 17 | Distribute auto margins, position each child, apply relative inset, cap the baseline and classify leaf height |
| publish | 18–20 | Choose previous or new fragment, fold bounds and baselines, set proof and choose serial, charge, bookmark and insertion |

## Ownership

The caller lends a tree, the cold job, the budget, space and arena.
K chooses a stack capacity of 2, 4, 8 or 16, or exactly the validated
count through 16,384 on the heap. The adapter supplies backing
storage for the private Rust item, line and fragment handle views.
K initializes the rows through [support](../support/README.md).
Its 60-word item and 19-word line layouts preserve the optional-unit
sentinel and both halves of binary64 and 64-bit integer fields.
See [the packing code](oracle/adapter/pack.rs). The 28-word metrics
record keeps independent presence and definiteness masks.

Each request returns before the host calls a solver or measurement
service. The adapter can hold one pending loan per request. A
declined service propagates immediately. An unacceptable successful
answer triggers an explicit release. An accepted one transfers to
the slot guard, which releases the previous id. Placement takes the
id once and transfers it to the parent list. The prior frame's
children remain retained by that frame. A failed layout unwinds
the list and guard and asks the cold job to truncate observations
to the saved mark. No K call retains a pointer into Rust.

## Oracle

The unmodified tests run through the linked API. Separately, taps in
a disposable copy save inputs and answers at each service boundary.
A failing service contributes its exact request and no fabricated
reply. Five supplemental tests cover deterministic style combinations,
private buffer boundaries and budgets, prior frames, measured leaves,
fractional shares, dependency flags, malformed lengths and invalid
geometry. Some enter the inner pass directly to check its refusal
paths independently of caller filtering. Buffer-length and invalid
axis tests run separately in [the Wasm driver](../oracle/wasm.mjs).

The Wasm-only boundary cases also check a static child's authored
inset, an overflowing baseline before and after stretch, propagation
of an unproved child, missing child styles and saturation of a
synthetic oversized charge. These snapshots exercise the ABI below
the outer solver's 16,384-child cap.
