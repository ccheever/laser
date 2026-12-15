# View group

This group owns the nine parser modules below. They expose no crate-public items.
The table includes all parent-visible entries. Sibling productions keep their
own parser state and results. The integration boundary is a synchronous
request for a child production, allowing a caller to drive recursive grammar
without recursive K calls. A view production borrows published tokens and UTF-8
text, edits CsParser and stages rows and ordered children in caller loans.
The document owns completed declarations, names, extents and CST intervals.
Only cursor publishes a partial file. On refusal keep token progress and the
error location. Cancel discards scratch and a retry starts with fresh lengths.

| Rust module | Rust entry | K entry | K state or decision |
| --- | --- | --- | --- |
| anatomy | `parts_section` | `cs_p_parts_section` | Part names, groups and first definition |
| color_profile | `color_profile` | `cs_p_color_profile` | Dashed name and profile publication |
| decorations | `decoration` | `cs_p_decoration` | Literal rows and style declaration |
| decorations | `atom` | `cs_p_atom` | Literal rows and style declaration |
| keyframes | `keyframes_decl` | `cs_p_keyframes_decl` | Ordered selectors and constant attributes |
| parts | `at_part` | `cs_p_at_part` | Part names, state restrictions and attribute merge |
| parts | `part` | `cs_p_part` | Part names, state restrictions and attribute merge |
| parts | `part_in_state` | `cs_p_part_in_state` | Part names, state restrictions and attribute merge |
| states | `at_state` | `cs_p_at_state` | State validation and attribute merge |
| states | `state_part` | `cs_p_state_part` | State validation and attribute merge |
| theme | `theme` | `cs_p_theme` | Entry order and uniqueness |
| view | `record_extent` | `cs_p_record_extent` | View order, nesting, extent and heading rewrite |
| view | `view_block` | `cs_p_view_block` | View order, nesting, extent and heading rewrite |
| view | `view_rest` | `cs_p_view_rest` | View order, nesting, extent and heading rewrite |
| view | `node_if` | `cs_p_node_if` | View order, nesting, extent and heading rewrite |
| view | `node_for` | `cs_p_node_for` | View order, nesting, extent and heading rewrite |
| view | `node_match` | `cs_p_node_match` | View order, nesting, extent and heading rewrite |
| view | `case_end` | `cs_p_case_end` | View order, nesting, extent and heading rewrite |
| view | `node_use` | `cs_p_node_use` | View order, nesting, extent and heading rewrite |
| view | `node_element` | `cs_p_node_element` | View order, nesting, extent and heading rewrite |
| view | `heading_tag` | `cs_p_heading_tag` | View order, nesting, extent and heading rewrite |
| vnext_decls | `parse_fragment_member` | `cs_p_parse_fragment_member` | Declaration payloads, bindings and side tables |
| vnext_decls | `parse_chrome_member` | `cs_p_parse_chrome_member` | Declaration payloads, bindings and side tables |
| vnext_decls | `parse_query_member` | `cs_p_parse_query_member` | Declaration payloads, bindings and side tables |
| vnext_decls | `parse_grouped_use_names` | `cs_p_parse_grouped_use_names` | Declaration payloads, bindings and side tables |
| vnext_decls | `parse_indented_fn_body` | `cs_p_parse_indented_fn_body` | Declaration payloads, bindings and side tables |
| vnext_decls | `parse_style_vnext` | `cs_p_parse_style_vnext` | Declaration payloads, bindings and side tables |
| vnext_decls | `parse_indented_style_rows_pub` | `cs_p_parse_indented_style_rows_pub` | Declaration payloads, bindings and side tables |
| vnext_decls | `parse_api_decl` | `cs_p_parse_api_decl` | Declaration payloads, bindings and side tables |
| vnext_decls | `parse_source_target` | `cs_p_parse_source_target` | Declaration payloads, bindings and side tables |
| vnext_decls | `parse_assert_decl` | `cs_p_parse_assert_decl` | Declaration payloads, bindings and side tables |
| vnext_decls | `parse_preview_decl` | `cs_p_parse_preview_decl` | Declaration payloads, bindings and side tables |
| vnext_decls | `parse_app_decl` | `cs_p_parse_app_decl` | Declaration payloads, bindings and side tables |
| vnext_decls | `parse_data_decl` | `cs_p_parse_data_decl` | Declaration payloads, bindings and side tables |

## Runtime contract

`sources.txt` selects 19 production files, 1,985 lines. The lead join
supplies the shared rows, snapshot 006 base helpers, lexer tokens, tree
vocabulary, members and cursor. There is no separate runtime dependency
on exact-motion in the nine Rust modules. The group builds without Rust
source. The Rust suite uses the crate's original dependency graph.

`cs_view_step` accepts an operation from `entry.lsrk`, a token index and
disjoint slices belonging to one parse. Start with zeroed scratch and
`f[10]=CS_NONE`. The next call resumes the same operation with the same
scratch, the cursor returned by the child, and fresh child metadata. Only
published tokens with a trailing EOF, valid ranges and matching frame
phases are legal. Text, names and the context must be UTF-8. Keys are
cumulative byte ends in names. Token IDs use the cursor's eleven-word
rows. Use the same token stream and source ID throughout a frame.

