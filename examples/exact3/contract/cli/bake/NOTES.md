## For the lead

The ten files contain 3,916 physical lines at fa6a2bcc. The original
group estimate included one extra empty line per final newline.

To build the 26 entry points, stage `view_index.lsrk` unchanged beside
`vendor/base/text.lsrk` and the output of `python3 join.py`. Both imports
use sibling paths. The view and fragment walks share the bake-local
CliBakeEntry record. Keep just one copy of the selected plan-analysis,
plan-value, layout-unit and numeric declarations in the crate join.
The group check uses the lead's stock scratch-copy helper and compiler.py.

### Requested shared storage

* In a revision of kind 9, replace the four resource flag handles
  (resource_is_placeholder, resource_pending, resource_reads_store and
  resource_draws_entropy) with `catalog: u32`, a kind 0 binary row
  containing the output of cli_bake_catalog operation 0. Keep the
  resource Value handles in CliBakeEval. The session can reference the
  same resources as its evaluator.
* For kind 11, let cached_derives reference a tuple of the memo table
  and a list of Value row IDs in handle order. For kind 12, replace
  children_by_parent, slots_by_owner and each_by_parent with one
  `index: u32` binary row containing the header and cli_tree_builder_new
  result described in [README.md](README.md).
* Please identify the shared modules for typed Value, Code, StyleOp
  and fragment storage when their producers are ready. The current
  adapter borrows the producer objects. The frozen v1 schema is unchanged.

[Six minimal callers](repro/check.py) track the missing style and
driver operations. Full session boot, layout and driver replay remain
open. See [the report](REPORT.md) for the stock and adapted failures.

Please update the Monospace entry in NEEDS.md. Bake now calls the
existing ks_pt_measure from kernel/style/properties_text/mono.lsrk.
The remaining style lookup needed by layout is
`ks_style_node_ref_computed_row` (direction and inherited font size).
The K text writer takes two extra scratch slices, marks and glyphs,
as described in README.md. The adapter supplies the initialized loans.
