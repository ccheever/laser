# Inline support and absolute layout

Run `./support/check.sh` from the flex directory. It rebuilds the
generated ABI, observes the pinned flex tests and ten supplemental
tests in a scratch copy, compares the exact captured stream with
[the fixture](oracle/support.xz), and runs the linked suites.
`./support/check.sh mutate` samples 40 faults per source at seed 1.
`./support/check.sh bench` emits the paired process measurements.

## Ownership

The parent lends storage. K chooses when to initialize an item, append
a line, reserve a larger buffer, descend, measure, release or publish.
A returned status is a request to the adapter. Only the arena, leaf
provider, tree, cold cache and budget services touch their own private
objects. The adapter packs and unpacks fields in the scratch copy.
It holds borrowed Rust slices and synchronous call frames across a
request. K retains no pointer to them.

| Source | Entry and responsibility | Caller obligation |
| --- | --- | --- |
| slots | Empty item and line, last line index, epoch comparison, solver tag | Lend 60 or 19 writable words for initialization |
| compact | Packed option, flags, margins, ratio, resolved bounds, baseline and clipping | Supply marked options and raw length words |
| admission, scan | Child and root checks, depth, cache updates, next child and unique flexible index | Supply the requested style or nested result and enact a cache write |
| freeze | Initial freeze and all passes through the shared resolution cursor | Copy the five changed words per item only on success |
| loans | Prebuilt fragment holds, line growth, clipped overflow and child space | Release the returned old hold once, or transfer it to the owner |
| leaf, probes | Cross measurement and memo update, maximum content, percent dependency | Measure or descend only on request |
| absolute | Child sizing, space, offsets, reuse, cache, solve, release, observation and scroll bounds | Keep at most one returned fragment until K releases or publishes it |
| root | Parent size, placement loan, charge, proof, overflow and insertion key | Publish the parent once after all children succeed |

The first 100 style words match the geometry projection. The absolute
child uses 61 more words for insets, position, dimensions, recording,
slot, cache eligibility, parent scroll style and four signed wide bounds.
The remaining words encode Calc terms. A separate 29-word response
carries previous, cache and solve results, a fragment view and up to
three measurement replies. The 48-word result requests one operation.
The parent has a 112-word prefix and a 33-word result. The API owns
the original environment, identity, provisional state and cache objects.

## Evidence

Operations 0 through 15 cover compact values. Operations 16 through 21
cover admission. Operation 22 compares every mutable line column.
Operations 23 and 24 check visit order, cached answers, height or depth
refusal, counts and sole-child selection. Operations 25 through 30
compare hold transitions, growth, fragment views and child spaces.
Operations 31 through 35 compare leaf, intrinsic, dependency, absolute
child and parent results. Operations 36 through 39 cover initialization,
last line and previous epochs. Failed measurement and missing nested
solver cases exercise cancellation. Fresh storage tests start from
nonzero backing. Separate Wasm calls test short and exact loans.

Only the test decoder uses the 8,192-word projection limit. The checks
reject an oversized record before encoding. The production adapter
sizes each loan from the actual inputs. See [research](research.md)
for limits on performance claims.

The oracle contains 1,822 lines of drivers, probes and replay code
plus 844 lines under oracle/adapter. Counts exclude generated bindings,
the entry script, the fixture, mutation results and timed samples.
