# Calls, action bodies and scheduled work in Laser K

**Type** Research
**Status** Experimental
**Date** 2026-12-15

Keep shipping Rust. The lane forbids reviewers. The Astra 6.3,
Fable and Neon seats remain open. No independent panel took place.

## What the port tests

The caller owns the syntax, declaration table, scopes and diagnostic
sink. K builds the first-declaration hash index, selects the spelling
candidate, resolves call heads, validates argument windows, walks
statement blocks, tracks visits and decides when a slot changes.
The adapter holds typed references across sibling calls. It applies
the selected writes and passes the original application values back
to K for the next decision. Every exported call returns an ordinal
or decision code and a byte count. A failed write or short scratch
loan returns the retry word. Neither buffer is published on retry.
The repeated call must see the same input and a fresh mutable loan.

The index, traversal and assignment rules cover different failure
modes. A duplicate name retains its first declaration. An argument
cannot be checked before the expression's own binders and the
caller's visible names have been considered. A rejected assignment
cannot refine a slot. A failed condition still visits both branches.
A failed pattern skips its body and still reaches the final coverage
check. A source provider may be queried only in the selected arm.

The supplied syntax tables provide host command names, spelling
distance, literal helpers and refusal text. The checks group lends
its hash probe. The algebra group supplies decimal and diagnostic
writers. Tasks consult the existing expression and scope providers.
The test application visits ordinary Rust syntax and retains the
unported inference and component providers. The joined comparison
also includes earlier K groups. This boundary remains expensive.

## Syntax and ergonomics

Named arguments helped distinguish a parameter offset from an
argument offset. The packed reply words are harder to read. The
type checker caught a shared prefix where a mutable workspace was
needed. The compiler also rejected a function returning only fixed
labels without a project root. A table of offsets works today, but
each edited label requires reviewing every subsequent offset.

### Sub-RFC for a static result lifetime

Allow an explicitly static slice result only when each path returns
a literal, an immutable module constant or a subview of one. Reject
stack-backed, caller-owned and mutable data in this form. Check all
branches before inlining, and preserve the existing pointer and
length representation. Compare the role table here with a direct
branch for every role, including multibyte labels and the empty
slice. Require identical diagnostics and no new runtime lifetime
checks. Measure code bytes and branch cost on native and Wasm.

### Sub-RFC for exclusive prefix loans

Allow a checked prefix of an edit loan to keep the exclusive mode
for one call. The parent must be unavailable for reads and writes
until that call finishes. Reject a second overlapping projection,
an escaping return and an alias passed as another argument. Test
zero length, full capacity and one past the end with the declaration
publication probe. Compare code and checks with two fixed arrays.
One shared buffer can reduce stack use if the projection does not
require an intermediate copy.

## Comparison design

The section calls the same private function resolver on optimized
Rust and the K adapter. A valid numeric `round` and a refused boolean
both include result disposal. The public comparison uses shipping
Rust on a parsed component with 16 actions, local values, conditions
and 32 text children. It checks component types before timing.
A duplicate execution of Rust provides a noise control. The three
arms rotate through positions. The runner discards three warmups
and bootstraps the median relative change over 21 paired batches
with 10,000 resamples. Section batches use 256 invocations and public
batches use 64. The allocator build counts requested bytes and
allocations including reallocations. These figures exclude stack
storage and do not measure peak live memory.

[Raw measurements](oracle/bench.txt) use compiler 9d7587d8 and
rustc 1.100.1. Times and allocation costs are per invocation.
The medians in the first two columns are marginal. The percentage
estimates use the paired observations.

| Workload | Rust ns | K adapter ns | Change | 95% paired interval | Rust bytes / allocations | K bytes / allocations |
|---|---:|---:|---:|---:|---:|---:|
| round | 207.8 | 351.2 | +68.50% | +34.02 to +70.05% | 32 / 1 | 2,080 / 9 |
| reject | 326.5 | 351.9 | +13.05% | +10.43 to +31.47% | 188 / 4 | 2,118 / 11 |
| checker-calls | 40,411.5 | 70,966.2 | +75.22% | +66.04 to +78.73% | 118,420 / 1,488 | 336,012 / 2,928 |

The duplicate Rust arm shifted by −1.17%, −0.97% and +0.60% in
workload order. The one-argument path performs nine allocations
through the adapter. Even the short refusal allocates eleven times.
In the [joined comparison](../research.md#eight-groups-through-calls)
the last fixture costs 198,654 ns per check against 63,776 ns in
shipping Rust. Comparing the two Rust medians shows why the gap
between the isolated and joined runs cannot be attributed to one
group. The joined run has its own paired Rust baseline. Neither
comparison establishes parity.

## Performance follow-up

Profile allocation and projection work separately from K execution.
An argument often passes through dispatch, the parameter provider
and the result provider. An invocation-local scratch pair could
cover all three with a reset between loans. For action blocks,
check whether an empty future list can skip projection of the
entire expression tree. Avoid materializing a copy of all remaining
let declarations for each statement. A cursor into the same index
would preserve lookup order. Retain early failure, re-entry and
nested binder probes when testing any change.

The benchmark covers a numeric function and short bodies. A wide
scope, a deeply nested expression and a long failing schedule are
separate risks. Keep the baseline intact until the integrated
profiling pass. Compare both the isolated and public workloads again
after changing the ownership boundary.

## Correctness and mutation coverage

The first generated case skipped assignment and argument errors.
The export counter caught that gap. Every iteration now issues
an unconditional write and a bad argument as well as a variable
expression. The deterministic seed is 0x42ca1927. Names include
embedded NULs, line breaks, Unicode, the 64-byte spelling boundary,
empty and lifted spellings. Rust str cannot hold invalid UTF-8.
The harness generates typed trees directly. It compares public
values, site coordinates, diagnostics, slot and parameter types,
write order and nested scope effects.

[The audit](oracle/mutation-audit.tsv) covers 560 sampled edits
to 14 files. Of these, 553 failed checks and two reached the
Wasm timeout. Five are equivalent on well-formed inputs. See
[the individual reasons](mutation-survivors.tsv). The seeded
sample uses the unchanged graph as a control and replays surviving
edits after adding probes. The directed campaign separately
requires an observed value or byte mismatch for each changed
implementation. A compile error or trap cannot supply that proof.

## Compiler update 5

The [repeat](oracle/bench-update5.txt) used 91ed8193 with the rebuilt
Lean checker and snapshot 006. It retained the same workloads,
build flags and result comparisons.

| Workload | Rust ns | K adapter ns | Change | 95% paired interval | Rust bytes / allocations | K bytes / allocations |
|---|---:|---:|---:|---:|---:|---:|
| round | 215.8 | 284.0 | +32.67% | +30.83 to +39.90% | 32 / 1 | 2,080 / 9 |
| reject | 350.8 | 476.9 | +30.97% | +10.62 to +35.77% | 188 / 4 | 2,118 / 11 |
| checker-calls | 45,843.8 | 84,091.1 | +77.48% | +71.86 to +125.28% | 118,420 / 1,488 | 336,012 / 2,928 |

The Rust control shifts were +1.30%, −0.28% and +0.13%. Requested
memory did not change. The gaps still exclude parity. The two
runs had different background loads, so the change in paired ratios
alone cannot establish a compiler speedup.
