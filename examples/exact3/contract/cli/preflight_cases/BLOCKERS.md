# Preflight fixture dependencies

The targets group contains only coverage.csv. The full admission entry,
selected package checks and saved-plan support are missing. The analysis,
manifest and driver groups also have only ledgers at the integration pin.
This prevents a complete K-backed run of the four test files.

## Friction

No compiler changes requested. The harness needs all of Cargo’s library
and proc-macro paths to link the unmodified Rust library with rustc.

## Integration

The stock template test crashes at tests/it/miswiring.rs:617. Its
unwrap_err receives an Ok plan. The same observed failure is saved
in the group's oracle/stock-failure.log. The dependent passed 19 tests
but rustdoc could not find contract. See REPORT.md for the pending fix.

## Machine startup

After the first integrated runs, the pinned Laser, contract and
exact-agent-mcp all stopped at startup. Laser stayed in _dyld_start,
with zero CPU time after five minutes. The minimal command
`"$LASER" --version` also produced no output for 15 seconds, then
timed out. Node behaved the same way. No K input is necessary and
there is no compiler diagnostic or syntax request. The outstanding
rerun includes the explicit limit in the warning adapter, generated
entry traces, rustdoc with the dependency directory and Wasm callbacks.

## Friction details

The shared compile and diagnostic layouts import directly from sibling
files. K uses a short replay of the prior stages to resume a text call
without lending Rust a private sum. A direct loan of the pending
CliCompileCall would avoid replay, but no extra language change is
proposed. No repeated K syntax or verification failure was observed.
