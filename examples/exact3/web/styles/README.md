# Static web styles

The web projection owns a synchronous call. The plan lends immutable rows,
resolved references and lowered expression facts. K owns intermediate
storage and computes output lengths, omissions and refusal reasons. The
caller owns the output reservation, publishes only a successful prefix,
commits deltas to census and releases the reservation after copying. There
is no suspension or retained handle. A failed reservation can be retried
with a fresh buffer. Byte writer results follow the web PLAN.

## Interface at the Rust pin

| Rust item | K entry or representation | State owner |
|---|---|---|
| styles::HtmlCss, html_css | context tag, web_styles_html_css | K sink writer |
| reads_local_inset, local_insets | web_styles_reads, web_styles_local_insets | K token scan and ordered alias writer |
| part, pattern_length | web_styles_part, web_styles_pattern_length | immutable row facts |
| control_paint | web_styles_control | K paint deltas, census commits |
| node_styles | web_styles_node | K partition and gap pair, census commits |
| LayoutDefaults, mark, css | WebLayoutDefaults, web_styles_mark, web_styles_layout_css | caller retains accumulated bits per document |
| ROOT_CHAIN, ROOT_HEIGHT_ROWS, root_value | WEB_STYLES_ROOT_CHAIN, web_styles_height, web_styles_root | K constants and percentage decision |
| paired_shadow, paired_value | web_styles_paired | K scans nested paint tags |
| Printer, Disposition, disposition | numeric tags, web_styles_disposition | K immutable registry |
| css_name, STYLES | web_styles_name, web_styles_rows | K property table in StyleId order |
| unsupported, declaration, value | web_styles_unsupported, web_styles_print, web_styles_value | K row writer and refusal, caller commits inset and container flags |
| font_faces | web_styles_faces | K quoting and ordered family emission |
| keyframes::stylesheet | web_keyframes_emit | K name set and ordered rule writer |
| option_color::payload | web_styles_payload | K per-body predecessor proof and common literal |
| styles_tests::Case, key, cases, Outcome, lower, SEEDS | Rust oracle only | Rust fixture builder and browser record |
| dimensions::writers::fixtures, regressions::option_lengths | Rust oracle only | Rust publication tests |

Run `./check.sh` with the port environment and RUST_TREE pointing at
the reference checkout. See coverage.csv for implemented portions.

The first differential slice covers html_css and quoted_css. The harness
adds a test-only child beside the original functions in a scratch copy,
then checks the committed bytes against the Rust results. Use
`./check.sh k` to omit the Rust build and `./check.sh bench` for raw pairs.
At this checkpoint the oracle has 447 lines of harness code and the
adapter has 30 lines. Neither counts as a port.
