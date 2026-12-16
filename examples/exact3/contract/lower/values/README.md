# Contract lowering · values

The table maps the Rust interface to the production entry points. [Coverage](coverage.csv) records
the status of each assigned file. Join the production files in sources.txt
order after the [lead prefix](../PLAN.md). Run `bash check.sh` with
LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN, RUST_TREE, LASER_CACHE_DIR
and CARGO_TARGET_DIR exported. Use `bash check.sh bench` for paired samples.

| Rust module and items | K interface | State owner |
|---|---|---|
| values · split_width, glass_group, numeric_literal | cl_values_split_width, cl_values_glass_group, cl_values_numeric_literal | K selects result kinds and replacement bytes. The job owns the expression store. |
| describe, four_sided, scheme_colours, scheme_colour | cl_values_describe, cl_values_four_sided, cl_values_scheme_colours, cl_values_scheme_colour | K selects schema rows, reason and pair order. |
| check_position_area, check_paragraph_dirs | cl_values_check_position_area, cl_values_check_paragraph_dirs | K selects the first failing attribute ordinal. |
| Lowerer::check_style, check_style_value, check_prop_value | cl_values_check, cl_values_check_style_value, cl_values_check_prop_value | K owns visit order and refusal. Types, fonts, design and kernel responses belong to their producer generation. |
| aria_words, aria_takes_bool, aria_bool_literal, bool_words | cl_values_aria_words, cl_values_aria_takes_bool, cl_values_aria_bool_literal, cl_values_bool_words | K owns literal admission and static vocabulary. |
| flex_component, flex_longhands, flex_bounds, flex_basis_bounds | cl_values_flex_component, cl_values_flex_longhands, cl_values_flex_bounds, cl_values_flex_basis_bounds | K owns factor parsing and the basis range. |
| prop_syntax · PropSyntax, prop_syntax | cl_values_prop_syntax (low byte kind, remaining bits vocabulary index) | K owns syntax precedence, words and diagnostics. |
| style_syntax · StyleSyntax, style_syntax, row_syntax, grid_tokens, Lowerer::check_gap_results | u32 syntax tag, cl_values_style_syntax, cl_values_row_syntax, cl_values_grid_tokens, cl_values_check_gap_results | K selects grammar, substitutions and validation order. The job lends theme and function rows. |
| edits · RoleEdit, role_hint, shifted, lead, clause, value_edit | three u32 words, cl_edits_role_hint, cl_edits_shifted, cl_edits_lead, cl_edits_clause, cl_edits_value | K owns word selection, replacement range and text. |
| box_transform · lower | cl_box_transform | K owns function order, factors, choice folding and row insertion. |
| containment · check_content_visibility, check_contain_intrinsic_height_leaf, contain_intrinsic_height_wire | cl_containment_visibility, cl_containment_leaf, cl_containment | K owns keyword, pixel and rewrite decisions. |
| overflow · Overflow, of, may_scroll, scrolls_y, may_scroll_y | pair ranges and flags, cl_overflow, cl_overflow_may_scroll, cl_overflow_scrolls_y, cl_overflow_may_scroll_y | K owns ordered pairs and uncertainty. The caller keeps the borrowed text alive through the final query. |
| contain · CONTAINS_ABSOLUTE, contains_absolute, positioned | CL_VALUES_CONTAINS_ABSOLUTE, cl_values_contains_absolute, cl_values_positioned | K owns containing block and implicit position decisions. |
| metrics · grouped, names, refuse_authored | cl_values_grouped, cl_values_metric_assert, cl_values_names, cl_values_refuse_authored | K owns spelling, metric lookup and the authored guard. |
| values/tests · record_string_arm_visit | cl_values_computed_string_arm visit count | The test harness observes per-call scratch. |

Synchronous projections use u32 ordinals and byte ranges into checked UTF-8.
The job owns input storage, output capacity, original spans and release.
K borrows disjoint buffers for a call, publishes only a successful prefix
and leaves failed scratch to be discarded. CL_NONE denotes absence where
specified. No pointer or loan escapes. The reference and shipping pipeline
remain Rust. Oracle and adapter lines count only as scaffolding.

