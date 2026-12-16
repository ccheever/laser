# Computed styles and browser observations

This group covers the two test-only modules in the layout corpus binary.
Run `./check.sh` here with the pinned tools, `RUST_TREE`, `CARGO_TARGET_DIR`
and `LASER_CACHE_DIR` from the port environment. The lane script supplies
the Rust path when `LANE_ROOT` is set. The gate checks regenerated Rust
observations against committed vectors, runs K on native and Wasm, probes
the native bindings, seeds faults, then compares stock and adapted Cargo
tests. [Evidence](evidence.json) separates equality with stock from a
passing integration suite. See [coverage](coverage.csv) for the claim.

Use `./check.sh replay` for the three test arms, `./check.sh faults` for
the seeded faults, `./check.sh probes` for native differentials and bypass
controls, `./check.sh integration` for both Cargo runs and `./check.sh bench`
for raw paired samples. Only `./check.sh harvest` replaces the vectors.
Use `./oracle/sweep.sh page_walk.lsrk` to sample mutations on a copied source
tree with the Wasm replay. Only sweep edited files. The default is four per file,
set by MUTATIONS. Only an executed failing test can witness a refusal.
The full gate rejects stale inputs and mismatched sample rows.

## Interface and ownership

| Rust item | K entry | Responsibility |
|---|---|---|
| computed::ROWS and Read | lc_computed_project, lc_read_columns, lc_computed_row, lc_computed_field | K builds box and text banks from a borrowed tape and dispatches one of 72 readers. Each duplicate name retains its own row. |
| names | lc_computed_count, lc_computed_names, lc_computed_labels | K owns the ordered names including four companion styles. The ABI caller retains returned strings. |
| engine | lc_computed_engine | K writes all computed values. It resolves unitless line height with lu_saturating and uses a scratch stack for nested grid sizes. |
| browser | lc_computed_browser_rows, lc_computed_browser, lc_read_style, lc_computed_expand_part | K resolves optional companions, normalizes values and expands repeats in observation order. |
| agree | lc_computed_agree, lc_computed_word_part, lc_computed_digits_part | K scans UTF-8 words and compares numbers and units. |
| percentage_failures | lc_computed_width_row, lc_computed_percentage_failures | K selects the width and checks storage and spelling. The caller invokes the writer and collects each ordered result. |
| written_percentage, binary_fraction_percentage | lc_computed_percentage | K constructs the exact width via the shared property table or writes a binary fraction. The layout provider owns the remaining defaults. |
| observe::engine_rows (private) | lc_observe_page, lc_observe_page_links, lc_observe_page_step, lc_observe_wide | K builds and links document pages and schedules reads. The document provider computes styles. |
| disagreements (private) | lc_observe_compare, lc_observe_disagreements | K compares the common prefix and writes ordered diagnostics. Browser I/O belongs to captures. |
| declared, threshold (private) | lc_observe_declared, lc_observe_control, lc_observe_threshold | K constructs the authored and threshold trees. |
| collect (nested in a browser test) | lc_observe_declarations, lc_observe_merge_keys | K indexes supplied declaration spellings and returns the last value in sorted key order. The unmodified test retains its collector. |
| Browser loan | lc_observe_session | K issues and acknowledges spawn, ready, write, read, close and wait. Rust provides JSON, processes and pipes in the test overlay. |
| direction_control (private) | lc_observe_controls, lc_observe_direction_control | K constructs 32 trees and checks captured extents under each rule. |

All slices are lent for one call. K reserves and writes the draft. The
caller owns the backing storage and publishes the indicated prefix only
on success. A capacity refusal (-1) permits a larger buffer and retry.
Discard the draft on every failure, including a trap. The computed text
writers distinguish unmatched parentheses (-2), missing separator (-3),
repeat capacity overflow (-4), bad UTF-8 (-5), invalid rows or spans (-6),
unrepresentable decimals (-7), missing ratio terms (-8 or -9) and short
track stacks (-10). An engine status at or below -1000 encodes the failing
length offset as -1000 minus status. Browser batches use the same encoding
for a missing input index. Invalid observation shapes return -2.

K derives 57 box and 15 text offsets from a tape of length-prefixed
u32 fields. A row of u32::MAX requests all 72 values. K derives
the 76 label spans over static bytes from names.lsrk at runtime.
Floats travel as bits and layout units as signed raw values. Row 60
takes five words for fixed-height presence, signed raw height, number
presence, multiplier bits and font-size bits. The numeric value takes
precedence when both presence flags are set.
The adapter supplies private layout fields via public methods and named
Debug fields, keeps the static Rust callback lifetimes and translates
K results to Rust values. The test overlay retains the original test
bodies, writer callbacks, live document style computation and browser
transport. The recording harness can lend deterministic captures.
For oversized inputs Rust manages the window loop, assembles text,
drives borrowed grid events, lends typed style handles and merges
sorted runs according to K comparisons. See [research](research.md) for missing provider and browser coverage.

## Document pages

Each call to `lc_observe_page` borrows child counts, property ends and
property kinds in breadth-first order. The three cursors count nodes,
edges and sorted properties across published pages. Each nine-word row
holds the ID, child span, sorted property span, application span, parent
and next slot. The application handles select original typed values.
Direct Node literals with repeated or unordered kinds retain Rust's
application order. Only publish a complete draft. Discard its buffers
on any error. A -3 requests the wide path.

After all nodes are published, `lc_observe_page_links` fills each
parent's edge page. Keep all pages live until the last read.
`lc_observe_page_step` returns 1 for a style request, 0 for a page
change or return to an ancestor and 2 at completion. The request names
the node, parent and application span. The host resolves these loans,
calls Node::computed and passes both style values to the K renderer.
The earlier contiguous `lc_observe_engine_rows` interface remains
available for callers with prepacked count and text tapes.

## Scaffolding

Physical lines under this group, excluded from coverage, before importing
the shared oracle helpers and generating bindings:

| Part | Lines |
|---|---:|
| Rust adapter, fields, rows, pages and windows | 1,043 |
| Rust recording, probes and benchmark | 1,255 |
| Python overlay, transport and integration | 161 |
| Other Python drivers | 543 |
| K replay helpers and boundary tests | 601 |
| Shell gate and mutation driver | 43 |
| Node Wasm mutation witness | 21 |

The production join uses [join.txt](join.txt). The full check compares
each vendored K file with its owner by content. The lead can drop
byte-identical duplicates in the combined translation unit.
