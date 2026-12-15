# Web shapes

This is a partial experiment under [PLAN](../PLAN.md). Use the shipping
Rust implementation. [Coverage](coverage.csv) and [evidence](evidence.json)
track five source files and three Rust test files. No row claims an
integrated pass.

## Checks

Source the port environment, export RUST_TREE pointing to the pinned
Exact3 checkout and run `./check.sh`. It uses Cargo offline with the
lockfile. It stages isolated copies in CARGO_TARGET_DIR/shapes-work,
traces the assigned cases, checks the committed bytes, exercises native
and Wasm builds, seeds mutations and runs the linked web and
exact-web-routes-check suites. An integration failure stays red even when
the stock rerun fails at the same location. See [research](research.md)
for the experiment and [handoff](NOTES.md) for dependencies.

| Command | Scope |
|---|---|
| `./check.sh replay` | K alone on committed vectors, including optimized, ASan/UBSan and Pilot |
| `./check.sh differential` | Fresh Rust traces, exact vector comparison, Lean builds, Wasm, Rust and K bypass checks and joined checks |
| `./check.sh joined` | Assemble with the lead's joiner and chunks and bindings, then compare factory spans and numeric style selection |
| `./check.sh bench` | Nine alternating declare400 pairs and Rust/Rust controls |
| `./oracle/audit.sh *.lsrk` | Seed 41, one job, up to 40 further faults per implementation file. Inspect survivors even on a nonzero exit |
| `./check.sh capture` | Explicitly regenerate vectors from Rust and run the differential checks |

## Interface and ownership

The public K dispatch is `web_shapes_emit(op, a, e, t, edit d)`. The
three entry points in PLAN share its validation. Helpers stay in one
module. The caller lends u32 facts, cumulative UTF-8 endpoints beginning
at zero, the byte store and exclusive scratch for one call. K checks
every field separately. A nonnegative count publishes only that prefix.
Discard drafts on -1 capacity, -2 malformed UTF-8 or -3 malformed
framing or opcode. A domain refusal is a successful tagged reply with
the diagnostic text. No arena or borrow survives the call. The census
owns accepted definitions, selectors and window deltas.

| Rust item | K counterpart and current split |
|---|---|
| shapes::Site, level, Shapes, select, site, selected | web_shapes_read orders candidates and groups matching adjacent siblings. Rust selects eligible columns, traverses ancestry, serializes property values and stores the site and group maps |
| Shapes::action, row, text | web_shapes_action, web_shapes_row, web_shapes_text write templates. Rust interns action and body pairs, issues names and wraps the text call |
| Shapes::data, runtime | web_shapes_runtime writes runtime and data vectors. Rust retains the guarded HTML data sink and JSON storage |
| ViewFunctions, constant, declare, declare_named | web_shapes_declare numbers and emits declarations. Rust owns the batch, constants, template mirrors and named declarations |
| ViewFunctions::callback, compute, read, read_with | web_shapes_reader writes parameters, lexical locals and reader bodies. Rust supplies expression bytes and publishes the declaration |
| ViewFunctions::retained, take | The retained flag, token generator, reset and drain remain in Rust |
| environment, inputs, capture | web_shapes_environment, web_shapes_inputs, web_shapes_capture choose and order carriers, dependency lists and captures |
| SCOPE, LEAF, HOST, kept, arguments | web_shapes_hooks performs ordered unique replacements and returns the first error. Rust supplies literal hook pairs and chooses the region boundary |
| component_factories::dynamic_numeric_style | web_bindings_style supplies the numeric flag and web_shapes_style emits numeric CSS expressions. Rust supplies finite and printer facts and still runs the eligibility checks |
| ensure_factory, emit_use_call | web_component_factories_emit, web_shapes_factory and web_shapes_curry write definitions, occurrence keys, arguments, curried actions and slot helpers. Rust owns the emitted set, scopes, lowerer and callbacks |
| tests::collect_function_spans | Rust test helper using OXC. The joined probe separately checks web_check_chunk_ratchets with K declarations |
| view-arms::emit | web_shapes_arms writes conditional, option and keyed calls with framed declarations, route and lazy deltas. Rust reads the plan and runs the scoped key callback |
| markup::row, Readers, inspect, deferred_refusal, check_baked, is_empty | web_shapes_path, web_shapes_frame, web_markup_row, web_shapes_refusal select the item frame, check projections, handlers, bindings, keys and resources and emit messages. Rust reads authored syntax and manages deferred and baked readers |
| Bake, prepare, deferred_refusal, content | Rust owns the baked maps, resource lookup and per-site cache. K supplies rendering for accepted content |
| source_binding, children, subject, tables, finish | web_shapes_tables writes the ordered script. Rust supplies source facts, JSON subjects, selected IDs and activation references |
| markup::Content, content, settled_content | web_shapes_binding and web_shapes_fixed select reader and text outcomes. Rust lowers the selected expression and supplies fixed-value facts and URL decisions. K Markdown supplies pieces in the linked path |
| Content::links_allowed, html, rows | web_shapes_content and web_shapes_metrics format style values, visit links and emit keyed preorder HTML and JS. Rust applies link predicates and records accepted hrefs |

## Vector contract

Each tab-separated row holds the opcode, decimal fact words, decimal
endpoints, input hex, output hex and output byte count. Each nonempty
answer runs one byte short first. Wasm also checks a sentinel after the
loan. The trace records the test case before deduplication. Extra fixtures
run pinned Rust function bodies over controlled dependency responses.
The trace overlay preserves the Rust decisions under comparison. It
adds observations and supplementary tests to a scratch copy, so it is
distinct from the uninstrumented stock controls.

| Opcode | Input and reply |
|---|---|
| 1 | Body count and two strings to name and declaration |
| 10 | Scope, region and window facts to N, S, W or E, count, ten-digit lengths, bodies and expression |
| 20–23 | Printer, action, definition and use facts to CSS, JS, declaration or framed helper and call |
| 30–33 | Piece table, reader properties, lowered and fixed facts, or IEEE bits to content, lookup, outcome or decimal pair |
| 40–44 | Instructions, frame chain, row facts, refusal or table inputs to path, region, live or baked decision, message or JS |
| 50–52 | Runtime and hook pairs, candidate properties or group and body data to replacement, sibling runs or runtime |
| 53–59 | Lexical, dependency, reader, action and selected-site facts to environment, input array, capture, declaration or expression |

The handwritten Rust, Python staging and test harness are scaffolding.
Only the production K files named in coverage.csv count toward the port.

The ten production K files total 1,172 lines, excluding vendors. The Rust
adapter directory has 209 lines, including the bypass test and decoder.
The Rust oracle and benchmark have 1,026 more. Python holds the staging
scripts, including injected Rust fragments, and Node drives the Wasm
comparisons. These counts exclude generated ABI bindings. The staging
scripts contain substantive Rust logic and are part of the reason for
the partial classification.

Use `./check.sh focused` for the 17 assigned linked cases after a
differential build. The default check runs the full suites and the
mutation sample. For the latter, `python3 -B oracle/audit.py` also
compares every survivor to the explanations in mutation-survivors.tsv.
