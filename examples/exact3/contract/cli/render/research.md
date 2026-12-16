# Render study

## Scope and evidence

[Observed] The checkout already has K implementations of both source files
and an adapter. The initial [lead study](../research.md) captured two fmt
fixtures and the two overlay refusals. The separate EOF case in
`formatter_refuses_unknown_flags_extra_paths_and_invalid_source_without_writing`
changes both whitespace and the final terminator. The group oracle reads its
original literal, invokes the pinned printer and diff, and compares every
output byte on all three K builds. This catches regressions a check for
the presence of the newline marker alone would miss.

[Observed] The native modules share CliSpan, CliChange, CliWriter, CliRange
and CliDiagnosticKey directly. Only the Wasm driver concatenates the files.
The backing loans are synchronous. No new local replacement of a base
helper or dependency schema is needed. The staging, ownership and benchmark
rule are in [README](README.md).
