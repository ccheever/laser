# Calculation trees and comparisons

Run `./check.sh` here after loading the lane environment. In another
checkout follow the [parent setup](../README.md) with RUST_TREE,
CARGO_TARGET_DIR, LASER_CACHE_DIR, LASER, LASER_LEAN_CHECK,
RUSTUP_TOOLCHAIN, EXACT3_PIN and K_PIN. The target directory is
disposable. Use distinct target directories for concurrent builds.

* `./check.sh` verifies native and wasm32 with Lean, checks base
  bytes and compiler pins, rebuilds stock answers, runs O3, forced
  ASan and UBSan, Pilot and Node Wasm, then compares the integrated
  examples and both Rust suites. It runs the generated parser and
  numerical jobs as part of the same check. See [evidence.json](evidence.json).
* `./check.sh build` builds the production K without the Rust tree.
  KS_JOINED_CHECK=1 runs the group's replay for the lead.
  The slice mode replaces evidence with the shorter verification run.
* `./check.sh bench` rotates stock, integrated and control release
  executions. See [baseline.json](baseline.json) for raw timings and
  peak process RSS. Neither fault switch is in the timed build.

## What runs where

K tokenizes and parses math in length, font, grid and owner contexts.
It builds preorder pairs, reduces them in scratch, formats canonical
CSS and uses wire bytes as the comparison key. The reader reports how
far it got on errors. K checks the simplified tree by printing and
reparsing its CSS and comparing raw words. Fallbacks remain text until
substitution. The receiving row supplies its conversion. Segments,
title-bar availability and the link bit come from the environment.
See the [caller contracts](NOTES.md) for all modes, capacities and
ownership transfers.

K evaluates resolved leaves with optional percentage bases. It owns
the two index chains, free list and identity rules. The ABI still
takes a Rust mutex, hashes and compares generic keys, upgrades weak
references and retains public Arc, Entry and borrowed Node objects.
K publishes an immutable comparison pool per registered tree.
The host supplies backing and keeps the Rust node needed by callers
borrowing `&Node`. The masks are computed once. The evaluation scratch
contains only a fresh environment projection. The Rust host delivers
strict local-inset reads and receiving row conversions. The [ledger](coverage.csv) records these remaining
responsibilities. No shared or reference source is edited. In the
disposable overlay, separate module paths preserve the original
parser and wire files for the exact-schema digest.

The harness uses the lead's unchanged base snapshot 007, num, shared
comparison records, viewport, word and environment providers. The
group's own production files are separate from all scaffolding.
The Rust adapter uses 818 lines in bridge.rs, owner.rs and four
include files. The Rust observer, fixed and generated examples and
benchmark use 1537 lines. The Python harness uses 624 lines including
overlay.py with its inline Rust forwarding code. The K replay templates
use 889 lines. The arithmetic comparison adds 252 Rust lines and
16 Python lines. Counts exclude build outputs and parent harnesses.
The four intentional compiler diagnostics in repro/ are outside
SOURCES.txt and all production joins.

## Reproducing the checks

Positive tests always run. The [core receipts](oracle/controls.json)
come from a full pre-edit run on the same compiler. They cover the
[primary mutations](oracle/mutations.tsv) and six additional
[boundary changes](oracle/boundaries/mutations.tsv). Each original
negative report had a failed test and complete version-2 entries
on all three arms. The check regenerates each changed primary source
and verifies the digest against its original receipt. The core
does not call actions.lsrk. The positive replays use the entire
current production join.

The [combined-operation sweep](oracle/actions/sweep.json) has a
separate digest including actions.lsrk, its replay and its driver.
Both sets cover the compiler pin and binary, the source files, all
vendored and shared K, fixtures, vector bytes and relevant scripts.
A changed input invalidates the corresponding evidence. Rerun a
changed combined-operation sweep from the parent directory.