## Calling convention

Read [the handoff](NOTES.md) for producer calls. The values module uses
the lead's frozen records, tag vocabulary, schema, numeric conversion,
media and host property functions. No extra shared record is needed.
Style and prop ordinals follow the pinned schema. Borrowed UTF-8 and
preorder expression projections stay live through the call. The caller
retains the mapping from ordinals to spans and the owner of each original
string. K computes the row order, scratch contents, output ranges, failure
priority, diagnostic bytes and progress. The caller applies completed
ranges to its own syntax representation. For example, the box plan carries
the original node index, child indices and leaf payloads for each output
row. A failed plan publishes no attributes.

In the integration harness, Rust lends the AST and type, theme, kernel,
motion, font and related producer replies. It projects enum variants,
services K requests, converts selected spans and rebuilds Rust results.
The adapter expands static Rust borrows from the K constants at setup.
The Rust functions in the assigned modules are replaced in a disposable
workspace before running the two stock suites. Full K lowering still
needs live producer projections in the parent job. This group does not
replace the rest of contract-lower.

## Reproduction and size

Run `./check.sh` from this directory with the pinned environment and
`kmutate` on PATH. It compares newly captured answers with the committed
data, verifies and builds the joined module, runs the three K engines and
Wasm, tests seeded faults and runs the crate and dependent. It records
suite traces, individual binding bypasses, generated comparisons and
Lean counts in `$CARGO_TARGET_DIR/lower_values/evidence.json`. The
[recorded run](evidence.json) is a reviewed copy. The parent stages
this directory without that file and receives a new one. A normal
run leaves the checkout intact, including the committed vectors.

* `./check.sh k-only` verifies, builds and replays the committed K
  and vectors with no Rust source. It needs the parent join and vendors.
* `./check.sh capture` writes new observations only to the scratch
  directory as answers.tsv and answers.tsv.bindings.
* `./check.sh audit` checks the wider native sample of 40 faults per
  module. The default full check uses three faults per module with
  seed 41 on three arms. Both use [the previous measurements](oracle/mutation-baseline.json)
  only when a SHA-256 over the module, selected vector rows and
  focused K replay still matches. Each result records its compiler
  pin and whether it was retained. See [the wider run](mutation-audit.json),
  which measured all 17 modules again on compiler 3214567e.
  Set `CL_VALUES_FRESH=1` to measure every module again, or pass one
  stem to `python3 -B oracle/audit.py edits` for a single module. Scratch logs and TSVs describe
  only the files actually run.
* `./check.sh bench` runs the target-name baseline.

The [audit response](AUDIT-RESPONSE.md) describes both review rounds.
[The installed module digests](oracle/adapter/installed.sha256) fix the
source of the 13 Rust modules added or changed by the reviewed installer.
A legitimate installer change requires inspecting the installed source
and updating its digest. The check never rewrites that record. A call
that discards the K answer and a fallback on a rare input are negative
controls alongside the runtime bypasses. For each of the 66 manifest
entries the check also generates two installed-source mutants, one that
routes the entry to a Rust body and one that also leaves a dead mention
of the K call, and requires both to be refused (132 of 132).

The generated comparison also passes more than 4 GiB of logical string
data through a borrowing iterator. The adapter interns large or repeated
text by content while preserving every row. Each physical slice and
each individual byte range still uses u32 indices.

The oracle compares NaN results by class. Numeric replay preserves
all other bits, including the sign of zero. The Rust toolchain is
selected by RUSTUP_TOOLCHAIN. The driver records `rustc --version`,
K_PIN, EXACT3_PIN and the SHA-256 of the executable used for the run.

The 17 production K files contain 2,214 physical lines. The adapter has
1,817 lines in the Rust files under oracle/adapter except generated.rs,
plus install.py, included in that count. The other 3,817 lines of
scaffolding include check.sh, the capture and replay code, the generated
input test, bypass driver and suite runners. Neither count includes data,
documentation, scratch output or compiler-generated bindings. The ten
assigned Rust paths total 3,221 physical lines. The parent ledger counts
the trailing empty line of each file as well and reports 3,231.
