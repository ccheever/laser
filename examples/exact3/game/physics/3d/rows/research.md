# Scalar contact and joint rows

The row header uses the frozen P3Row. P3RowWork owns two endpoint values,
four point slots, the current normal, active point order, two cross
terms, support slop, rolling impulse and visit count for a single call.
The caller gathers two endpoints and publishes the returned values.
The private slots keep anchors, impulses and point terms adjacent.
The solver still owns body and row indexing in the Cargo adapter.

The operation numbers of p3_row_apply select prepare, refresh, refresh
for relaxation, capture, warm start, solve, relax, bounce and rolling
resistance in order from zero to eight. The Rust projection uses
p3_row_access before a mutable two-body loan. The disjoint errors
retain their Rust messages. A joint bounce or a soft joint relaxation
returns before the loan. Inputs to the private operations have at most
four points and a valid prepared permutation, as in the caller.

The observer gets bodies and contact from tests/unit/held.rs unchanged.
It records order, all slots including stale ones, coupling, flags, both
velocities, support gaps, relative velocity, response, rolling impulse,
width and visit count. Cases include singular tangents, tiny diagonals,
thin contacts, coincident joint endpoints, disjoint errors, positive
separation, threshold equality and a seeded series of mixed contacts.
The checks compare binary32 bits including signed zero, with NaN by
class. The original test files stay byte-identical in the projection.

The first speculative bias mutation survived because positive gaps
were swept and therefore inactive. Positive unswept gaps and adjacent
representable bounce distances now reach those branches. The observer
also checks the exact panic text for repeated or missing endpoints.
The first projection of these errors used a static string where the
Rust slice loan reports an owned String. The adapter now preserves
the payload type as well as the text.

Run `./rows/check.sh` for differential checks, `./rows/check.sh integrated`
to add the selected original suites and dependent, or
`./rows/check.sh audit` to replay the committed vectors in Wasm.
The scene suites also call the Rust batch scheduler and packed solver.
Their test totals alone cannot justify replacing either.

The broader audit seeded 40 edits per implementation file. It rejected
100 of 120 with the first 503 vectors and no timeouts. The next ten
cases cover a negative zero gap, zero rolling budget and inverse
inertia, unconditional contact ordering, zero restitution, exact
thresholds, stale slots and a subnormal warm start. The replay checks
the transient bounce flag even after reset. All fourteen changed
behaviors now fail targeted mutations. Six equivalent changes are
in mutation-survivors.tsv.
