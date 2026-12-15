# Contract analysis experiment

[observed] The first slice compares root declaration priority, span and message
on 48 inputs including seeded repeats. See evidence.json. K checks UTF-8
and allocates a diagnostic prefix within a loan. Rust owns parsing and span
storage. The two inline tests cover different passes and remain stock here.
The standalone tree transport uses forward child ranges and parent offsets.
The syntax port currently supplies the lexer and shared declarations only.
Base text comes from snapshot 002. No compiler or production Rust edits.

The planned workload is repeated analysis of the page-cycle fixture, measuring
both implementations including output allocation and recording peak RSS.
Timing is descriptive and cannot establish parity on this shared machine.

[observed] Gate analysis now closes request inputs through derivatives,
walks mutation continuations, checks change cycles and searches for the
first clock origin. The five inline inputs and one task clock case match
the entire check_all error stream. Repeated scanning trades space for time.
The analysis uses parent offsets and per-row visited words in place of
maps and recursive calls. Sequence options and multi-hop sends need
additional vectors. The local scoped operand projection and free-name
walk stand in for syntax walk and request_reads.

[observed] All 38 read-after-write fixtures agree on ordered IDs, authored
span indices, complete messages and related locations. Tests reject the four
source faults. K reconstructs prior writes from the preorder stream, uses
explicit expression frames and scans authored declarations for provenance.
The unoptimized scan can revisit a derive exponentially. Branch invalidation
after a join and overlapping component provenance need stronger tests.

[observed] Eight small actions add 16 checks of send errors and mixed
assignment warnings. A shared scoped guard walk handles conjunctions,
unions of equality literals, member paths and reassignment. Reconstructing
the guards of two statements avoids copying the Rust branch maps but is
quadratic or worse. Joined histories with divergent invalidations are a risk.

[observed] Initial adapter run failed the inline prefilter assertion
`assertion failed: later_read(&body[1..], &mut written, &derives)`.
The adapter tagged a supplied write as an allowlist. Correcting that
tag to 99 passed the unmodified test. The second run passed both tests
and 205 contract-lower tests with three ignored. Test-only K variants
implement the four injected Rust faults. The ordinary entry points use
the same K as the differential build. The initial timing in
oracle/initial-bench.txt compares just the gate subset with full check_all
and measures one mixed process. Discard it for any speed comparison.

[observed] The first integrated vector run reported 135/137 tests passed.
First-error cases 117 and 119 supplied only the first message's output
length, although check builds all errors before selecting the first.
The harness now supplies the full working space for this operation.
The oracle and returned byte comparison are unchanged.

[observed] Through the check pipeline 136 Rust answers passed native,
sanitizer, Pilot and Wasm. Fifteen source edits were refused. contract-lower
ran against ca_check, ca_check_all and ca_sends. The declaration checks
now include application capabilities and URL normalization (local stand-in
for contract-types). The local event table is from types/payload.rs and
types/selection.rs. The K syntax library supplies typed_event, using its
pinned number helper. Fixed-width row access joins the vendored sources
and analysis stages because the syntax library contains sums and nested
records. Arity propagation has concrete forwarding coverage but multiple
injected contexts and event-specific arity advice need further comparison.

[observed] Shortcut checks include the printable ASCII set and shifted
variants, keys produced by component arguments and Windows reservations.
Footprint rows add full result comparisons, not just the verdict, including
order, witness chains, clocks, cycles and visit counts. Sorted intrusive
lists share node storage. Frame and locality checks accept externally
supplied tables. Input conversion traverses the supplied action table even
when the query touches one entry. The Rust representation is faster here
for repeated queries. The output protocol assumes property identifiers,
action names and call-chain entries are nonempty identifiers or phrases.
