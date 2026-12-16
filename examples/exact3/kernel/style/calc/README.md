# Calculation trees and comparisons

Run `./check.sh` here after loading the lane environment. In another
checkout follow the [parent setup](../README.md) with RUST_TREE,
CARGO_TARGET_DIR, LASER_CACHE_DIR, LASER, LASER_LEAN_CHECK,
RUSTUP_TOOLCHAIN, EXACT3_PIN and K_PIN. The target directory is
disposable. Do not share it between concurrent checks. Keep Cargo at
two jobs or fewer when setting KS_FAULT_JOBS=2.

* `./check.sh` rebuilds K, verifies native and wasm32 with Lean,
  regenerates the Rust answers, checks the committed bytes, runs the
  optimized, forced ASan/UBSan, Pilot and Node Wasm replays, and
  compares the stock and integrated examples and test suites. It
  records mutation failures per fault and checks a skipped call for
  every live calc binding. See [evidence.json](evidence.json).
* `./check.sh build` builds production without reading the Rust tree.
  The lead uses KS_JOINED_CHECK=1 for its own mutation control.
  `./check.sh slice` writes only verification and replay evidence,
  replacing the current evidence file.
* `./check.sh bench` compares stock and integrated release builds,
  rotates a second Rust control through the order and records raw
  timings and process peak RSS in [baseline.json](baseline.json).
* After a full check, `python3 -B extra/run.py` compares another
  million random expressions, narrowings and rem literals with Rust.
  It uses the library and disposable stock tree from that check.

For sampled mutation discovery run the following from the parent for
each file in [SOURCES.txt](SOURCES.txt), adjusting the sample size.
The tool tests an unchanged control before each sweep.

```
kmutate calc/syntax.lsrk --root . --run '. "$LANE_ROOT/lane-env.sh" && python3 -B calc/oracle/run.py' --max 6
```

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
It projects each tree into K scratch for evaluation. Rust also
dispatches receiving rows, environment callbacks and text versus
tree paths. The [ledger](coverage.csv) records these remaining
responsibilities. No shared or reference source is edited. In the
disposable overlay, separate module paths preserve the original
parser and wire files for the exact-schema digest.

The harness uses the lead's unchanged base snapshot 007, num, shared
comparison records, viewport, word and environment providers. The
group's own production files are separate from all scaffolding.
The Rust adapter uses 681 lines in bridge.rs, owner.rs and four
include files. The Rust observer, fixed and generated examples and
benchmark use 1317 lines. The Python harness uses 464 lines including
overlay.py with its inline Rust forwarding code. The K replay templates
use 640 lines. The optional arithmetic check adds 114 Rust lines and
16 Python lines. These counts exclude generated artifacts and the
parent harness.

## Reproducing the checks

The [main mutations](oracle/mutations.tsv) and the [boundary
mutations](oracle/boundaries/mutations.tsv) each require a passing
control, then an actual failed test in a completed three-arm report.
The extra cases isolate what happens on malformed index metadata,
after closing a nested CSS block, or at an unmatched closing token.
The primary replay and the boundary suite both run on Node Wasm.
The harness checks tests against the version-2 compiler report and
compares the source checksum of the negative control to the source
used for the positive replay.

For a fresh run leave KS_RESUME_FAULTS unset. For interrupted or
split runs on the same host, `KS_RESUME_FAULTS=1 ./check.sh` can
reuse the complete failing JSON reports in the target directory.
The SHA-256 key covers the compiler binary, the exact changed program
and its whole replay. This mode reruns positive controls. No results
from interrupted or invalidated test entries count. The evidence
lists the names reused. Use `python3 -B calc/oracle/faults.py` from
the parent to run the primary mutation phase independently.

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
| grid, font_length, names_math, is_env | ks_calc_parse modes and ks_calc_top | parser |
| substitutes, owner_expression, owner_tree | ks_calc_substitutes, ks_calc_owner and parser modes | parser, temporary owner bindings |
| simplify, negate, sort | ks_calc_simplify, ks_calc_fold | scratch node arena |
| Comparison, Entry, intern, substitution, identity, node | KsComparisonPool and KsComparisonView, ks_comparison_find, ks_calc_next | comparison owner retains canonical bytes or authored text with row |
| Comparison::from_css, encode, decode, decode_font | ks_calc_parse, ks_calc_limits, ks_calc_write, ks_calc_write_text, ks_calc_read, ks_calc_entry and ks_calc_checked | codec cursor and staging tree |
| Comparison::wide, value, undefined | ks_calc_snapshot, ks_calc_value and ks_style_calc_narrow | immutable snapshot and evaluation stack |
| Comparison::css, Debug | ks_comparison_css, ks_calc_literal | caller byte sink |
| Comparison::resolve_substituted, substituted | ks_calc_substitute and ks_calc_sub_value | temporary token buffer, row owner supplies conversion |
| Comparison::reads, reads_local, reads_local_edge, reads_rem, has_percent, is_length_percentage | ks_calc_dependencies and ks_comparison_inputs | borrowed tree or text |
| Comparison::localized | ks_calc_localize then ks_calc_simplify | temporary tree |
| Table::new, intern, get, contains, Value::id, key, value, Drop | ks_calc_index, ks_calc_next, ks_calc_unlink | serialized dual index, caller transports weak references and locks |
