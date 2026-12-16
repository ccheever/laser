# Calculation trees and comparisons

Run `./check.sh` with CARGO_TARGET_DIR, LASER_CACHE_DIR, LASER,
LASER_LEAN_CHECK, RUSTUP_TOOLCHAIN, EXACT3_PIN and K_PIN exported.
Set RUST_TREE to the pinned Exact3 root for comparisons and timings.
Use absolute paths and separate disposable output directories for
concurrent runs. Cargo runs offline with the committed lockfile.
The script needs no Git metadata. It reads the compiler revision
from K_PIN and records the binary SHA-256 and `rustc --version`.

Reports go under `$CARGO_TARGET_DIR/ks-build/`. The normal check
writes `calc-evidence.json`. The build, slice and benchmark modes
write `calc-build.json`, `calc-slice.json` and `calc-baseline.json`.
Review a successful report before copying it into the checkout.
The lead runs KS_JOINED_CHECK=1 in its disposable group copy and
reads the untracked joined.json there.

* `./check.sh` verifies native and wasm32 with Lean, checks base
  bytes and compiler pins, rebuilds stock answers, runs O3, forced
  ASan and UBSan, Pilot and Node Wasm, then compares the integrated
  examples and both Rust suites. It runs the generated parser and
  numerical jobs as part of the same check. See [evidence.json](evidence.json).
* `./check.sh build` builds the production K without the Rust tree.
  The slice mode runs the stock and K replay stages only.
* `./check.sh bench` rotates stock, integrated and control release
  executions. See [baseline.json](baseline.json) for raw timings and
  peak process RSS. Neither fault switch is in the timed build.

## What runs where

K tokenizes and parses math in length, font, grid and owner contexts.
It builds preorder pairs, reduces them in scratch, formats canonical
CSS and uses wire bytes as the comparison key. The reader reports how
far it got on errors. K checks the simplified tree by printing and
reparsing its CSS and comparing raw words. Fallbacks remain text until
substitution. K accepts a wire text key only if the original bytes
and row survive conversion. It requests temporary registrations
even on refusals that advance the public identity counter. Segments,
title-bar availability and the link bit come from the environment.
See the [caller contracts](NOTES.md) for all modes, capacities and
ownership transfers.

K evaluates resolved leaves with optional percentage bases. It owns
the two index chains, free list, byte-key hash and equality, and
registration leases. The shared byte owner counts a registration
and any outstanding upgrade lease. Rust still locks the table,
hashes and compares generic keys, upgrades weak references and
retains public Arc, Entry and borrowed Node objects.
K publishes an immutable comparison pool per registered tree.
The host supplies backing and keeps the Rust node needed by callers
borrowing `&Node`. The masks are computed once. The evaluation scratch
contains only a fresh environment projection. The Rust host delivers
strict local-inset reads and receiving row conversions. The
[ledger](coverage.csv) records these remaining responsibilities. No shared or reference source is edited. In the
disposable overlay, separate module paths preserve the original
parser and wire files for the exact-schema digest.

The harness uses the lead's unchanged base snapshot 007, num, shared
comparison records, viewport, word and environment providers. The
group's own production files are separate from all scaffolding.
The Rust adapter uses 1,000 lines in bridge.rs, owner.rs and four
include files. The Rust observer, fixed and generated examples and
benchmark use 1,796 lines. The Python harness uses 893 lines including
overlay.py with its inline Rust forwarding code. The K replay templates
use 1,097 lines. A 16-line Node runner lists failed controls.
The arithmetic comparison adds 261 Rust lines and 16 Python lines. Counts exclude build outputs and parent harnesses.
The four intentional compiler diagnostics in repro/ are outside
SOURCES.txt and all production joins.

## Reproducing the checks

The focused build imports the lead's calculation and byte_keys
declarations once. The normal and joined checks both run the current
fixtures, then test seven individual K changes against a passing
Wasm control. The [action sweep](oracle/linked/sweep.json) records
the compiler pin and binary, the complete vendor digest, the focused
translation unit including the selected shared declarations, and the
source, tests, vectors and scripts used by the sweep. If inputs drift
the check reports the sweep as historical and runs the local controls.
The pin must match.

