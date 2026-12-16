# Response to the audit of 2026-12-15 (verdict REFUTED)

The audit is `$LANE_ROOT/AUDIT.md`. Each finding is listed below with
what changed and the check that now covers it. Counts come from the
run recorded in [evidence.json](evidence.json), under the compiler that
`$K_PIN` names there. In this document, "vectors" means the Rust answers
in [plans.bin](oracle/plans.bin), replayed by K under `laser test` (three
native builds) and on wasm32.

## F1. `emit_codec` dropped `defaultContext` when an ancestor tab shares a context's name

* **Change.** `web_routespec_ancestor` (codec_emit.lsrk) now accepts an
  ancestor tab when any route with the same name is a context. This is
  Rust's `tab_contexts.contains(name)` test, by name and not by row.
* **Covered by.** `routespec_ancestors` (oracle/sample.rs) captures the
  auditor's case A1 and its variants: the second `t` not a tab, a parent
  past the table, `u32::MAX - 1`, `u32::MAX`, each with and without
  splits. All are vectors. The million-spec generator
  `routespec_generated_codecs` (oracle/grammar.rs) draws route names from
  five values, so names repeat and ancestors are often tabs that share a
  name. It compares `emit_codec` with Rust on 1,000,000 specs and keeps
  400 of them as vectors.

## F2. The mutation gate did not guard the analyzer's stack handling

* **Change.** The gate is now every fault `kmutate` can seed, in every
  implementation file (3,691 faults at the start of this work), not four
  samples per file. It replays a corpus that grew from 336 cases to
  5,044 Rust observations in 268 data-driven tests (see "Mutation gate"
  below). The bytecode generator also emits NativeProps (46), Command
  (35), Send (41), Map and Filter with backward targets (48, 49), loads of
  every slot (6), Some and Unwrap (5, 32). Slots now carry list, option,
  list-of-option and option-of-list types over the router's Entry type.
  The first 400 generated programs are vectors.
* **Covered by.** M3 (`flow.lsrk:98`, depth mismatch ignored), M4
  (`url_inputs.lsrk:124`, NativeProps pops `a`) and M8
  (`codec_read.lsrk:21`, empty enum variants kept) each fail the replay
  now. The auditor's programs B9 and B10 are captured from Rust by
  `routespec_boundaries` (oracle/probe.rs) with both field indexes. The
  full sweep result is in [retained.json](oracle/retained.json), and
  each remaining survivor has a reason in
  [mutation-survivors.tsv](mutation-survivors.tsv).

## F3. K refused Map/Filter whose callback end is at or before the instruction

* **Change.** `url_inputs.lsrk` no longer returns -3 for a callback end
  at or before the instruction. Like Rust's `analyze_range`, it analyzes
  the empty callback as unknown and continues with the instruction's
  successor. A self edge is joined in the current range.
* **Covered by.** B1 (`48 0 0 0 0`), B2 and B4 and their variants are
  Rust vectors from `routespec_boundaries`, at both snapshot values. The
  generator emits backward Map and Filter targets (case 23).

## F4. The evidence did not reproduce byte for byte

* **Change.** The check records what ran: `laser --version` (and fails if
  its commit is not `$K_PIN`), `rustc --version`, the joined program's
  hash and the Lean totals of this run. The joined program and the Lean
  totals depend on the sanitize and facts groups too, so they change when
  those groups change. The counts owned by routespec (vectors, generated
  comparisons, sweep) are separate fields.

## F5. One adapter path returning the Rust answer would have passed

* **Change.** A per-path skip test runs every adapter entry first
  normally, comparing with the unmodified Rust. It then reruns the entry
  with each K export it calls suppressed: the export returns 0, then -99,
  without calling K. The entry must have called the export and must panic
  or change its answer. The check fails if any export the adapter calls
  is not exercised this way.
* **Covered by.** `diagnostics(paths=True)` in oracle/check.py with
  oracle/intercept.rs, codec_paths.rs, location_paths.rs and url_paths.rs.
  The current run refused 26 entry/export pairs and left no export
  unexercised. `bypass()` (all exports return 0 at once) still runs.

## F6. `pack_spec` overflowed on `parent = Some(u32::MAX)`

