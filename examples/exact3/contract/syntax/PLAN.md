# Contract syntax lane plan

Pin Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. Join at build time
in the order below. Sibling modules share all the numbered records. The private
operations, constants and sum declarations still use a source join.
The lead alone writes the frozen `shared.lsrk`, plus the root README, coverage table and research. Each group
has one writer under its own named directory, including its own tests,
oracle cases, evidence and coverage rows. Per R6 the root coverage.csv
holds only lex and cursor. The other writers publish their own coverage.csv
in their group. The root check generates the full inventory in scratch,
including untouched entries for groups whose ledgers have yet to land. Start groups
against constructed rows before all producers land. Within the parser
the order is interface availability, with mutually recursive productions
resolved in the final join. Use work stacks for recursive descent where
K disallows recursion. No placeholder behavior counts toward coverage.

With compiler 3214567e the production graph imports shared K modules.
Run ./check.sh build to generate graph.lsrk and syntax_fields.lsrk
under the printed scratch directory. The latter holds all 123
numbered records, including the 20 with booleans and the three
with nested fields. Every name, field and type ID is unchanged.
The graph imports its 18 referenced records, including the types
of the nested fields. The full check tests every record separately
and then builds a single reader of all records on both targets.

The 48 sums stay local. Sum imports fail LSR0203. The compiler
accepts a boolean field in a record passed by value but refuses
a slice of those records with LSR1003. Keep the existing flat
loans for bulk transfers. Keep mutually dependent functions in the
executable module along with their private constants.

A group can run python3 ../oracle/join.py "$work" lex tree from
its directory, replacing tree with its prerequisites and its own
group in plan order. Compile graph.lsrk from that output directory.
Use the generated joined.lsrk for self-contained tests, mutations
and tools that depend on the single-module ABI name or log format.
Both forms come from the same unmodified shared.lsrk. The combined
build reconciles the Lean counts across modules and local call checks and the full check
replays the Rust lexical corpus through both Wasm binaries.

## Representation and ownership

* Prefix functions with `cs_`, types with `Cs` and constants with `CS_`.
  A test entry is `test_cs_*`. Every public Rust record maps to the
  like-named K record. Enums use fieldless K sums with matching variant
  names. Payloads live in CsRow cells in the order listed on each tag.
  This split is necessary on the pinned K front end. Store ordinals
  in declaration order from zero. Use the explicit type numbers in the
  header comments. Keep the sum for exhaustive dispatch.
* A K document owns byte, row and edge storage. The caller loans disjoint
  backing slices synchronously. K owns allocation within each slice,
  checking capacity before advancing a cursor, and returns logical lengths.
  `CsSpan(line,col,end_col,source_id,expression)` uses zero for no expression.
  Token position equality and ordering ignore the occurrence. Positions are
  one-based byte coordinates, end exclusive. Byte totals are u64. Indices,
  slice lengths and IDs are u32. Handles are local to the document, starting
  at zero. `CS_NONE` (0xffffffff) denotes absence. Never retain a loan.
* Tree fields hold primitives or row IDs. Text IDs name UTF-8 byte ranges,
  list IDs name ordered edge ranges, and maps store key/value pair IDs with
  the Rust iteration contract. Optional primitives use a present value row
  so no legal payload collides with absence. Box and borrowed references
  become IDs into the same document. Rows carry a type, variant and range of
  u64 cells in field order. Float cells carry bits. Only the tree builder
  constructs checked references. Consumers read by ID. Editors stage
  replacements and publish the root only after success. Drop a document
  by resetting logical lengths after all readers finish. Do not mix
  handles across documents. Test fixtures own fresh stores.
* Parser methods `cs_p_<Rust name>` take `edit p: CsParser` with token
  position, nesting and collection cursors, read-only source and tokens,
  and editable document storage. Return `CsResult(status,value)` with
  a row ID or refusal index. A successful child advances the cursor.
  Cursor owns recovery to the next declaration, hidden names and partial
  publication. Slashdash uses saved lengths. Only the cursor can publish
  partial roots. Passes borrow the prior root and own their scratch and
  output generations, including diagnostic text. The printer owns its
  output buffer. Cancel drops unpublished lengths. An unexpected trap
  discards the entire attempt with unknown charge. Retry starts fresh.