The [original controls](oracle/controls.json), [earlier action
sweep](oracle/actions/sweep.json) and [value sweep](oracle/value/sweep.json)
retain their original input hashes. The check verifies the archived
receipts and reports their results separately. The environment
provider and the combined action functions have since changed.

To resample actions.lsrk after an edit, run the following from the
style directory with the environment above.

```sh
cmd='. "$LANE_ROOT/lane-env.sh" && python3 -B calc/oracle/actions/sweep.py'
kmutate calc/actions.lsrk --root . --fast "$cmd --fast" --run "$cmd" --max 40 --jobs 2 --out "$CARGO_TARGET_DIR/actions.tsv"
```

Wasm runs the action and shared callback fixtures first. Survivors
reach native O3, sanitizers and Pilot. Each survivor needs a new test
or a documented equivalence in [mutation-survivors.tsv](mutation-survivors.tsv).

Each traced binding is challenged before calling K and after the
real call with a default Rust return. An answer computed independently
of K would remain equal to the stock bytes under the challenge and
fail the sensitivity check. The checks record the exit status and
whether bytes changed for every binding. A separate disposable wire
build also calls K then discards its result and returns the original
Rust receiver's answer. This must hide the injected binding fault,
which fails the sensitivity requirement. The timed build and real
suite build never include that extra Rust receiver.

The numerical oracle compares NaNs by class and every other result
by raw bits, including both signs of zero. The tested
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
The text-key generator checks two rows. It measures the change in
identity between fresh markers on each side of the actual decoder.
This catches an omitted temporary registration even on a refusal.

The runtime inventory covers the adapter calls reached by the fixed
examples. The files retain several earlier helpers for differential
replay only. These are ks_calc_snapshot, ks_calc_sub_value,
ks_calc_substitutes, ks_calc_unlink, ks_calc_fold and its private
ks_calc_insert and ks_calc_merge. They have rung 2 evidence. The
integrated calls use the held pool, dimension and owner operations,
identity-checked retirement and the full simplifier respectively.

The limits example compares decode positions and refusal details,
tests linked and unlinked variables and exercises short, exact and
surplus segment grids. Four separate synthetic length checks cover
the u32 transport boundary without allocating a multi-GiB string.
The handle probe uses an optimized unwinding build to catch the
panic and compare the message, counter, poisoned lock and ID lookup.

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
| Refused, parse, nonnegative_row, signed | ks_calc_author, ks_calc_parse_dimension, ks_style_calc_parse_nonnegative_row, ks_calc_signed | parser owns tokens, operator stack and refusal |
| grid, font_length, names_math, is_env | ks_calc_build and ks_calc_top | parser |
| substitutes, owner_expression, owner_tree | ks_calc_owner_decision and ks_calc_bound_owner | parser, temporary owner bindings |
| simplify, negate, sort | ks_calc_simplify | scratch node arena |
| Comparison, Entry, intern, substitution, identity, node | KsComparisonPool and KsComparisonView, ks_comparison_find, ks_calc_next | comparison owner retains canonical bytes or authored text with row |
| Comparison::from_css, encode, decode, decode_font | ks_calc_parse, ks_calc_limits, ks_calc_write, ks_calc_write_text, ks_calc_read, ks_calc_entry, ks_calc_wire_tree, ks_calc_canonical_reparse and ks_calc_wire_text | codec cursor and staging tree |
| Comparison::wide, value, undefined | ks_calc_hold, ks_calc_sample, ks_calc_environment_lookup, ks_calc_execute and ks_style_calc_narrow | immutable snapshot and evaluation stack |
| Comparison::css, Debug | ks_comparison_css, ks_calc_literal | caller byte sink |
| Comparison::resolve_substituted, substituted | ks_calc_substitute, ks_calc_registered, ks_calc_substitution and ks_calc_sub_dimension | temporary token buffer, row owner supplies conversion |
| Comparison::reads, reads_local, reads_local_edge, reads_rem, has_percent, is_length_percentage | ks_calc_dependencies and ks_comparison_inputs | borrowed tree or text |
| Comparison::localized | ks_calc_localize then ks_calc_simplify | temporary tree |
| Table::new, intern, get, contains, Value::id, key, value, Drop | ks_calc_find_key, ks_calc_register, ks_calc_upgrade, ks_calc_release and ks_calc_drop | serialized dual index, caller transports weak references and locks |