```sh
cmd='. "$LANE_ROOT/lane-env.sh" && python3 -B calc/oracle/actions/sweep.py'
kmutate calc/actions.lsrk --root . --fast "$cmd --fast" --run "$cmd" --max 40 --jobs 2 --out "$CARGO_TARGET_DIR/actions.tsv"
```

The fast stage runs just the focused Wasm tests. Survivors reach the
native and interpreter tests. Each surviving change needs a test or
a documented equivalence in [mutation-survivors.tsv](mutation-survivors.tsv).

Each traced binding is challenged before calling K and after the
real call with a default Rust return. An answer computed independently
of K would remain equal to the stock bytes under the challenge and
fail the sensitivity check. The checks record the exit status and
whether bytes changed for every binding.

The arithmetic check compares raw bits, including NaNs. The tested
host is Linux x86-64. CSS min/max explicitly order the two zeros.
Viewport and container bases use the host Rust min/max policy checked
on all four signed-zero pairs. AArch64 branches have synthetic cases
only. A second traversal on NaN results preserves operand bits across
a K bitcast that would otherwise canonicalize the result.

The generated comparison runs a million inputs per family. Accept
counts have different meanings. A raw wire node can be readable
while its canonical admission fails. A calculation can have an
accepted tree and still be refused by the receiving row. The
substitution count measures output availability before that row
runs. The two owner modes compare canonical CSS because transient
local-region and keyboard terms do not travel over the wire.

## Interface and ownership

The following table defines the migration boundary. The coverage ledger
records which operations already run in K. Caller scratch belongs to one
invocation. A failed parse publishes no tree. Only a successful intern
creates a persistent identity. A view expires on table edits.

| Rust interface | K counterpart | State owner |
| --- | --- | --- |
| MAX_VALUES, MAX_DEPTH, LARGEST, narrow | ks_calc_limits, ks_style_calc_narrow | fixed CSS limits, no mutable state |
| ContainerUnit and parse, Unit | ks_calc_unit and numeric unit codes in NOTES | parser and tree |
| EnvTerm, Node, Node::value | preorder pairs, ks_calc_value | tree owner and borrowed environment snapshot |
| Refused, parse, nonnegative_row, signed | ks_calc_parse, ks_style_calc_parse_nonnegative_row, ks_calc_signed | parser owns tokens, operator stack and refusal |
| grid, font_length, names_math, is_env | ks_calc_build and ks_calc_top | parser |
| substitutes, owner_expression, owner_tree | ks_calc_owner_decision and ks_calc_build | parser, temporary owner bindings |
| simplify, negate, sort | ks_calc_simplify, ks_calc_fold | scratch node arena |
| Comparison, Entry, intern, substitution, identity, node | KsComparisonPool and KsComparisonView, ks_comparison_find, ks_calc_next | comparison owner retains canonical bytes or authored text with row |
| Comparison::from_css, encode, decode, decode_font | ks_calc_parse, ks_calc_limits, ks_calc_write, ks_calc_write_text, ks_calc_read, ks_calc_entry and ks_calc_wire_tree | codec cursor and staging tree |
| Comparison::wide, value, undefined | ks_calc_hold, ks_calc_execute and ks_style_calc_narrow | immutable snapshot and evaluation stack |
| Comparison::css, Debug | ks_comparison_css, ks_calc_literal | caller byte sink |
| Comparison::resolve_substituted, substituted | ks_calc_substitute and ks_calc_sub_dimension | temporary token buffer, row owner supplies conversion |
| Comparison::reads, reads_local, reads_local_edge, reads_rem, has_percent, is_length_percentage | ks_calc_dependencies and ks_comparison_inputs | borrowed tree or text |
| Comparison::localized | ks_calc_localize then ks_calc_simplify | temporary tree |
| Table::new, intern, get, contains, Value::id, key, value, Drop | ks_calc_publish, ks_calc_lookup, ks_calc_retire | serialized dual index, caller transports weak references and locks |
