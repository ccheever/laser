# Lengths, scales and themes

Use `./check.sh` here for the complete group comparison or
`./check.sh build` for a production build without Rust. See
[the ABI](NOTES.md), [findings](research.md) and the
[file ledger](coverage.csv). K names in the table have the
`ks_len_` prefix except where indicated.

| Rust surface | K implementation | Rust ownership |
|---|---|---|
| metrics set_column, column, length, length_in, number, number_in, named, text, of and as_written | column, metric, named, written and override | Atomic publication, MetricValue and Column carriers, indexed panic, static text and value borrows, active color overrides |
| Unit basis, px and capped_css, device_pixel, text_style_leading and ramp queries | basis, px, capped, pixel, leading and schema sc_ramp and sc_text_style_size | Typed units, environment and comparison evaluation, schema reexports and leading publication |
| named_length, text_style, parse, admits_relative, pixels_only, of, prepare, pixels_text and unitless_zero | parse, policy, accept, route and plain | StyleValue and error types, calculation and cell request plumbing and provisional pixel conversion |
| Relative get, put, copy, encode, iter, is_empty and StyleProps set_resolved | ks_pt_position, ks_pt_update and encode | Typed vector, mask selection, expression clone and drop, borrowed access, row construction and publication |
| relative::wire encode and decode | encode and read | Reader and Writer storage, comparison codec requests, publishing validated fields and returning typed errors |
| scale names, row, is_base, cell, of, css, text, named_in, substitute_with, substitute, fold, evaluate, is_length_item, fold_lengths, column_for and source | row, cell, css, target, item, scan and insert | Static typed cells, source descriptions, calculation evaluation, callback execution and string assembly |
| theme Kind::of, name_bit, names, declared, resolved, measure, math_with, admits and measured | kind, bit, match, action, fallback, scan, item, insert and admits | Table, Entry and ThemeScope, table and kinded allocation, declarations, bind, bound, recorded, take_named, closure invocation, recursion, TLS, final typed conversions |
| typeface TypeParts, parts, admits_type, part, family, entry, family_members, family_key and family_key_of | parts, admits, family, member and key | Typed borrows, individual longhand conversion, stack callback, entry formatting and member collection |

The fixed records include accepted outputs and refusals, including
WrongKind text selected by its exact public spelling. The shadow
replay uses recorded fold results. The generated comparison calls
the real calculation parser and compares callback arguments in
order. No trigonometric or rounding function is introduced here.
Generated scalar formats use the shared decimal reader and writer.
Finite numbers compare by bits, including signed zeros. NaNs are
compared by class or as rejected input. Wire bytes are exact.

The private workspace adds 135 Rust lines across the six source
modules including the three forwarding fragments. Two module
declarations select the bridge and the sibling relative source.
The shared bridge has 231 lines plus 38 for opaque payload moves.
The example, reference, access helper and generator have 1,362
Rust lines in total. Neither these lines nor compiler-generated
bindings count as ported code.

## Interface extension

The inherited ledger describes the earlier group overlay. The following
contracts cover the remaining public calls and their data owners. The
ledger and research log distinguish implemented calls from planned ones.

| Rust item | K call or representation | Owner at the boundary |
|---|---|---|
| metrics::Column, set_column, column | schema ordinal, ks_len_column | Host transports the atomic byte with release and acquire ordering. K selects the effective column. |
| metrics::MetricValue, value, text, of | sc_value, ks_len_select, ks_len_written | Schema ROM owns cells. The role owner answers override probes. The binding projects static strings. |
| relative::MEDIUM, provisional | ks_len_initial, ks_style_props_pixels | K chooses initial bases and representation. The viewport and comparison providers supply external samples. |
| relative::Relative, copy, StyleProps::set_resolved | KsRelativeEntry, ks_relative_copy, ks_style_props_set_resolved | K owns order, selection and commit decisions. The snapshot owns calculation holds. |
| relative::column_index, text_style_size, text_style_weight, ramp | sc_column_index, sc_text_style_size, sc_text_style_weight, sc_ramp | Schema owns immutable ramps. |
| relative::wire::{encode,decode} | ks_len_encode, ks_len_read, ks_len_advance | K owns count, ordering, progress and publication. The codec supplies the comparison and cursor transport. |
| scale::{ScaleRow,ScaleCell,ScaleSource,ScaleValue,SCALE,COLUMNS,RADIUS_FULL} | sc_scale, ks_scale_lookup, ks_scale_column, ks_len_css | K reads schema ROM. Rust exposes static references and enum carriers. |
| scale::{of,text,source,fold,evaluate} | ks_len_scale, ks_len_source, ks_len_fold | K selects and formats values and admits only finite Points. Calculation syntax belongs to calc. |
| theme::{Kind,Table,Entry,ThemeScope,table,kinded,declarations,bind,bound} | ks_len_kind, KsThemeTable, ks_theme_put, ks_theme_bind, ks_theme_restore | A session owns table rows, text pool and binding stack. The host supplies thread identity and lifetime guards. |
| theme::{recorded,take_named,measured} | ks_len_note, ks_len_take, ks_len_takes, ks_len_project | The current scope owns its read set and filter. K selects typed results. |
| typeface::{TypeParts,parts,part,entry,family} | ks_len_parts, ks_len_project, ks_len_entry, ks_len_family | K owns selection, conversion, stack requests and formatting. Source spans live through the call. |
| typeface::{family_members,family_key,family_key_of} | ks_len_member, ks_len_key, ks_len_member_text | K splits and renders each member. The caller collects public results in iteration order. |

The focused timing workload parses and projects seven font shorthands,
including refusals. Check each answer and the batch checksum. Rotate
stock, overlay and stock control over nine samples after warmup. Record
wall time, process peak RSS and the median paired change.