* `cs_scan_raw(src, edit raw, edit stack)` returns `CsRawResult`.
  `cs_tokenize_with_raw(src, origin, edit raw, edit tokens, edit errors,
  edit text, edit stack)` returns `CsLexResult`. The scanner validates
  UTF-8, reserves raw rows in source order and uses stack words only
  during the call. A raw row is five u32 words (kind, start, end, line,
  col). A token is eleven (kind, line, col, end_col, source_id, raw_idx,
  text start/end, number bits low/high, unit). An error is seven (id,
  line, col, end_col, source_id, message start/end). Use the K accessors.
  Lexical errors are data, capped at 20. Capacity and encoding failures
  publish no stream. Store origin offsets only on the first physical line.
  The public first-error and all-error calls suppress recovered tokens.
  Only the recovering interface publishes them alongside errors.

## Group handoff

The launcher reads GROUPS.tsv. The lead finished lex and owns cursor,
including the CST builder. Five groups use cursor directly. The parse_cases
writer owns both parser and Slate test suites. The dependency column
records which interfaces a writer consumes. Each open group can begin
against constructed rows, spans, tokens and range loans while waiting
for other implementations. Do not copy production definitions into
a second group. Keep private fixtures under oracle/ and out of the join.
A group supplies a check.sh and a sources.txt with one relative production
.lsrk file per line in order. The lead joins base fields, text, radix and number, then
shared.lsrk and each group's production files in GROUPS.tsv order.
Use the unchanged snapshot 006 files under vendor/base. The root
check compares them against the published base snapshots before
joining. Stage groups in workspace/contract/syntax beside a link
to workspace/base so their relative imports stay valid. For a
standalone target the scratch join makes the base fields private
and omits the corresponding import in number. The shared declaration
names and layouts stay fixed. Groups can select lex plus their own
directory with oracle/join.py. Use a prefix specific to the group
for private names. Send shared
schema requests in the group's NOTES.md under “For the lead”.

## Document builder and parser side tables

At the boundary between two grammar owners use these named arguments.
Keep source bytes and decoded token text separate from the output buf.

```text
edit p: CsParser, tokens: Slice[u32], text: Slice[u8],
edit t: CsTree, edit rows: Slice[u32], edit cells: Slice[u64],
edit ranges: Slice[u32], edit kinds: Slice[u8], edit edges: Slice[u32],
edit buf: Slice[u8], edit side: Slice[u32], edit logs: u32,
edit events: Slice[u32], edit msg: Slice[u8]
```

Append any production-specific arguments or scratch loans by name.
For a child that already has a private state record, copy t and logs
into that record before the call and take its updated lengths on
success. Use local variables for edited record fields. The expression
owner already carries these as x.tree and x.logs. Retain the current
group-specific entry points for standalone checks. A suspended parent
takes CsResult(status: 0, value: child row ID) on success. Never
publish a token index as an AST row. The parent owns any token-indexed
staging rows until it has resolved every child.

Use cs_tree_new once per document. The disjoint live prefixes are
rows[0..4*t.doc.rows], cells[0..t.doc.cells], ranges[0..2*t.ranges],
kinds[0..t.ranges], edges[0..t.doc.edges] and buf[0..t.doc.bytes].
Use cs_tree_text with text bound to buf, cs_tree_list with ids and
cs_tree_put with kind, tag and a separate u64 payload in field order.
All return CS_NONE on refusal. Save t, p and logs before building a
child. Restore unpublished allocation counters on refusal. Preserve
grammar progress and completed events on a syntax error as directed
by the production. Discard the whole attempt on a trap.

Tuple and map entries are ordinary rows, tag zero. Use the complete
[type table](tree/schema.lsrk) at IDs 172 through 201. For example
172 is (text range, Span row), 173 is (Span row, Span row), 182
is (text range, statement-list range), 184 is (text range, Expr row,
Span row) and 197 is (text range, text range). Build each child
first, then the entry, then a list of entry IDs in order. An absent
optional handle is CS_NONE. A present empty list has a real range.
Only the file owner calls cs_tree_publish on a complete File row.

