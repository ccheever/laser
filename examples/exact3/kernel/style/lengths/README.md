# Relative lengths, scales and themes

Run `./check.sh` here after loading the lane environment. It uses
`LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR`, `CARGO_TARGET_DIR`,
`K_PIN`, `EXACT3_PIN`, `RUSTUP_TOOLCHAIN` and `RUST_TREE` (defaults to
the lane's disposable Rust tree). Cargo uses release, offline and locked
builds. All workspace edits are in temporary copies. The unmodified wire
digest inputs stay under their original names. The integrated copy selects
K-backed siblings for relative.rs and wire.rs and retains their test modules.

| Command | Scope |
|---|---|
| `./check.sh build` | Verify and build the native static archive and Wasm module from committed K with no Rust source input. |
| `./check.sh slice` | Compare the stock and overlay examples and replay the recorded vectors with the three native arms and Wasm. |
| `./check.sh` | Also check generated inputs, unmodified style and SVG tests, skipped calls, mutations and linked declarations. Write evidence.json. |
| `./check.sh bench` | Compare seven typeface projections, including refusals. Check answers and a checksum. Rotate stock, overlay and stock control over nine samples. Write baseline.json. |
| `./check.sh joined` | Invoke the lead's aggregate check. Its coverage and waiting ledgers are maintained separately. |

## Ownership and public interface

The K function names below have prefix `ks_len_` unless a shared
name is given in full. See [the ABI](NOTES.md) for cursors and requests.
The focused build resolves imports once in the lead's flat source order.
The linked check verifies each declared import against the lead's module
or its shared record file. No shared definitions are copied into lengths.

| Rust items | K implementation and owner | Boundary |
|---|---|---|
| relative::MEDIUM, Unit::{basis, px, capped_css}, device_pixel, provisional | basis, px, capped, pixel, initial, prepared, ks_relative_unit_px. The projection uses KsPreparedLength and KsStyleValue. | The environment owner supplies viewport and comparison samples. Rust lends Env and copies returned values. |
| column_index, ramp, text_style_size, text_style_weight, text_style_leading | Schema sc_column_index, sc_ramp, sc_text_style_size, sc_text_style_weight and height returning KsLineHeight. | Rust exposes the public schema reexports and converts the line-height sum. |
| named_length, text_style, parse, admits_relative, pixels_only, of, pixels_text, unitless_zero | parse, policy, accept and plain. K selects the tag, scalar and error variant. | Rust presents the public error spellings, unit and StyleId. |
| prepare, PreparedLength | route, register, font, finish and prepared. K checks a keyed comparison view and requests a retained pair, cell or pixel conversion. | The driver invokes the row codec and the calc interner. The interner holds the live Arc beyond the call. |
| Relative::{get, put, copy, encode, iter, is_empty}, StyleProps::set_resolved | ks_pt_position, ks_pt_update, ks_relative_copy, encode, ks_style_props_pixels and ks_style_props_set_resolved. K orders the handles and selects row transfers. | Rust retains the tuple vector, exposes its iterator and emptiness, transports comparisons and publishes typed snapshot fields. |
| scale::{ScaleRow, ScaleCell, ScaleSource, ScaleValue, SCALE, COLUMNS, RADIUS_FULL}, names, row, is_base, cell, of, css, text, column_for, source | names, row, cell, scale, css, target and source use the schema ROM, KsMetricColumn and KsScaleOrigin. | Rust lends static schema records, arbitrary cell arguments and public result strings. |
| scale::{named_in, substitute_with, substitute, fold, evaluate, is_length_item, fold_lengths} | references, step, substitute, ks_scale_substitute, fold, ks_calc_parse_dimension, item and shadow. K owns the callback cursor, grouping, retry, substitutions and arithmetic. | Rust invokes closures and passes substitution results to the folder. The normalizer preserves 0ch for terminal radii. |
| theme::{Kind::of, Table, Entry, table, kinded, ThemeScope, bind, declarations, bound} | kind, store, declare, scope and seek use KsThemeEntry, KsThemeTable, ks_theme_put, ks_theme_bind and ks_theme_restore. K owns bound row and text ranges. | Host owns the public Arc table, thread slot and unwind guard. |
| theme::{names, declared, resolved, name_bit, recorded, take_named} | seek, match, bit, record, note and take. K filters lookups, stores ordered unique names and tracks bits. | Rust invokes generic callbacks, holds the thread-local scope and converts returned spans to Box values. |
| theme::{measure, math_with, admits, measured} | query, measure, ks_theme_measurement, action, step, fallback, takes, admits and longhand. K chooses callback order, token actions, depth cutoffs and typed values. | Rust drives recursive lookups and calls user predicates. |
| metrics::{Column, MetricValue, set_column, column, named, value, length, length_in, number, number_in, text, of, as_written} | column, named, metric, select, written, probe, role_answer, ks_metrics_override and schema sc_value. K selects the effective column, value and override. | Atomic load/store, role session access, static text lifetimes, public field borrows and Rust indexed panic remain at the boundary. |
| theme::typeface::{TypeParts, parts, admits_type, part, entry, family} | parts, admits, longhand, project, entry and family. KsTypeParts selects spans and KsStyleValue carries the projection. K requests a stack once by raw range. | The caller lends the source, invokes the supplied closure and returns typed borrows and owned strings. |
| theme::typeface::{family_members, family_key, family_key_of} | member, member_text, key and family_key use ks_typeface_key. K handles quotes, generic names, case, punctuation and the system alias. | The adapter enumerates borrowed iterator items and collects public results. |
| relative::wire::{encode, decode} | encode, read and advance own prefix bytes, ordering, shortfalls and pending font publication via KsWriter, KsReader and KsRelativeEntry. The K calculation provider validates font trees. | The byte stream and the destination snapshot are borrowed. Rust moves the typed comparison hold to the destination after registration. |

## Evidence and scaffolding

The fixed corpus compares values, error text, exact wire bytes,
callback order, cursor position and retained prefixes. For a generated
numeric projection compare non-NaN bits including both zeros. Compare
NaNs by class. No new platform math routine is used. Seeded failures
run against the same vectors and private checks in Wasm with a positive
control. Each independent variant changes a single production site and
duplicates only the affected callers. See [research](research.md) for
limits and [coverage](coverage.csv) for row claims.

Rust scaffolding comprises the harvest in examples.rs, reference.inc,
access.rs, patches.rs and grammar.rs, the timing example in bench.rs and the
conversion fragments in bridge.inc, map.inc, metrics.inc, theme.inc,
prepare.inc, query.inc and decode.inc. The overlay generator contains
additional forwarding code. Compiler output and all of this scaffolding
are excluded from ported lines.

The Rust harvest and generator count 1,870 lines including access and
reference code. The benchmark adds 38. The seven adapter fragments
add 595 lines, plus 206 lines of Python overlay construction and the
lead's 107-line relative adapter. The other Python helpers total 632 lines.
The Node driver has 16 and the K test sources have 872. The source manifest lists
only production K.
