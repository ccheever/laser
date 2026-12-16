# Preflight fixture dependencies

At the merged revision the targets, manifest, driver, command and
analysis groups contain coverage ledgers only. The group plan calls for
cli_preflight. No such implementation is available to link. Rust still
resolves packages, checks schema and saved admission, parses and lowers
programs, constructs plans and produces the diagnostics. The publisher
uses a Rust filesystem host. The four rows therefore remain partial.

## Integration

The unmodified template test fails at tests/it/miswiring.rs:617.
Its unwrap_err receives an Ok plan. The adapter returns the same
failure as stock. The group's oracle/stock-failure.log records the
output with the thread number normalized. No test was removed.

The earlier rustdoc E0463 at agent/mcp/src/dev_preflight.rs:10:5
is resolved. Both rustdoc and rustc need the generated dependency
directory. Both builds now pass the 19 exact-agent-mcp tests and the
doc-test step. Earlier startup stalls in dyld also cleared.

## Limits

Lengths are checked before crossing the u32 ABI. The adapter rejects
a packed store larger than u32::MAX before publishing any rows.
The original Rust types can represent larger stores on 64-bit hosts.
The scratch adapter cannot stream a single larger field or process a
larger table in pieces. This remains a limit on adoption. The three
component comparisons do not establish end-to-end performance parity.

## Friction

No compiler change requested. For a text callback K reconstructs the
short successful prefix with cli_compile_begin and cli_compile_resume.
A direct loan of the pending CliCompileCall across the host callback
would avoid repeating that prefix. The shared K types and arena loans
work inside the K join. The unavailable driver and target producers
prevent moving the remaining parser state and callbacks into that join.

Cargo emits libraries and proc macros under multiple output paths.
The harness now reads Cargo's artifact stream to locate them. No
fixed dependency directory is required.
