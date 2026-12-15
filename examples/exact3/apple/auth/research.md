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