For joins with inline the lead extends the tree tables at assembly
time with [the expansion schema](shared/expansion_schema.py). IDs
115 to 119 keep their shared.lsrk fields and variants. ID 202 stays
invalid. Entry 203 holds text and an instance list, 204 holds text
and row 205 (expression, owner), and 206 holds text and row 207
(owner, u32). The document check compares all three tables in
shared/document.lsrk against this generated K schema. Standalone
tree consumers continue to use the original AST table.

Use four u32 words per side record. The caller owns logs, the number
of initialized records, independently of p.names and the other
per-kind counts. Token IDs are absolute within the current loan.
The following tags apply to the cursor map log. Keep a separate
four-word expression log with its own length in x.logs.

| Kind | Word 1 | Word 2 | Word 3 | Count in p |
| --- | --- | --- | --- | --- |
| 0 expression | one-based occurrence | first token | last token inclusive | expression_ranges |
| 1 typed hole | token | 0 | 0 | names |
| 2 name | owner token | name token | 0 | names |
| 3 retired else | else token | 0 | 0 | retired and edits |
| 4 source | owner token | source token | 0 | names |
| 5 extent | owner token | first token | last token inclusive | names |
| 6 margin | owner token | first token | last token inclusive | margin_ranges |

In expr, tags 0 and 1 have the same meaning as above. For tag 3
read the else token and the diagnostic and replacement text range
IDs. Consume both ranges before writing the cursor record with
the same token and two zero payload words. Expression
tag 2 identifies a method token. Tag 4 gives a free call token, an
argument list ID and the end position. Tag 5 gives an owner token,
a binder token and zero. Resolve it as a cursor name insertion with
tag 2. Capture the current in_block bit before returning to the
parent. Never concatenate these two logs without translation.

Append after checking logs < side.len/4. Parentheses may widen a
pending expression range. When building NameSpans, resolve token IDs
to spans, apply insertions in encounter order with the last value
for a repeated map key, then emit the maps in key order. Dedicated
cursor loans remain separate. CST events use p.cst rows of four words,
hidden uses p.hidden keyword/name pairs, retired holds keyword IDs,
edits holds start token, end token and replacement text ID. The
five-word free and method call inputs are in cursor/resolution.lsrk.
Preserve existing error and edit loans when dispatching siblings.
For disabled items use a separate side loan and discard its lengths
with the saved cursor. Keep token progress and the shared CST events.

## Work in dependency order

The file lists include inline tests. Keep all Rust suites as oracles.
Harvest inputs and results as vectors and join generated K replays after
the production sources. Each group writer owns the replay of the suites
listed there. The lead owns the joined check.sh and evidence.json.
Update a test row to replayed only after every case has run through K.
Each writer supplies a source order inside their directory. Join
`shared.lsrk` once first, then the groups in this order. A private
scratch type stays inside its group. Send shared schema changes to the
lead. Neither change the frozen file nor introduce a second definition.

### lex (1,638 lines)

Needs only the shared types. The scanner owns this work. Lead. Span coordinates, HOST_COMMANDS and typed_event, raw and logical token streams, UTF-8, numeric conversion, escape and template scanners. TypeExpr display borrows postorder tree handles. See the packed row layout below. See the lexer calls above.

- `src/lib.rs`
- `src/grammar_table.rs`
- `src/lex_raw.rs`
- `src/lexer.rs`

Pass a TypeExpr root ID and packed rows (type, variant, cell start,
cell end), u64 cells, range pairs, edges and UTF-8 bytes to
`cs_type_expr_fmt`. Each child precedes its parent. Field types
distinguish byte and edge range IDs. Action's first cell is CS_NONE
for a bare action, otherwise a range ID. A span ID occupies the last
cell and has no effect on spelling. The printer loans two stack words
per level. CS_NONE discards all output on invalid input or exhaustion.

### tree (2,806 lines)

Needs lex. The document owns this work. Build CsFile rows, range and collection indexes, spelling and control queries, enum and type operations. Expose cs_tree_put, cs_tree_read and cs_tree_list over the shared row store. Rebase IDs after checking conflicts.

