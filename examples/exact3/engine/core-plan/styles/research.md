# Styles experiments

## Fixed colour

The first comparison uses the unused token in hello/bound_display.rs,
then varies the value, kind and query. Rust reads the original Plan through
THEME.colour. K borrows a flat row table and returns the original byte
span. Its lookup validates spans and UTF-8 and preserves first-match
semantics. Neither lookup allocates. A separate generated comparison
changes one million inputs in the value slot. Plan construction and
conversion are outside the benchmark. Keep shipping Rust. Peak RSS
includes the executable and plan and cannot isolate a borrowed slice.

The first native baseline on the release pair measured a median K/Rust
time ratio of 10.71. The results in baseline.json vary widely. The Rust
input is already trusted while the K ABI checks the complete byte ranges
it reads. The benchmark includes the ABI but excludes packing. There is
no evidence of performance parity.

## Staged operations

The standalone join uses the same bound types and requests as session.
The num decimal grammar and binary conversions are from the num port,
and the font range, overlap and keyed schedule come from core. The
selected core declarations are taken from the copies under vendor/core.
The lead already supplies the bound definitions, Num records and base
text helpers, so join.txt omits those standalone dependencies.

A fixed storage slot for the column dispatch id suffices for replacement.
The typed static host callback still needs representation in a shared
store. K cannot reclaim the Box leaked by the Rust adapter. For panes,
separate saved and candidate sets keep a rejected core turn from
overwriting the old style. The session must still loan an ordered store
and publish the candidate. A local observation starts from gaps supplied
by the caller. It does not prove that the caller walked the correct tree.
