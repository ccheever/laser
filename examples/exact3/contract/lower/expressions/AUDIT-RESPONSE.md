# Response to the independent expressions audit

The review confirmed the seven assigned rows. Its 64 edge cases and
three million generated comparisons found no differing Rust result.
The changes below address the gaps in what our checks could establish.

## F1 — distinguish the live adapter from example controls

The old capture included a second shape implementation and direct calls
to the bindings. Its 60 bypass failures covered that combined executable.
They could hide a crate that called K and then ignored its answer.

The check now builds two Cargo examples in the disposable workspace.
Only expressions_harvest is given the example binding. The new
expressions_live executable excludes the private controls, shape recorder
and projection. It compares the public portion of the harvest with the
stock Rust capture, then checks the same public API fixtures compiled
against unmodified Rust. Comparisons include complete encoded plans,
mapped write locations and the invalid sort direction diagnostic.
An unused shape before an accessed record tests both its interned
field and the downstream type ordinal.

The crate run requires the entry set in oracle/adapter/entries.txt.
Each entry must change an answer or fail the process when bypassed alone.
The budget and collection width probes substitute refusals because zero
means success. The other probes return defaults. All three Cargo suite
traces must be subsets of the independently tested crate calls.
The old combined probes still run separately. Their additional entry
cl_expr_reads_write is called internally by K's cl_expr_write_scan and
has a direct control only. See rung3.probes.crate in evidence.json.

I repeated the reviewer's fault in scratch. I kept the binding call in
the crate's declare_shapes, discarded its return count and IDs, and
appended the reference implementation's two loops and is_module_call.
The normal public capture still matched. The bypass then stopped with
`AssertionError: ('crate', 'bypass survived', 'cl_declare_shapes')`.
The original adapter passed the same check. The published check retains
the unused-shape input and the per-entry bypass requirement.

## F2 — defensive refusals

* M10 now fails test_cl_expressions_static_duplicate_binding. The same
  requested name occurs once at either end of a valid projection, then
  twice around a longer prefix match. Refusal preserves the cache even
  when the caller requested initialization.
* M15 now fails test_cl_expressions_static_load_boundary. The last valid
  derive ID emits a two-word load. The absent ID refuses without changing
  the tape. One available word requests capacity first.

Each edit failed exactly its new test in an isolated run, with 100 of
101 passing. Both edits are permanent negative tests in the full check.
The other 14 independent edits already failed the reviewer's replay.

## F3 — scope of the result

The five complete source rows and the replayed operand suite describe
the group interface. Open assertion sides, statement arguments and enum
payloads call the partially ported typed expression visitor. The ledger
names those dependencies. Compiler update 6 permits borrowing storage
and direct K function parameters. It does not supply a checked generation,
lexical occurrence mapping or the type inference producer. The remaining
entry requirements and a runnable example are in BLOCKERS.md.

After the audit fixes, cl_expr_callback_scope took over layout, local
reservations, Map and Filter selection and sortBy instructions around a
typed arrow. The checked body still runs through the partial Rust visitor.
The twelve layout vectors, callback limit tests and live nested plans
exercise this boundary. Both bypass sets now require the new entry.

## Reproduction

Run `./check.sh` with the pinned tools, Rust tree and scratch directories
in the environment. The check regenerates Rust outputs, runs three-arm
and Wasm tests, injects targeted faults, runs kmutate per implementation
file and exercises both Cargo examples and suites. The K-only run needs
no RUST_TREE. This group has no private base fork. Its seven shared
modules matched snapshot 006 at audit time and now match 007 byte for byte. The audit stopped part
of its Linux mutation run early. REPORT.md records the local run separately.