- `src/ast.rs`
- `src/ast/collections.rs`
- `src/ast/controls.rs`
- `src/ast/spelling.rs`
- `src/ast/vnext.rs`
- `src/ast_routes.rs`
- `src/colours.rs`
- `src/module_decl.rs`
- `src/part.rs`
- `src/state.rs`

### members (1,366 lines)

Needs lex. The document owns this work. Construct declaration and step payloads. Supply cs_splice, cs_take_marks, parameter lookups, failure printing and method diagnostics to parser and expansion.

- `src/anatomy.rs`
- `src/members.rs`
- `src/midi.rs`
- `src/params.rs`
- `src/sequence.rs`
- `src/tap.rs`
- `src/test_steps.rs`
- `src/tool.rs`
- `src/idioms.rs`

### walk (1,310 lines)

Needs tree, members. The cursor owns this work. Supply forward and reverse bound-child cursors, mutable slot IDs, cs_visit_spans and depth-first expression and node traversal. Document owns all referenced rows.

- `src/spans.rs`
- `src/walk.rs`

### cursor (3,003 lines)

Needs lex, tree. The lead owns the parser cursor and concrete tree. Own CsParser, token lookahead and advance, CST marks, recovery, retirement edits and declaration dispatch. Supply cs_p_peek, cs_p_next, cs_p_expect_word, cs_p_finish and cs_parse_tokens. Link dispatch after the grammar groups.

- `src/parser.rs`
- `src/parser/blocks.rs`
- `src/parser/names.rs`
- `src/parser/migration.rs`

The concrete tree owns this work. cs_lex_cst and cs_parse_cst consume raw intervals and completed CsCstEvent rows. Return CsCstNode IDs and geometry reports. Keep all trivia on lexical failure.

- `src/cst.rs`
- `src/cst_build.rs`

The cursor accepts only published packed token words trimmed to
count times eleven, with an EOF row at the end. Pass the corresponding
decoded text prefix separately. The following calls are the common
interface. A fresh p comes from cs_p_init(count), with recovery and
event capture initially disabled. Set p.cst to zero to enable events.
The event buffer uses four u32 words (start_raw, end_raw, kind, seq).

```text
cs_p_peek(p: CsParser, tokens: Slice[u32]) -> CsToken
cs_p_peek_kind(p: CsParser, tokens: Slice[u32]) -> u32
cs_p_peek2(p: CsParser, tokens: Slice[u32]) -> u32
cs_p_next(edit p: CsParser, tokens: Slice[u32]) -> CsToken
cs_p_at_ident(p: CsParser, tokens: Slice[u32], text, word: Slice[u8]) -> bool
cs_p_at_punct(p: CsParser, tokens: Slice[u32], text, word: Slice[u8]) -> bool
cs_p_eat_punct(edit p: CsParser, tokens: Slice[u32], text, word: Slice[u8]) -> bool
cs_p_expect_word(edit p: CsParser, tokens: Slice[u32], text, word: Slice[u8]) -> CsResult
cs_p_mark(p: CsParser, tokens: Slice[u32]) -> u32
cs_p_finish(edit p: CsParser, tokens: Slice[u32], mark, kind: u32, edit events: Slice[u32]) -> bool
```

Expect returns the original token index on success and the offending
index on failure. Refusal leaves the cursor still. Mark returns CS_NONE
if disabled or no raw token follows. Finish returns false only on
insufficient event capacity. Cancel the enclosing unpublished branch
on capacity failure. The event count resides in p.cst.

For an indented body loan a fresh five-word frame to cs_p_block_open.
On success call cs_p_block_next repeatedly. CS_P_ITEM runs one child
production and CS_P_DISCARD first calls cs_p_discard_begin, then runs
the same production on temporary side tables. Always pass the saved p
and child CsResult to cs_p_block_resume, including on error. Use the
unmodified parent snapshot as saved for CS_P_ITEM. On CS_P_DONE call
cs_p_block_close. If it succeeds, publish that many item IDs. Drop the
frame on error. Event and item buffers are separate. See cursor/blocks.lsrk
for argument order.

