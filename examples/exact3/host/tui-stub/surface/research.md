# Surface and wire observations

## Sources of answers

The stock harness compiles the two contract literals from
tui_integration.rs. Its 17 signature queries include misses and
parameter order. The frame probe uses the surface ID in the test and
a real Ibex VM, SurfaceStore and JS calls. It checks 45 presentations
and 22 mount guards. The terminal provider supplies the parsers, byte
counts and failure text. The adapter passes the validated fields to
the Rust store. K handles saturation, malformed UTF-8 and precedence
when more than one option is invalid.

There are 32 steps in a live registration, staging and retirement
trace. Recorded observations include the store generation before and
after, wake count, callback digits in invocation order and a dropped
acknowledgment during staging. Six invalid JS calls supply diagnostic
strings. Detached buffer diagnostics and short descriptor loans have
direct K tests. A second VM reports five Object.keys sequences covering
the top-level methods, a handle, capabilities, geometry and a present
acknowledgment. K chooses the names, opcodes and field order. The host
installs the functions and reads live values.

Wire cases use a hand-built Plan from the stock PlanBuilder. Each
successful argument conversion round-trips through the reference
encoder. The 96 K assertions cover tag decisions, scalar reply bytes,
lists and records, and nesting through depth 64 and refusal at 65.
The admission tests compare error classes. Rust still formats and
prefixes conversion errors. The linked probe also checks transient
root balance after a missing record field and an invalid list item.
K supplies every reply extent with the Plan writer in an internal
arena, including the header for each nested value. Rust traverses the
VM, performs coercions, maintains roots and accumulates the extents.
The reference Plan argument decoder remains in the adapter.

The generator compares one million keys, one million inputs for each
of format, raster and fit, and one million UTF-8 wire strings. It
compares valid input to the provider and refuses invalid UTF-8 before
passing it to any Rust str interface. The full check includes two
million more phase and overlay comparisons. Input streams share atoms
and seeds. These counts describe comparisons, not unique strings.

## Failures and changes

The first signature mutation pass reported two survivors. The comparison
`end<start` changed to `end<=start`, and the input name validation changed
to false. Empty names and malformed names with a different query now
exercise both cases. The final pass refused all 40. Four frame mutations
preserve the same saturation or short-loan result. See the reasoning in
the root mutation-survivors.tsv.

The initial frame challenge stopped at
`ValueError: too many values to unpack (expected 1)`. A mutation
pattern occurred in two modules. Every explicit mutation now names
its target module and asserts a single occurrence there.

The first listener test reported
`[LSR1003] Error: cannot .take_mut(...) on read-only Slice`. Repeating
edit for each parameter corrected the loan. The minimal source and
full diagnostic are in the root BLOCKERS.md.

A separate Cargo check of the scratch adapter was stopped during
dependency compilation. The full Cargo builds exercise the same code.
A hand-assembled scratch probe then printed
`error[E0432]: unresolved import crate::tui_abi` after replacing the
harvest source. Appending the generated module in the scratch probe,
as the full driver already does, fixed the import. The unchanged and
adapted packages subsequently returned identical answers.

## Limits

All provider files are unchanged. No replacement VM, collector or
terminal store was synthesized. JS effects, host memory lifetime and
the aggregate traversal remain with the Rust adapter. Fault injection
does not exhaust VM allocations or prove behavior under arbitrary
reentrancy. No surface or wire file is reported complete.

## Integration milestones

The first signature run passed 53 cases per arm and 31 explicit faults.
An isolated frame compile reported LSR0102 for base_find, base_padded
and base_encode64. Adding the unchanged snapshot 006 codec and radix
helpers resolved all three. The frame run passed 60 cases per arm. The
session run reached 63, wire conversions 74 and property order 76.
The last run also passed 76 on Wasm, refused 50 explicit faults and
matched the same 15 named integration tests before and after adaptation.
