# Contract authoring diagnostics

This group owns the parent warning pass and the element lint pass. The
[lowering plan](../PLAN.md) fixes the common storage and join. See [coverage.csv](coverage.csv) for implemented scope.

| Rust item | K operation | State and publication |
|---|---|---|
| warnings::MAX_WARNINGS | CL_MAX_WARNINGS | Immutable limit on the ranked prefix |
| warnings::warnings | cl_warnings | Start with empty styles and no prior rows |
| warnings::with_text_styles | cl_warnings_with_text_styles | Job owns traversal, source keys, navigation ancestry, delayed platform rows, clock sets, colour uses and final stable selection |
| warnings::refusals_view | cl_warnings_refusals_view | Schedule the content group's independent names pass even when warnings are off |
| warnings::horizontal_flex | cl_warnings_horizontal_flex | Re-export from warnings_layout |
| warnings::TextStyle, TextStyles | ClTextStyle, ClTextStyles | Re-export from warnings_content. Entry lends one lowered style generation |
| warnings::line_height | cl_warnings_line_height | Visitor and threshold belong to warnings_layout |
| lint::lint, lint::lint_with_views | cl_lint, cl_lint_with_views | Lint job owns component schedule, substitutions, ordered errors and truncation. Optional package views belong to the caller |
| lint::lint_unused, lint::lint_unused_with_views | cl_lint_unused, cl_lint_unused_with_views | Same job computes root reachability and non-SVG literal eligibility before filtering the capped result |
| lint::unknown_tag | cl_lint_unknown_tag | K chooses vocabulary or SVG repair before spelling |
| lint::fragmentation, lint::react_native, lint::css_hint | cl_lint_fragmentation, cl_lint_react_native, cl_lint_css_hint | K owns repair vocabulary and logical side mapping |
| lint::active_migration_hint | cl_lint_active_migration_hint | K selects property and migration suffix |
| lint::inset_conflict | cl_lint_inset_conflict | First authored conflicting pair and logical span |
| lint::unknown_attr, lint::attr_refusal | cl_lint_unknown_attr, cl_lint_attr_refusal | K chooses repair, handles CSS declarations and constructs message bytes |

The producer lends immutable syntax, checked types, declaration and service
rows for one synchronous generation. Keep spans and occurrence ordinals
separate. K owns temporary indices, output order and diagnostic construction.
Only publish the returned prefix after success. Discard scratch on refusal,
retry capacity with fresh storage and discard unpublished work on a trap.
The caller owns the published list independently of plan success. No
borrow survives return. Service rows supplied by other groups are credited
to their producers. The Rust oracle and integration adapter earn no coverage.

## Ownership and the host boundary

The ten production K modules contain 1,746 lines, excluding the vendored
colour parser. The host supplies ordered borrowed syntax and declarations,
spans, checked identities, and answers from sibling passes. The host can
reconstruct a Rust expression for a requested check from K's postfix
instructions. It carries service results between calls, including a separate
platform list. The compiled caller needs the same lifetime and order. The
adapter owns that transport, the Rust objects required by those services
and conversion back to the public Vec. K selects the work and publication
order, owns the private stacks, seen sets, bit masks, colour ranges and
rendering buffers, and chooses when a service result stops a sequence.

The combined run installs the K visitors from warnings_layout,
warnings_navigation and warnings_content. It also installs tags and calls
the K parameter spelling and foundation helpers. The parent's metadata
request remains available to navigation. The old private box and child
access helpers are subsumed by the K visitors' element and list access.
A clock entry with no known caller is distinct from an inlined action.
A template's literal parts are distinct from the theme token words in a
string. Both distinctions affect diagnostics.

The integration boundary still uses Rust for parsing, checking, expansion,
analysis, and modules outside this assignment. These include native views,
SVG coercion, formatting and shorthand validation, state parts, dataset,
theme declarations and tokens, symbols, menu and swipe rows, controls,
anatomy and style hosts. The adapter does not replace those components.
The two private hint helpers return owned strings in the adapter so no
pointer to a K reply is kept alive.

## Wire format