An ungrouped use goes through cs_p_use_decl. A CS_P_GROUPED result
hands the opening brace and head token to the grouped names production.
It writes name/alias token pairs starting at word three. Resume at
cs_p_use_tail for the path and terminator. Leave diagnostic messages
attached to their row IDs. Merge lexical and parser refusals using
cs_p_merge_refusals with the lexical prefix length, triples of line,
column and retirement flag, and a disjoint order buffer.

Top-level productions receive a CS_D_* request from cs_p_declaration
with the cursor on their keyword. Return a CsResult and leave the
cursor on the first unconsumed token. Only the declaration driver
consumes separators and slashdash prefixes at file scope. The enum
production selects Slate or vocabulary syntax after dispatch checks
for `=` two tokens ahead. For the saved state and error publication
rules see [the cursor interface](cursor/README.md#declaration-loop).

### expr (2,703 lines)

Needs cursor. The parser owns this work. Return expression, pattern, optional-chain, Slate and vNext node IDs from cs_p_expr, cs_p_parse_match_pattern and peer productions. Maintain interpolation extents and depth. Link calls to block productions at assembly.

- `src/parser/expr.rs`
- `src/parser/enums.rs`
- `src/parser/vnext.rs`
- `src/parser/slate.rs`

### decl (2,795 lines)

Needs cursor, members. The parser owns this work. Supply cs_p_component, cs_p_type_expr, resource, mutation, route, collection and property productions. Append only completed declarations. Return recoverable member refusals to cursor.

- `src/parser/component.rs`
- `src/parser/decls.rs`
- `src/parser/collections.rs`
- `src/parser/params.rs`
- `src/parser/properties.rs`
- `src/parser/sequence.rs`
- `src/parser/source_decl.rs`
- `src/parser/tool.rs`
- `src/routes.rs`

### view (2,243 lines)

Needs cursor, members. The parser owns this work. Supply cs_p_view_block and cs_p_parse_app_decl plus style, assert, component-member and view productions. Preserve parent order and child extents.

- `src/parser/view.rs`
- `src/parser/vnext_decls.rs`
- `src/parser/anatomy.rs`
- `src/parser/color_profile.rs`
- `src/parser/decorations.rs`
- `src/parser/keyframes.rs`
- `src/parser/parts.rs`
- `src/parser/states.rs`
- `src/parser/theme.rs`

### steps (2,187 lines)

Needs cursor, members. The parser owns this work. Supply cs_p_step, cs_p_font_decl, cs_is_launch and cs_same_launch plus the JSON, layout, sound and media readers. Hand ordered CsStep rows to cursor.

- `src/parser/steps.rs`
- `src/parser/json.rs`
- `src/parser/layout_step.rs`
- `src/parser/media_session.rs`
- `src/parser/midi.rs`
- `src/parser/sounds.rs`

### scope (2,588 lines)

Needs walk. The scope pass owns this work. cs_summary reads a file. cs_rescope and clock resolution publish changed rows on success. Port exact_motion animation Roles, Slots and is_easing locally until a K interface is available.

- `src/scope.rs`
- `src/scope/motion.rs`
- `src/scope/summary.rs`
- `src/clock.rs`
- `src/notfound.rs`

### normalize (2,935 lines)

Needs walk, scope. The normalizer owns this work. cs_normalize_merged takes a scoped CsFile ID and returns a normalized root or diagnostic. Include outcome and view lowering. Link normalized parser entry here.

- `src/normalize_vnext.rs`
- `src/normalize_vnext/outcome.rs`
- `src/normalize_vnext/view.rs`

### substitute (2,784 lines)

Needs walk. The expansion owns this work. cs_subst_values, cs_resolved_derives, cs_share_calls and cs_expand_file work over expression or action IDs with binder stacks. Charge placements before publication and preserve evaluation order.

- `src/share.rs`
- `src/inline/subst.rs`
- `src/inline/derives.rs`
- `src/inline/calls.rs`

### inline (5,479 lines)

Needs substitute, normalize. The expansion owns this work. cs_expand and selective, checked, mapped and verification variants return CsExpanded and ordered diagnostics. Own instance numbering, component stack, gates, slots and lifted resources.

- `src/inline.rs`
- `src/inline/owned.rs`
- `src/inline/routes.rs`
- `src/inline/use_node.rs`
- `src/inline/vnext.rs`
- `src/inline/tests.rs`

### format (3,413 lines)

Needs cursor, normalize. The printer owns this work. cs_format, cs_format_checked, cs_format_slate and cs_semantic_eq consume parse results. Return a UTF-8 range or ordered diagnostics. Include formatter fixtures and call the lexer fixture from lex.

- `src/fmt.rs`
- `src/fmt_slate.rs`
- `src/fmt_slate/origin.rs`
- `tests/it/fmt.rs`

### migrate (1,484 lines)

Needs format. The migration owns this work. cs_migrate and cs_retired_edits return a validated replacement range or byte edits. Stage against unchanged source, then commit in source order.

- `src/migrate.rs`
- `src/migrate/press.rs`
- `tests/it/migrate.rs`

### parse_cases (2,447 lines)

Needs expr, decl, view, steps, normalize, format, migrate, inline. The test fixture owns this work. Replay AST and parser assertions, partial results, span and collection oracles. Reuse lex origin and character fixtures. Exercise recovery and source remapping.

- `src/ast/extent_tests.rs`
- `src/parser/collections_tests.rs`
- `tests/extents.rs`
- `tests/it/parse.rs`
- `tests/origin_collections.rs`

Join suite entry and full app, semantics and repository round trips. Check lexer continuation, hygienic lowering and format stability.

- `tests/it/main.rs`
- `tests/llp1248_slate.rs`
- `tests/llp1254_ergonomics.rs`
- `tests/llp1259_ergonomics.rs`

## Landed parser interfaces at 49a000de2

Follow the production manifests for lex, tree, members, walk, cursor,
expr, decl and view, with cursor/assembly.lsrk last. The normalized
inventory covers 93 paths. Walk, decl, view and expr have delivered all
their assigned rows. The expression audit replay restored all three
reclassified parser files. Its sources stay in the join and its
adapter runs alongside all other landed groups.

Keep the original token count after cs_ex_expand, even with fragment
streams past EOF. Use cs_p_expr with the same CsParser and CsEx when
appending to a live builder. Reserve cs_ex_parse for a new generation.
cs_ex_next uses 32 words plus one word per token for each pending
production. Resolve child handles before cs_ex_commit.
Keep word 1 of the element argument frame intact across a child
reply. Continuation 8 identifies shorthand, while 3 can select a
style list for explicit non-text assignments. For cs_ex_suffix
pass the numeric tag as a boolean before the value bits.

Use cs_p_action for a fresh statement, including nested conditional
chains and option or pattern matches. It owns the suspended parent
arena, body lists and rollback. A collection write at any depth
returns 201 with tag 11 and the original state. Keep cs_p_action_line
for callers that already supply their own control drivers. Both use
the same 24-word state described in the cursor README.

A declaration request at status 402 holds its own construction loan.
Cache each child reply as operation, start token, end token and handle,
then any projection. Pass that immutable prefix when replaying the
parent. Resolve the private list and row links before publication.
For cs_view_step keep a separate 32-word frame for each nested request,
initialize word 10 to CS_NONE and resume at the child's first unread
token. Drop failed frames. Keep the closing brace progress guard
when requesting indented literal lines. Refer to the three group
READMEs for the complete layouts and operation numbers.

Use cs_p_decl_loan before cs_p_typed_header if the original lexer
tokens have no text for number literals. Loan the source and raw
stream too. Keep this text buffer with its own token rows until
the type child returns. It uses different text offsets from the
original expression token stream.

For each successful expression child, pass only its new side records
to cs_p_expr_effects. The caller owns separate map, call and repair
buffers. Commit their lengths together, retaining the expression
builder until all call argument lists and repair text handles have
been resolved. Discard the unpublished suffixes on failure. See
[cursor/README.md](cursor/README.md) for tag translations.

At file close, call cs_p_collect_calls with the complete pending
prefix from expression children, the matching published tree ranges
and kinds, and the original token and text loans. This produces the
two ordered sections that cs_p_finish_calls expects. Use links to
recover the diagnostic token after partitioning. Keep the pending
edit buffer separate from the published order until resolution.
