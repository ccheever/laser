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

## Ownership and limits

The option proof borrows the slot fields, sorted restoration IDs and
operation bytes. K decodes, validates forward control flow, merges
successor demands and owns the temporary instruction arena. The result
is a literal pool index, absence, or a restoration refusal.

The animation writer takes the view and baked-look facts from plan and
expression lowering from the lowering group. A prefix stream carries text
(tag 1, little-endian u32 length, UTF-8 bytes), choice (tag 6, condition,
yes, no) and other expressions (tag 0). The rule pool pairs names and
bodies using the same length framing. K owns binding admission, choice
traversal, grammar, deduplication, dynamic fallback and CSS identifier
serialization. The host lends the motion parser scratch and output bytes.

The style registry, layout mask, row and gap destinations, controlled
selector text, font output, comparison scanner, validation, omission and
declaration decisions live in K. The comparison reader returns the inset
mask and flags for percent, container and rejection. Reads can inspect
the mask of a malformed fragment. Only a successful comparison commits
facts to the publication.

The style adapter still relies on typed Rust row projection, plan and
census traversal, asset resolution, mode lowering, transition hooks and
the const css_name lookup required by css_sheet. In particular supplying
canonical structured CSS exercises only the web decisions downstream
of that conversion. Length tokenization covers the observed subset.
See research.md and coverage.csv for what the evidence establishes.

## Reproduction

Run in this directory with the port environment, RUST_TREE pointing at
the Rust pin, K_PIN and EXACT3_PIN set and a writable CARGO_TARGET_DIR.
The command `./check.sh` builds, verifies, checks Rust vectors, tests the
three K builds, tests Wasm, runs seeded mutations and links both suites.
The integrated run writes evidence and returns failure if a suite fails.
The original Rust files and tests stay unchanged. All compiler output
and disposable copies live in scratch. The Linux runner inherits the
lead's offline restriction.

| Command | Scope |
|---|---|
| `./check.sh k` | K-only replay from committed vectors |
| `./check.sh harvest` | Refresh committed vectors and browser fixture digest from Rust |
| `./check.sh vectors` | Rebuild and compare, write evidence through rung 2 before the per-file audits |
| `./check.sh mutations` | Rerun kmutate and record each outcome under oracle/mutations |
| `./check.sh scoped` | Relink scoped tests after vectors on this source and host |
| `./check.sh integrate` | Relink scoped, crate and dependent tests after vectors |
| `./check.sh bench` | Seven timed pairs for the HTML attribute workload and peak RSS |

The harness counts 1,693 lines of Python, Rust, JavaScript and K under
oracle, plus 511 Rust lines in oracle/adapter. The integration driver
also selects Rust fragments from the reference in scratch. Neither
scaffolding nor dependencies count toward source coverage.
