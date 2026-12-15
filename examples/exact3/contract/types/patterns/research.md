# Research LLP on resource bindings, match arms and providers

**Status** Experimental, 2026-12-15. Retain shipping Rust.

This lane excludes reviewers. The Astra 6.3, Fable and Neon seats
remain open. The comparisons and conclusions below have no independent
panel review.

## Order and ownership

In a rejected tagged arm, a recognized variant enters coverage before
the payload count check. In a union of literal alternatives, only the
successful prefix enters coverage. Carrying these two effects in the
result avoids repeating the checks in the caller. A wildcard in a
match on an unknown type has no coverage effect. A view keeps checking
after an arm fails. An expression stops at its first failure.

For properties the typed syntax owner retains the tree. K visits a
preorder projection. A rewrite result contains ordered positions or
the first refusal with its span selector. In an unsupported compound
expression the diagnostic points to the child containing the call,
which can be several levels above the call. Checking only the spelling
of a direct operand would lose that location.

The provider walk uses a scratch arena with return tasks. A slot
fill refers to the saved caller frame. The caller's scope, provider
stack and outer fill can differ from all three at the yield site.
The return task stores maximum successful depth in each dimension.
A slot component is never memoized. The K key uses the parent and
the immutable range of provider declarations. The Rust oracle hashes
the binding name, span, computed-action bit and type with the parent
signature. K can repeat work for distinct declarations whose Rust
signatures coincide. Local K helpers implement range interning and
first-declaration lookup. This requires no platform hash algorithm.

Production entry points take borrowed, well-formed typed syntax. The
caller projects it, holds typed loans and implements other modules'
requests. K owns the visit and edit schedules and the error policy.
A short answer discards the scratch state. On retry the adapter
issues a new call and executes no partial plan. The up-front walk
can prepare more requests than inference needs before a refusal.
At present, an extreme repeated slot expansion can therefore consume
more memory than the incremental Rust walk. The depth bounds apply
to a path, not the number of paths.

## Syntax and ergonomics

### Sub-RFC for projected slice diagnostics

When a function returning a slice has no annotated projection and
a unique return origin, show the candidate root in the diagnostic
with an insertion example. The property tape stores the name range
in one slice and bytes in another. A reader should be able to see
which borrower constrains the result. Keep ambiguous multiple roots
and an escaping local allocation as compile errors. Test each case
on native and Wasm, and compare generated code to the inlined
`tail` and `take` sequence. This is a tooling change.

### Sub-RFC for reservations in an exclusive arena

A checked reservation for a fixed number of words should return
either a nonoverlapping writable window plus the new cursor or
the unchanged cursor and a short-space result. A stored frame
ID remains an integer. It grants no live second view of the arena.
Reject wrapping arithmetic, publication on failure and any use
of the old mutable borrow while the window lives. Test exact fit,
one word short, full-width offsets, restoring a suspended caller,
and alias rejection. Compare with `ct_pa_reserve` using paired
measurements and residual bounds checks before adopting the syntax.

## Correctness evidence

[Inputs and Rust replies](oracle/vectors.tsv) include child and root
settings, incomplete lists, device facts, lifted names, subject gates,
action arguments, unknown subjects, payload positions, partial
coverage, shadowing, component cycles and nested fills. Reference
observers run only in the disposable harvester. The application
comparison separately compiles the uninstrumented original modules
and the adapter. The 255 and 256 nested wrapper cases end with a
leaf site. They take the full application path because their flat
graphs exceed the local vector array. A private K probe advances
the same site counter with a repeated plain wrapper and checks the
exact refusal position and retry result.

Starting with seed 0x670d13bf, [the generator](oracle/generated.rs)
uses typed trees with empty, Unicode, lifted, embedded-NUL and long
names. It compares coverage sets, wildcard flags, bindings, property
messages, persisted settings, resource types, placement and provider
errors. It counts calls at each export every iteration. The first
version missed a compatibility request on an action refusal. The
corrected version always checks a list on the same path first.

The [sampled audit](oracle/mutation-audit.tsv) seeded 360 edits in
nine files. After replaying initial survivors, 359 failed checks and
one timed out in Wasm. The timeout is inconclusive. The separate
[directed suite](oracle/mutations.tsv) accepts only a changed result
or byte mismatch against an unchanged control in the same module.

## Comparison with Rust

The first two workloads call the strict string arm checker with 12
distinct literals or a repeated last literal. The provider workload
visits 16 uses of a component with one injected bool. The public
workload checks that same parsed file using shipping Rust and the
checker with these six adapters installed. Both public builds first
compare the component types. Parsing runs outside the timed loop.
Section measurements call the same private entry in optimized Rust
and the adapted library. They include projection and disposal.

The [raw pairs and allocation traces](oracle/bench.txt) use compiler
91ed8193 and rustc 1.100.1. Three arms rotate in each batch including
a duplicate Rust control. Discard three warmups. The 21 measured
batches contain 256 invocations each for sections and 64 for public
checks. Times are marginal medians per call. Relative changes are
medians of paired ratios with 10,000 bootstrap resamples. Memory
is requested heap bytes and allocations including reallocations,
averaged over four calls. Stack usage and peak live memory remain
unmeasured.

| Workload | Rust ns | K adapter ns | Change | 95% paired interval | Rust bytes / allocations | K bytes / allocations |
|---|---:|---:|---:|---:|---:|---:|
| match | 365.1 | 976.6 | +157.49% | +145.42 to +167.16% | 998 / 15 | 2,230 / 25 |
| reject | 338.9 | 899.1 | +166.06% | +165.14 to +168.00% | 395 / 14 | 1,600 / 23 |
| provide | 988.3 | 2,642.7 | +171.87% | +167.67 to +177.10% | 1,508 / 16 | 21,500 / 99 |
| checker-patterns | 23,564.5 | 27,827.5 | +11.69% | +9.49 to +15.16% | 101,231 / 878 | 121,807 / 967 |

All intervals exclude parity. Median shifts between the Rust
controls were at most 0.32%. The private provider path requested
about 14 times the heap bytes of Rust. Even the public path still
took 11.69% longer. These measurements include the boundary and
cannot isolate the cost of the K walk. The separate joined comparison
in [the parent research](../research.md) includes earlier groups.

## Integrated profiling work

Record the lengths of arena and result loans on each retry. Compare
a reusable caller allocation with a bounded batch of requests for
the same 16 uses. Stop the batch on the first failed provider and
test the first-refusal case alongside successful repeated uses.
Check cache depth, captured outer slots and scope counts again.
Compare incremental name indexing against the scan as the number
of providers increases. Recheck both the private and public pairs
after any optimization. Retain all runtime bounds and ownership
checks.
