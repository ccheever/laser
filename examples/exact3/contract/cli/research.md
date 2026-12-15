# Contract CLI research

## Scope and dependencies

The render group uses base snapshot 002 for UTF-8 scalar decoding,
validation and decimal output. No local Exact3 stand-in is needed for
these operations. Vendor contains the available K files at c1d03708
for contract/syntax, engine/core-eval, filesystem, grants, layout/api,
layout/grid, modules/schema, num, plan and route. The remaining
dependencies have no implementation here. The other group writers
can consume these snapshots without changing their shared schemas.
No upstream test or coverage result transfers to this crate.

## Measurement rule

Measure the release implementations of diagnostic rendering on the
same preloaded UTF-8 inputs. Verify all output bytes before timing,
alternate order in each pair and keep the raw nanoseconds. Compare
allocations and peak resident memory as a baseline. No performance
gate or shipping replacement follows from these samples.