Call `cl_diagnostics(op, d, edit dst)` with disjoint byte slices. Lengths
and indices are little-endian u32. A reply is a byte count. On 0xffffffff
discard the buffer and retry with more space. On 0xfffffffe reject the
projection. The framing checks cover extents, parents and UTF-8. Tree
kinds, arity and semantic indices are private to the typed producer.
Each projected input must fit in a u32 byte slice. The two reserved
return values leave a maximum reply size of 4,294,967,293 bytes.
The adapter checks lengths and refuses growth above the limit.
It cannot transport larger projections or replies in one call.

| Op | Input | Reply |
|---|---|---|
| 1, 7 | First string length followed by both strings | Event refusal or migration text |
| 2 | Tag, attribute and target lengths, flags, three strings and remaining literal bytes | ID, NUL and refusal text |
| 3–6 | One spelling | Unknown tag refusal or optional CSS, fragmentation or React Native repair |
| 8 | Authored attribute rows | First conflict occurrence, ID, NUL and message |
| 9–12 | File and valued attributes | Lint service requests for the four public modes |
| 13–15 | Literal spans and candidate diagnostics, or empty root | Ordered error indices or merge refusal |
| 16 | Prior warnings, actions, bindings and view | Clock diagnostics |
| 17–19 | Attribute list, node list, or Back name | Last occurrence and literal flag, metadata prefix length, or repair |
| 20–21 | Expanded view | Warning service requests |
| 22–23 | Diagnostic rows | Stable ranked prefix or distinct indices |
| 24 | Empty root | Name-refusal request |
| 25–26 | Styles, declarations and view, or one colour spelling | Site diagnostics or one boolean byte |
| 27 | Last service and status | Next request or zero |

Trees use the layout group's 48-byte preorder rows. The root is row zero.
Each row has kind, exclusive subtree end, parent, byte offset and length,
four span coordinates, occurrence, and two kind-specific words. Requests
are triples of service code, occurrence and argument. Clock and colour
outputs use a 28-byte header with inclusive byte size, diagnostic code,
coordinates and occurrence, followed by message bytes. See
[the projections](oracle/adapter/rows.rs) and [the service dispatcher](oracle/adapter/schedule.rs).

## Verification

Run `./check.sh` with the environment from PORTING.md, including
`RUST_TREE` pointing to the pinned workspace. It stages private Cargo
copies, rebuilds with Lean, compares a fresh harvest to [the vectors](oracle/vectors.tsv),
tests both skipped calls and discarded replies, checks the versioned
three-arm report and Wasm replay, refuses seeded faults and runs the
stock lowerer and evaluation suites. A separate integrated test asserts
the public lint and warning results and ten operation skips. The
[receipts](evidence.json) record the actual pins, commands and counts.

Use `python3 -B oracle/colour_check.py` for both colour snapshots with
each tie setting. Use `./check.sh stress` for large component, filter and ternary cases.
Use `./check.sh combined` to build the complete K library and
`./check.sh k` for K-only replay. Neither needs RUST_TREE. Use
`./check.sh record` to harvest vectors, `./check.sh mutate` for a fresh
kmutate sweep, `./check.sh audit` for the six review mutations and
`./check.sh bench` for the paired baseline. The sweep uses the fast
vector replay as its only command. Run `./check.sh sweep` to validate
the recorded outcomes, compiler pin and SHA-256 hashes of the joined K,
private vendor files, shared types, scripts, tests and vectors. The
full check also performs this validation. Regenerate the receipt when
a probe input changes.
Outputs live under `$CARGO_TARGET_DIR/cl_diagnostics`. Review
`check/evidence.json`, `record/vectors.tsv`, `sample/kmutate.tsv` and
`sample/sweep.json`
before copying them into the checkout. The root group runner removes
the staged receipt first, so that copy gets a new receipt directly.
Existing files stay untouched.

The full check also counts visits in a separate scratch copy of the
compiler's emitted C with Clang. It compares all replay bytes again
and requires a hit in each production K function. This copy never
enters the Rust link. The integrated suites link the original archive.
The colour interface reports classifications and text, with no public
floating-point output or NaN payload comparison.

The differential harness, tests and benchmark total 2,244 lines. The
adapter and its staging script total 1,350 lines. Both counts exclude
generated bindings, sibling scaffolding, logs and data files. No
scaffolding counts toward port coverage.
