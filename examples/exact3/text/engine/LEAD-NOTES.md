# Text engine integration

The frozen interface and join order are in [PLAN.md](PLAN.md).
All nine groups were taken by the lead in dependency order. Each row
remains marked lead because the integrated code still needs the host
operations in [BLOCKERS.md](BLOCKERS.md). The 37 paths are disjoint.
For the latest group and integrated results see [REPORT.md](REPORT.md).
The 78 shared declarations remain frozen. On 2f0700f0 plain read-only
record arguments and results work across modules when both sides
import the type. The joined unit still handles
mutable records and private contracts. The callback and loan cases
in oracle/limits remain reproducible. No other writer supplied a
replacement group in the merged tree.

The assembly follows GROUPS.tsv. Keep the native owners and their
separate release paths when linking. Function manifests cover the
joined engine binding. The instrumented test build checks successful
returns and the owner tests check admission, cancellation and drop.
The test harness retains Rust access to typed payloads across yields.
A replacement must preserve their lifetimes and the queue order.

## Flow

The [flow contract](flow/README.md) now includes the projected cell
page, shape indices, optional table selection and byte-index lookup.
The joined unit supplies these functions through the flow manifests.
Pass completed rows and sorted edges to the query helpers. Keep typed
box and atomic payloads in the producer until the last borrower retires.
Bidi supplies the edge control sequence as UTF-8 to TeItemsOwner.append
with virtual_edge set. The virtual sequence has a zero-width source
range. No shared layout change is needed.
