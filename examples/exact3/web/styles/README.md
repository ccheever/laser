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
| control_paint | web_styles_paint_request, web_styles_paint_error, web_styles_control | K paint deltas, census commits |
| node_styles | web_styles_node, web_styles_owner, web_styles_finish | K partition and gap pair, census commits |
| LayoutDefaults, mark, css | WebLayoutDefaults, web_styles_mark, web_styles_layout_css | caller retains accumulated bits per document |
| ROOT_CHAIN, ROOT_HEIGHT_ROWS, root_value | WEB_STYLES_ROOT_CHAIN, web_styles_height, web_styles_root | K constants and percentage decision |
| paired_shadow, paired_value | web_styles_paired | K scans nested paint tags |
| Printer, Disposition, disposition | numeric tags, web_styles_disposition | K immutable registry |
| css_name, STYLES | web_styles_css_name, web_styles_name, web_styles_rows | K property table in StyleId order |
| unsupported, declaration, value | web_styles_request, web_styles_drag, web_styles_unsupported, web_styles_print, web_styles_value | K row writer and refusal, caller commits inset and container flags |
| font_faces, stack | web_styles_path_key, web_styles_families, web_styles_faces, web_styles_stack | K quoting and ordered family emission |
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
serialization. A heap sort and a binary search operate on borrowed
name spans. The host lends the motion parser scratch and output bytes.

The style registry, layout mask, row and gap destinations, controlled
selector text, font output, comparison scanner, validation, omission and
declaration decisions live in K. The comparison reader returns the inset
mask and flags for percent, container and rejection. Reads can inspect
the mask of a malformed fragment. Only a successful comparison commits
facts to the publication.

The adapter lends the typed row tag and relative flag to K. K asks
for a specific completion, such as a dimension, relative projection,
rotation axis, font stack, shadow validation or a canonical text value.
Rust invokes the corresponding dependency method on its borrowed
object. The kernel-style CSS codecs, mode and height-drag hooks, asset
map and plan accessors are external services. The comparisons here
cover web behavior given those results. They do not establish that the
dependency implementations have been replaced.

For each node the adapter commits K's requested census effects and
packs successful declarations with their destinations and end offsets.
K produces both output strings, including deferred gaps. The font
writer checks asset availability before emitting any rules. It returns
only the first error if a later family has a missing asset. Missing
stack handles arrive as unsigned integers. K prints their decimal
digits and the diagnostic.

The original Rust css_sheet GROUPS constant needs a const lookup.
The installer scopes a generated table to that single constant's helper
in the scratch copy. The table comes from the K library. Runtime callers
use web_styles_css_name and keep the result for Rust's static borrow.
All 256 outcomes, including absent entries, are replayed from the pin.

The harness adds scratch-only sibling adapters beside the original
Rust functions. Each of 22 probes first checks equality with Rust and
then requires the same comparison to fail after an injected early return.
A thread-local guard detects reentry into the 18 non-const Rust functions
while comparing the adapted result. The other four probes cover two
constant lookups and two forms of table iteration. An extra check flips
bits of the K inset mask and follows them to the caller. A separate
Cargo run must fail when the adapter calls K and returns the Rust mask.
The scale check compares complete stylesheets at five rule counts.
Two upstream dial tests have no web call. The harness observes the plan
inputs to their predicates, including the swapped theme value, and
replays all seven snapshots in K. The original binaries stay unchanged.

## Reproduction

Run in this directory with the port environment, RUST_TREE pointing at
the Rust pin, K_PIN and EXACT3_PIN set and a writable CARGO_TARGET_DIR.
When omitted, the Rust tree defaults to EXACT3_BASE and the build cache
to a private temporary directory. The K and Wasm replay modes use only
the committed sources and vectors. The optional STYLE_SHELL_INIT points
to an environment script sourced by each mutation shell. Set
STYLE_MUTATION_JOBS=1 to run the same sample with one worker while
other builds are active. The default is two workers. The mutation
index records the original command and compiler pin for each file.
A SHA-256 digest covers the joined module with its generated tests,
the Wasm driver and its vectors. The driver also verifies the source
and log digests, then checks every survivor against the reason table.
A changed input triggers a fresh sweep for the affected file. To force
a fresh sample, remove its entry from oracle/mutations/index.json in
a disposable copy.
The command `./check.sh` builds, verifies, checks Rust vectors, tests the
three K builds, tests Wasm, runs seeded mutations and links both suites.
The integrated run writes evidence and returns failure if a suite fails.
The original Rust files and tests stay unchanged. All compiler output
and disposable copies live in scratch. The Linux runner inherits the
lead's offline restriction. The crate run asks Cargo for all targets,
runs the library, all 86 integration targets in batches of three, and
the doc tests. It releases each batch's executables under the build
cache. None of the test programs or fixtures are edited.

| Command | Scope |
|---|---|
| `./check.sh k` | K-only replay from committed vectors on all four arms |
| `./check.sh wasm` | Wasm replay and targeted mutation checks without a native linker |
| `./check.sh harvest` | Refresh committed vectors and browser fixture digest from Rust |
| `./check.sh vectors` | Rebuild and compare, write evidence through rung 2 before the per-file audits |
| `./check.sh mutations` | Validate recorded samples and sweep changed inputs under oracle/mutations |
| `./check.sh scoped` | Relink scoped tests after vectors on this source and host |
| `./check.sh integrate` | Relink scoped, crate and dependent tests after vectors |
| `./check.sh bench` | Seven timed pairs for the HTML attribute workload and peak RSS |

The harness counts 3,494 lines of Python, Rust, JavaScript and K under
oracle, plus 784 Rust lines in oracle/adapter. The integration driver
retains the Rust type declarations and literal root constants in scratch.
Scaffolding and dependencies are excluded from source coverage.
