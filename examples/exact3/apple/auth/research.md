# Apple auth port study

## Sheet end

The first five fixtures come directly from the literal calls in
`tests/sheet.rs`. `oracle/vectors.rs` evaluates the original crate.
The original Rust return owns a string on success. The K entry borrows
a destination, distinguishes cancellation from authorization failure
and writes a full UTF-8 prefix only on success. Its short-buffer refusal
is private to the binding. The typed wrapper can always lend enough
space for the original bytes. A successful copy entails one extra
validation compared with Rust's already-typed string.

The build uses the checked native bindings and full Lean verification.
Partial proof counts describe residual checks, not wrong answers.
The choice to test publication separately follows LLP 0037, “Can the writer
describe its result?”. The port does not rely on pointer width for lengths
or error codes (LLP 0041.004, “One decision before verification”).

## Dependency ledger

* The Exact3 secrets library provides sec_name and sec_wait. Grants
  supplies UTF-8 validation, byte views and the secret-name predicate.
* The checkout has no auth/oauth implementation. This port needs only
  the callback validator and two answer tags. The original dependency
  still defines the public Rust types and runs the session controller
  in integration tests.
* The native Security and Core Foundation interfaces require host
  references. A test double owns its own values, calls and failure
  schedule. No live user credential is a fixture.

## Scope

Measurements cover the named operation in the README. They provide
no evidence about device latency, storage durability after a crash,
or memory pressure on iOS. The experiment does not replace shipping
Rust. No independent review was requested under the lane rules.

## Baseline

The initial [raw pairs](oracle/bench.csv) on macOS arm64 each contain
100,000 calls and a Rust repeat. Both paths requested 25,000 allocations,
800,000 bytes, in the counted Rust allocator. No K heap allocation is
needed for answer. These are cumulative allocations, not peak resident
memory. The time includes the generated K binding and validation of the
returned String. K was slower in eight of nine pairs. The repeat control
varied between 1.31 and 66.38 ms. Host contention makes a relative
estimate unreliable. None of the timings justify a shipping decision.

## Widening the borrow boundary

Grants now supplies the URL authority, punycode, Unicode normalization,
IPv4 and IPv6 logic. The committed copies use the grants lane's current
text and Unicode data plus base text snapshot 006. The secrets lane
consumes the same name validator. The program joins these providers in
the order in `sources` because they share private declarations. Native
public integer record imports alone cannot replace the join.

The local OAuth stand-in aa_callback and aa_fields validate the custom
scheme, reject credentials and fragments and compare decoded field names.
The query checker compares UTF-8 scalars with replacement on decoding
failure. Rechecking previous fields costs quadratic time in the number
of callback fields. This avoids a heap table, unlike Rust's BTreeSet.
Only the authorization host needs an IDNA decision. URL scratch space
is caller-lent. The grants provider has finite Unicode work arrays.
Testing a grammar is weaker than proving equivalence to the entire URL
standard, particularly on unusually long international labels.

The K hold routine keeps the deadline policy, state slots, modes,
identity, four-attempt budget, marking and failure probes. The host owns
Instant, errno and descriptor representation. Rust panic or unwinding
cannot be observed as a normal K completion. A rejected permit publishes
nothing and consumes no further host call. A missing update, duplicate add
or even duplicate update causes a new identity check under a lease.