| Loan | Responsibility |
| --- | --- |
| `f[0..7]` | K writes phase, opening token, next token, output length and optional diagnostic end. The caller supplies child tag and initial event count. Set the latter to `CS_NONE` to disable CST. |
| `f[7..32]` | K retains production state. Slot 10 can request a name span. Cursor's five block words begin at 18 in block productions. Slot 31 is reserved. |
| `rows` | K allocates ordered records by explicit indices. Examples include keyframe selector triples, parameter pairs, function stack pairs and staged API lines. Comments at each writer describe the layout. |
| `keys, names, context` | The driver presents earlier document names, attribute keys, aliases and owner text. The K production looks up names, constructs paths and checks conflicts. |
| `dst, events` | K emits bytes and CST intervals in order. Only the indicated prefix is published. The cursor owner assigns global sequence numbers. |

A zero status returns the result or publication handle. Status 101 through
145 requests a child production or delivery of an intermediate row. A
failed child propagates immediately. Diagnostics 401 through 429 (428 is reserved) carry a
token, child span or attribute index. Low nonzero statuses signal a failed
loan. Drop an unfinished frame on cancellation or refusal. Retry with
fresh scratch. Only a trusted driver may provide saved phases and name
tables.

Scratch grows on demand, so storage follows what one production uses
and not the document size. `cs_view_packed_step` runs the same step and
turns a short `rows`, `events` or `dst` loan into a request: the status
stays `CS_TOKEN_FULL`, `CS_STACK_FULL` or `CS_TEXT_FULL` and the value is
the next length (16, then doubling, saturating at `CS_NONE-1`; zero means
no larger loan exists). The adapter starts every loan empty, grows the
named buffer, restores the frame words saved before the step and calls
again. No cursor, child or CST event is published until a step
completes. K writes rows only after its capacity check passes, so
retried steps yield the same rows. The parser packs its token text
once, and K checks it for UTF-8 on the first step only.
After that the owner passes `validated=true` for that exact buffer.
Keys, names and context are checked on every call.
`cs_view_step` keeps the one-shot contract and always validates.
`cs_view_capacity` checks the original 64-bit counts before narrowing.
The document may have at most `floor((2^32 - 1) / 11)` tokens. Byte
counts and key counts must each be below `CS_NONE`. Overflow in the
suggested scratch size saturates at the largest usable length. The
adapter reports an out-of-domain document as `syntax-view-capacity`.
An extent-only caller has no error channel and requires a valid document.

The K entry checks frame space, token count and cursor, UTF-8, then
ordered key boundaries. A short frame or event loan gives `CS_STACK_FULL`,
a short row loan gives `CS_TOKEN_FULL` and short output gives
`CS_TEXT_FULL`. An invalid key order or unknown operation gives
`CS_OVERFLOW`. The phase and token internals remain trusted inputs.
From `cs_view_step` the value of a short-loan status carries nothing;
`cs_view_packed_step` replaces it with the next length.

The K code chooses grammar, progress, nesting, lowering, field values,
publication order and diagnostic text. The test driver packs tokens once
per parser, retains opaque child values, applies the emitted operations to
Rust AST constructors and side tables and services requests. Other groups
own expression and type parsing, node dispatch, migration helpers, Slate
forms, cursor state isolation and final document construction. Those paths
use their Rust implementations in the group integration. The adapter
erases all nine assigned modules from a scratch copy apart from the
heading helper re-export. It leaves every Rust test and fixture unchanged.

## Reproduction

Run `./check.sh` with the tools and caches from PORTING.md, `RUST_TREE`
pointing to the pinned Exact3 tree and the environment exporting
`K_PIN` (or `LASER_PIN`) and `EXACT3_PIN`. The script prints its
scratch directory. It links the original release rlib, compares the full
harvest and boundary cases, runs the three-arm tests and Wasm, runs
Cargo through the native adapter, seeds faults and writes `evidence.json`
in scratch only after successful checks. Use `./check.sh build` for just the Lean
and target builds and `./check.sh bench` for the matched extent workload.

The frozen fixtures in `oracle/` are `extents.txt`, zlib-compressed Rust
output in `answers.zlib` and `edges.zlib` and compressed ABI transactions
in `calls.zlib`. `nonprogress.json` lists every input where the reference
failed to return under bounded execution. These have a separate K refusal
test outside the comparison count. The differential run reproduces each from scratch. The
private frames include intermediate K state. `observe.py` obtains
independent Rust cursors and diagnostic exits for direct comparisons.
See [research.md](research.md) for what these projections omit.

`oracle/generate.rs` compares the unmodified public raw parser with
the adapter on two seeded streams. Every document in the first must
reach all thirty operation IDs. The second mixes nested declarations,
line endings, malformed syntax and empty or long values and also runs
through both CST parsers. Direct calls compare the lookaheads and
extent result with their original Rust methods. The parser accepts
`str`. A separate byte stream compares the ABI UTF-8 check with
`std::str::from_utf8`. The first mismatch reports seed, index and input.
The driver also suppresses each call in turn and requires a different
observable answer. The Cargo test build excludes those controls.

Selector offsets retain both words of the original `f64`. Debug comparison
distinguishes signed zeros and compares NaNs by class. The lexer has no
NaN numeric literal. Frozen frame comparisons check the underlying words
for the representable selectors.

The adapter and test line counts are tracked separately in research.md.
These figures exclude data files, generated code and the shared lead
harness. None of the scaffolding counts toward port coverage.
