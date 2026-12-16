# Environment and cells

Run `./check.sh` with the same environment as the parent project.
The standalone check builds the joined library, tests the group and
runs both Cargo suites. When invoked by the parent in a disposable
copy, the child runs focused controls and faults. The parent does the
shared library build, vectors, generated inputs, skipped calls and
Wasm execution once for all groups.

The [interface](NOTES.md) describes the output words. The public item
inventory is in the [parent README](../README.md). Oracle examples
exercise the unchanged Rust bodies. Two private functions are exposed
to those examples by pass-through functions in a scratch tree. K
receives raw binary32 or binary64 words. The cell rounding oracle checks
the platform ceil against libm 0.2.16. Computed NaNs compare by class.
Every other result compares by bits, including the sign of zero.

Run `kmutate environment/env.lsrk --root . --run 'python3 -B
environment/oracle/run.py'` at the parent, then repeat for cells.lsrk, comparison.lsrk and units.lsrk.
See [survivors](mutation-survivors.tsv). The scalar table has no
storage lifetime beyond a call. K decides the result and how much
output to reserve. The [shared comparison pool](../EXPORTS.md) owns a resolved expression
for both basis queries. ks_cells_request returns a dependency request
for the enclosing style module's Dimension::resolve and then asks for
a tree only on the enabled comparison path. The bridge projects that
tree and its environment once. It never supplies the sampled answers.
The outer style module and the global interner remain partial.

There are 724 lines of Rust examples, probes and generated-input
code, 231 lines of Rust adapters and 72 lines of Python overlay and
replay drivers. Neither is included in ported line counts.

## Interface and ownership

The [field inventory](../README.md) fixes the tag order and the
[contracts](NOTES.md) describe publication. Names below include the
planned extensions to the earlier partial adapter.

| Rust surface | K counterpart | Owner |
|---|---|---|
| Edge, Region, SegmentVar, TitleBarVar and ALL, name or prefix, from_index, from_name | ks_edge_*, ks_region_*, ks_segment_var_*, ks_title_bar_var_* | K ordinal and spelling tables |
| SegmentVar::MAX_INDEX, TitleBarVar::PREFIX, ENV_NAMES, LOCAL_PREFIX, KEYBOARD_BOTTOM | ks_segment_var_max_index, ks_title_bar_var_prefix, ks_style_env_env_names, ks_style_env_local_prefix, ks_style_env_keyboard_bottom | K immutable constants |
| Rect::new, is_finite, SegmentVar::of, TitleBarVar::of | KsRect, ks_rect_new, ks_rect_is_finite, ks_segment_var_of, ks_title_bar_var_of | K value |
| Env, default, new and with_{segments,cell_borders,cell_spaces,screen,regions,titlebar_area,insets,viewport} | KsEnv, ks_env_new, ks_env_with_* | K snapshot and exclusive payload words, caller retains backing through last read |
| Env::{inset,root_inset,local_inset,region_inset,is_finite,segments_consistent,segment,titlebar} | ks_env_* | K selects and validates snapshot data |
| EnvRefusal::reason, parse, reads_local_region, css, browser_css | ks_env_refusal_reason, ks_style_env_* | K grammar and output, calc supplies comparison text |
| link, linked, enable_strict_local_insets | ks_style_env_* | K state transitions, host synchronization and diagnostic delivery |
| uses_env, root_font_readers | ks_style_env_uses_env, ks_style_env_root_font_readers | K mask scan, borrowed row and expression projections |
| COLUMN, ROW, border, space, gap, parse, of | ks_style_cells_* | K constants, rounding, numeric parser and row policy |
| Dimension::spaced | ks_cells_request, ks_cells_comparison, ks_dimension_spaced | K sampling and rounding, enclosing Dimension supplies resolution |

The group benchmark will compare optimized Rust and the adapter on the
same env parsing, lookup, update and cell operations, checking the answers
before timing. Alternate order, include a Rust control, and report raw
pairs, median paired change and peak process RSS.