* **Change.** The adapter packs a parent of `u32::MAX` as a marker span,
  since the one-based column cannot hold it. K prints it as
  `"parent":4294967295` and `"anc":[4294967295]` exactly as Rust does.
  The location projection (`location_rows`) refuses a parent outside the
  table with -3, and the adapter panics on it. Rust's `location_rows`
  panics there too, indexing `plan.routes[p]` past the table.
* **Covered by.** Vectors from `routespec_ancestors` with parents
  `u32::MAX - 1` and `u32::MAX`. The million-spec generator draws
  `Some(u32::MAX)` for one parent in six. `test_web_routespec_location_modes`
  pins the projection's refusal on both sides of its limit.

## F7. Rust's `shared_href` panics on malformed bytecode where K answered

* **Change.** K returns -4 when the bytecode fails to decode before a
  sensitive prefix decides the answer. The adapter turns -4 into the
  same panic ("DecodeError ...") that Rust's `unwrap` raises.
* **Covered by.** `routespec_href_decode` (probe.rs) captures five
  malformed bodies with Rust's outcome (sensitive, not sensitive or
  panic). The link generator's first 256 programs are each single opcode
  byte, and every one of 1,000,000 is compared, panics included. Its
  first 400 are vectors.

## F8. Growth with route count

No correctness change was needed. Name collection now uses a hash index
(names.lsrk), so `param_names` and `all_query_names` no longer scan the
list once per name. Per-route ancestor and context scans remain linear,
so emitting is quadratic in routes, as `param_names` is in Rust. Timing is
outside the gate (PORTING.md). The bench workload is unchanged.

## Found during the repair

* **`emit_guards` hold slot.** Rust finds the hold slot's index with
  `reached.binary_search(&slot)` over the list as the caller gives it.
  K scanned linearly, so the two differed whenever the list was unsorted
  (for example `[1, 0]`). New plan variants captured this difference.
  K now runs the pinned toolchain's `binary_search_by` step for step: one
  probe per halving, no early exit on equality. A transcription checked
  against rustc 1.100.1 agreed on all 109,225 searches over every list of
  up to seven elements drawn from four values. Every reached list of up to
  four elements over four slots is a Rust vector.
* **Stdlib arity.** flow.lsrk's table of call arities left out the locale
  argument that Rust's `Stdlib::arity()` adds to formatTime, formatDate,
  formatNumber and formatDay. A call to one of them therefore left one
  value on K's abstract stack that Rust had popped, and a later field read
  could resolve differently: `LoadSlot(Entry); 3 Number; Call
  formatTime; Pop; Field url` gave "url" in K and "query or fragment" in
  Rust. The fault was found by a new probe, `routespec_stack_discipline`
  (generated.rs). For every opcode and every Stdlib call it loads an
  Entry, pushes k numbers, runs the instruction, pops m values and reads
  the url field, so the answer depends on the exact pop and push counts.
  3,192 programs are compared with Rust at both snapshot values, and all
  of them are vectors. The table is fixed, and the check now derives it
  from `plan/tables/format.json` in the Rust tree and fails on any
  difference (`stdlib_arity` in the evidence).
* **The mutation harness counted its own failures as refusals.** After a
  merge, the lead's join placed another group's module after routespec.
  `mutant.py`'s assertion that the joined program ended with routespec
  then failed for every mutant, and kmutate counts any nonzero exit as a
  refusal. The replay now substitutes the routespec chunk in place, and
  the unchanged copy is compiled through the same path. kmutate's baseline
  run therefore fails on any harness fault. No recorded result came from
  the faulty run: it was stopped and discarded.
* **`admit` and `diagnose` had no vectors.** They were compared with
  Rust only through the adapter (24 comparisons in the diagnostics
  stage), so the mutation gate never saw them. The capture now hooks
  Rust's `admit` (operation 18: the input kind and the one-based site it
  refused, or none) and `reject` (operation 19: the full message and fix,
  provenance failure included). `routespec_admissions` and
  `routespec_admissions_in_regions` (probe.rs) drive them over plain
  bindings, matches, links, and bindings inside nested each-regions over
  the router's tabs and stack entries. Source paths are relative, so a
  provenance failure reads the same on every machine.
* **Portability.** `check.sh` no longer sources a lane file or derives
  `RUST_TREE` from `LANE_ROOT`. `sweep.py` no longer wraps its command in
  the lane environment. No script names a lane or an absolute path.

## Mutation gate

[TO FILL: per-file totals]

## Coverage after the repair

[TO FILL]
