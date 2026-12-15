# Schema response to the first independent audit

The audit refuted the rung 3 claim. [Coverage](coverage.csv) now stops at
rung 2 for all four files. Three sources are partial and all five cases
in the Rust test file are replayed. The Cargo checks exercise a mixed
implementation. Shipping Rust stays in place pending independent review
and evidence of performance parity.

## F-S1 — duplicate base symbols

The auditor's Linux link failed on laser_base_ascii, laser_base_scalar,
laser_base_validate and laser_base_case. Removing export annotations left
global definitions in both archives. On macOS, nm confirmed the duplicates
even though the linker accepted them.

The hosted generator, reader, row store and base now compile together.
The Cargo overlay links only librows.a. The portable generator still
has a standalone library for its own clients. In [the check](oracle/check.py),
nm verifies exactly one definition of each reported symbol, the digest
and the row unpacker, and rejects duplicate public Laser definitions.
[The overlay](oracle/integrate.py) builds the unchanged plan and observe
suites and the native boundary tests. This lane has macOS arm64 only.
The coordinator's Linux rerun remains outstanding.

## F-S2 — digest results and refusals

Commit 47285b427 recorded the reproductions before the K fix. Seventeen
of the 32 audit and short cases failed on all three backends. After
618e99938 all 32 passed. The original pinned constants were unchanged.

| Input and operation | Before | Rust and corrected K |
|---|---|---|
| Pinned schema plus a table with null name and empty fields, table digest | fabc869856c168d1 | f91670d8033a61a7 |
| Empty object, core digest | dce6caab94258acb | d403b73618be3f14 |
| Only a tables array with one table named a, core digest | 03d18ddc82f506b2 | c6ed28fc052c9b56 |
| Same document, table digest | K status 2 | K status 2, adapter panics like Rust |
| Number 7, core digest | 44343f2d32d18a2b | K status 2, adapter panics like Rust |

Core indexing promotes null to an object, inserts null at missing keys in
sorted order and refuses other scalar and array roots. Immutable selection
treats an absent name or extension like null. Table selection precedes
recursive prose removal. The ABI preserves the output sentinel on refusal.
The [Rust harvester](oracle/harvest.rs) captures both digests and panics.
The check compares its entire output to committed vectors, executes those
vectors in K and repeats the harvester through the hosted adapter.

An extra [cross-product check](oracle/cross.rs) initially found 18 failures
in 10,800 comparisons. Commit 2958f22f6 added failing scalar and nested
signed-zero cases. K now treats the two floating zeros as equal during
selection and preserves both spellings when hashing. The same check also
covers numbers inside strings, integer zero, nested objects, existing
opcodes and last-key prose. The tested input domain is the K JSON reader's
supported depth and slice sizes. These comparisons sample that domain.

## F-S3 — four accepted mutations

The short replay now applies all four changes separately. A mutation
must build and fail a test in the three-backend run. The check records
each reviewer ID and its failure count in [evidence](evidence.json).

| Mutation | Vector that distinguishes it |
|---|---|
| s1, retain only false table extensions among present keys | mixed_ext includes null, a string, a number and true |
| s2, keep every non-string opcode extension | nonnull_ops includes false, a number, an object, an array and null |
| s4, retain a comma before a final prose key | last_prose places an uppercase key before the prose |
| s7, never match an absent name | missing_name selects both missing and null extensions |

## F-S4 — ownership at integration

The direct K replay exercises arena allocation, edits, rollback and
materialization. In the Cargo overlay the Rust caller obtains an
unrestricted mutable Vec reference. Rust owns allocation, resizing,
edits and the typed row values. K checks indices, decodes lent rows and
steps iterators. The Rust build bridge also deserializes declarations for
companion generators. Its digest adapter serializes a Value and constructs
a single-table document. The [coverage notes](coverage.csv) identify
each remaining responsibility. Successful Cargo runs cannot promote
these rows while that division of work remains.

## F-E1 — rerunnable evidence

The full check runs kmutate on all 16 owned K files, or validates fresh
separate runs as documented in [the README](README.md). It checks the
compiler and input hashes, exact fault sites, mutations and outcomes.
The [fault log](oracle/mutations.tsv) records timings separately from
the [survivor explanations](mutation-survivors.tsv). A direct message
writer test now reaches the scalar-table refusal hidden by the public
entry's earlier guard. A second test compares present and absent tokens
in both orders. The cursor file declares a record only.

The runner takes pins and tools from the environment and uses Cargo JSON
artifact paths. The lead's generated constants and typed rows are checked
in under ../generated. The emit command regenerates them from the local
compressed schema and verifies byte equality without a Rust source tree.

## Final local rerun

Clean archive 166150558 passed on macOS arm64. Each K backend ran 129
distinct tests and 38 short repeats. All 19 explicit mutations failed.
Of 569 sampled kmutate changes, 560 failed and nine were equivalent.
The two Cargo suites passed 164 and three tests with three existing
plan ignores. All five adapter boundary tests passed. A separate emit
with RUST_TREE unset reproduced the generated files. Neither run changed
the archived schema directory. See [the receipt](evidence.json) for the
commands, compiler checks and unsupported hosted Wasm probe.
