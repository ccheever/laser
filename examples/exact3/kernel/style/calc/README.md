# Calculation trees and comparisons

Use ./check.sh in this directory with the [parent](../README.md)
environment. The group [ledger](coverage.csv) distinguishes each
K operation from the parts still implemented in Rust. The
[entry points](NOTES.md) specify the caller-owned slices, cursors
and retries. For mutation sweeps run this command from the parent
for each file in SOURCES.txt.

```
kmutate calc/syntax.lsrk --root . --run 'python3 -B calc/oracle/run.py'
```

K reads the signed decimal prefix, selects container units,
requests a typed owner parse, assigns handle numbers and decides
which indexes a release can remove. It evaluates preorder nodes
in reverse storage order so each operation still visits operands
left to right. The reductions preserve CSS comparison rules
including NaN, signed zeros and negative percentage bases.
Tests compare arithmetic NaNs by class and other results by bits.
The raw wire round trip retains the original binary64 payload.
K controls node and authored limits, presence tags and cursor
progress and emits raw trees and fallback entries.

Rust holds the public Node and Comparison objects and the
generic hash table, dispatches environment requests, tokenizes
and parses expressions, controls substitution and canonical
reparse and supplies the remaining simplification and CSS.
The adapter chooses separate paths for the modified parse and
wire modules in the disposable build. The schema digest reads
the original files in both builds. Verification includes skipping
each K binding used in the compiled Rust and in overlay.py.

The fixed and generated comparisons use 506 Rust source lines
including the observer template. The two Rust adapter files
have 200 lines and overlay.py includes further inline forwarding
code. These scaffolding files and the Python harness are excluded
from the port ledger.

After the group check run `python3 -B extra/run.py` from this
directory with the same CARGO_TARGET_DIR for a separate million
expression comparison. Its 114-line Rust example uses the stock
observer and the K static library. It also checks a million
narrowings and rem literals. The example compares non-NaNs by
bits, including both signed zeros, and NaNs by class.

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
| Comparison::from_css, encode, decode, decode_font | ks_calc_parse, ks_calc_limits, ks_calc_write, ks_calc_write_text, ks_calc_read and canonical reparse | codec cursor and staging tree |
| Comparison::wide, value, undefined | ks_calc_value and ks_style_calc_narrow | immutable snapshot and evaluation stack |
| Comparison::css, Debug | ks_comparison_css, ks_calc_literal | caller byte sink |
| Comparison::resolve_substituted, substituted | ks_calc_substitute and ks_calc_sub_value | temporary token buffer, row owner supplies conversion |
| Comparison::reads, reads_local, reads_local_edge, reads_rem, has_percent, is_length_percentage | ks_calc_dependencies and ks_comparison_inputs | borrowed tree or text |
| Comparison::localized | ks_calc_localize then ks_calc_simplify | temporary tree |
| Table::new, intern, get, contains, Value::id, key, value, Drop | ks_calc_index, ks_calc_next, ks_calc_unlink | serialized dual index, caller transports weak references and locks |
