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
The Rust adapter uses 857 lines in bridge.rs, owner.rs and four
include files. The Rust observer, fixed and generated examples and
benchmark use 1,640 lines. The Python harness uses 790 lines including
overlay.py with its inline Rust forwarding code. The K replay templates
use 943 lines. The arithmetic comparison adds 261 Rust lines and
16 Python lines. Counts exclude build outputs and parent harnesses.
The four intentional compiler diagnostics in repro/ are outside
SOURCES.txt and all production joins.

## Reproducing the checks

All positive replays compile the current sources. The
[value sweep](oracle/value/sweep.json) covers the typed binary32
zero in value.lsrk and the current join. The first pass missed an
edit that read the lower clamp bound as the preferred operand.
The new interior-value test detects it with both bounds and with
only the lower bound. The [final sweep](oracle/value/sweep.tsv)
refused all 40 sampled edits.

The [core controls](oracle/controls.json) and
[combined-operation sweep](oracle/actions/sweep.json) are historical.
Their replay fixtures and other implementation files are unchanged.
The check reconstructs the earlier zero expression in memory solely
to verify the old source hashes. It verifies the 112 original
negative source digests, the six boundary control names and the
saved action report. It reports those trials separately. The
current sweep binds the entire new source and both historical
records. All receipts retain the seed host's compiler digest and
pin. The report states whether the local executable has the same
digest. A new platform can have a different build of the same pin.

To resample a changed value.lsrk or its tests, run the following
from the style directory with the environment above.

```sh
cmd='python3 -B calc/oracle/value/sweep.py'
kmutate calc/value.lsrk --root . --fast "$cmd --fast" --run "$cmd" --max 40 --jobs 2 --out "$CARGO_TARGET_DIR/value.tsv"
```

The fast stage runs Wasm against the literal, tree and dimension
vectors and the numerical edge cases. Survivors reach the native
and interpreter tests. Each survivor needs a test or a documented
equivalence in [mutation-survivors.tsv](mutation-survivors.tsv).

Each traced binding is challenged before calling K and after the
real call with a default Rust return. An answer computed independently
of K would remain equal to the stock bytes under the challenge and
fail the sensitivity check. The checks record the exit status and
whether bytes changed for every binding.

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
| Refused, parse, nonnegative_row, signed | ks_calc_parse, ks_style_calc_parse_nonnegative_row, ks_calc_signed | parser owns tokens, operator stack and refusal |
| grid, font_length, names_math, is_env | ks_calc_build and ks_calc_top | parser |
| substitutes, owner_expression, owner_tree | ks_calc_owner_decision and ks_calc_build | parser, temporary owner bindings |
| simplify, negate, sort | ks_calc_simplify | scratch node arena |
| Comparison, Entry, intern, substitution, identity, node | KsComparisonPool and KsComparisonView, ks_comparison_find, ks_calc_next | comparison owner retains canonical bytes or authored text with row |
| Comparison::from_css, encode, decode, decode_font | ks_calc_parse, ks_calc_limits, ks_calc_write, ks_calc_write_text, ks_calc_read, ks_calc_entry and ks_calc_wire_tree | codec cursor and staging tree |
| Comparison::wide, value, undefined | ks_calc_hold, ks_calc_execute and ks_style_calc_narrow | immutable snapshot and evaluation stack |
| Comparison::css, Debug | ks_comparison_css, ks_calc_literal | caller byte sink |
| Comparison::resolve_substituted, substituted | ks_calc_substitute and ks_calc_sub_dimension | temporary token buffer, row owner supplies conversion |
| Comparison::reads, reads_local, reads_local_edge, reads_rem, has_percent, is_length_percentage | ks_calc_dependencies and ks_comparison_inputs | borrowed tree or text |
| Comparison::localized | ks_calc_localize then ks_calc_simplify | temporary tree |
| Table::new, intern, get, contains, Value::id, key, value, Drop | ks_calc_publish, ks_calc_lookup, ks_calc_retire | serialized dual index, caller transports weak references and locks |
