# Contract styles

The lead claimed this group at 2f8543e0b. Build after foundation and
tags. Use the shared types in the parent and the attribute stream and
result expression projection described in [tags](../tags/README.md).
Parameter substitution comes from the params group. Begin with literal
and pre-expanded rows. The driver must retain declaration order,
selection arms, omitted spans, calls and budgets.

| Rust operation | K interface and owner |
|---|---|
| style_values | cl_style_values selects rows and per-row expressions. K owns split and error order. The job owns the returned expression generation. |
| PRESS_OPACITY_TO | CL_PRESS_OPACITY_TO is an immutable UTF-8 name. |
| shorthands::rows, component, longhands, literals, sides, computed_list | cl_styles_rows, cl_styles_component, cl_styles_longhands, cl_styles_literals, cl_styles_sides and cl_styles_computed_list. Share the tag descriptor payloads. The job lends source expressions and side buffers. |
| shorthands::bind_shorthand | cl_styles_bind_shorthand emits validation and publication commands. The caller supplies typing and Plan services. |
| class::rows, rows_mapped, scroll_sheet, declare_styles | cl_styles_class_index and cl_styles_class_publish plan declarations. cl_styles_class_store and cl_styles_class_read index both views. cl_styles_class_select, cl_styles_class_single, cl_styles_class_cover, cl_styles_class_pairs and cl_styles_class_merge select and pair rows. The caller stores syntax and choices. |
| states::admitted, literal_rows, refusal, checked_as, row_name | cl_styles_admitted, cl_styles_literal_rows, cl_styles_refusal, cl_styles_checked_as and cl_styles_row_name select valid targets, diagnostic text and names. |
| states::choose, press_row, fold_states | cl_styles_state_choose, cl_styles_state_slots, cl_styles_state_press and cl_styles_state_place plan branches and press rows. cl_styles_state_route, cl_styles_state_conditions, cl_styles_state_order, cl_styles_state_under, cl_styles_state_write and cl_styles_state_source control the fold. Rust supplies type and selection services. |
| decorations::check_field, declare_decorations | cl_styles_decorations_check_field, cl_styles_paint_batch, cl_styles_paint, cl_styles_paint_append, cl_styles_decor_table, cl_styles_decor_insert, cl_styles_decor_select, cl_styles_decor_json and cl_styles_decor_bind drive the table, serialization and publication. Rust supplies expression and style validation. |
| type_tokens::tokens_named, theme_stacks, type_font, family_token | cl_styles_tokens_named, cl_styles_theme_stacks and cl_styles_type_bindings select and bind rows. The caller supplies measured theme values and stores stack IDs. |
| keyframes::constant, constant_template, computed_string, condition, tokens, Limit | cl_styles_class_find selects the first exact declaration for constant. cl_styles_fold_next owns pending calls and their patches. cl_styles_fold modes 0 through 3 evaluate projected expressions. cl_styles_tokens substitutes theme values and cl_styles_fold_diagnostic renders the first budget error. The caller supplies function references and buffers. |
| atoms::check_field, scheme, declare_atoms, AtomStyle | cl_styles_atoms_check_field, cl_styles_scheme, cl_styles_atom_declare, cl_styles_atom_form, cl_styles_atom_style, cl_styles_atom_store, cl_styles_atom_capacity and cl_styles_atom_pack. K checks forms and constructs ordered paint and measured fields. K maintains the atom index. Rust projects declarations and checks color values. |

See [coverage](coverage.csv) for the tested scope of each file and
[sources](sources.txt) for the order of the K declarations.

## First slice

Run `./styles/check.sh` or `./styles/check.sh bench` from the crate
root in the same environment as the aggregate driver. K takes the
validated UTF-8 tag and the tag attribute stream. The two field checks
use the tag result convention. cl_styles_default_axes returns 0 or 1.
cl_styles_words takes a mode (atom or CSS shorthand) and publishes the
count of pairs of u32 byte offsets into the original input. The
cl_styles_rows and cl_styles_longhands outputs are style bytes and
NUL-separated authored identifiers respectively. A bad stream or
insufficient space returns CL_NONE for u32 and CL_TAGS_BAD for u64.
Discard private output on failure. The calling job owns all storage.

cl_styles_refusal consumes exactly one tag attribute row and a state
name without its leading colon. On a diagnostic the high word is 1
for the row span or 2 for the expression span. The low word counts
the diagnostic ID, NUL and message. cl_styles_active_target returns a
style ID or CL_NONE. cl_styles_row_name returns zero for an unmapped
ID. cl_styles_checked_as publishes the UTF-8 key used during checking.
See [state parts](#state-parts) for the fold, provenance and press
scaling protocols that follow admission.

The root overlay installs the [helper adapter](oracle/adapter/).
It rewrites a scratch copy of all eight modules before running the
stock suites. It preserves Rust expression identity and spans. The
press constant comes from the K declaration. The extra probes run
only after the two stock suites and their ignored cases.
For an independent audit pass only changed source stems from the
crate root, for example `styles/oracle/mutate.sh atom_store`.
One job tries up to 40 faults per file. It first runs the selected
Rust vector blocks through Wasm. Survivors also face the complete
family replay with boundary cases. The printed directory contains
the input hashes, compiler pin, logs and per-file TSV results.

The next helpers take validated UTF-8 and use the additional unchanged
number module declared in base.txt. cl_styles_px and cl_styles_line_width
return f64 bits, with all ones for no finite value. cl_styles_px_or_em
and cl_styles_type_longhands return zero for no match and a byte count
for a result. The latter publishes style IDs in font order.
cl_styles_tokens takes paired string and boolean attribute rows as
specified in [research](research.md). A high word of 1 selects the
first axis diagnostic. A high word of 0 publishes the substituted
string. The low word is its length. All ones discards private work.

## Literal box values

Call cl_styles_sides_literal with the authored key, string, a force flag,
eight u64 result slots and diagnostic space. A nonzero high word selects
the input span and the low word counts the ID, NUL and message bytes.
CL_TAGS_BAD means invalid input or short storage. Otherwise zero keeps
the expression intact and two or four give the number of rows. Each row
is a tag and payload. Tag 1 borrows the input between the high and low
u32 offsets. Tag 2 carries exact f64 bits. Set force only for an arm of
an expression whose other arm needs more than one value. No storage
outlives its job. The adapter forwards direct strings and retains the
input span when constructing the selected expressions.

## Template words

cl_styles_template_words borrows length-prefixed parts. The first byte
is 0 for text, 1 for a string interpolation, 2 for a numeric interpolation
and 3 for any other interpolation. A little-endian u32 counts UTF-8 bytes
following the header, zero for the last two tags. Supply scratch as long
as the input and result space of eight times that length. Zero keeps the
template unsplit. CL_TAGS_BAD rejects an invalid stream or short buffer.
On success the high word holds the count plus one and the low word is
the used byte length. Words start with 1 for a literal or 3 for a template,
then text (1, length, bytes) and expression (2, ordinal) chunks and a zero
terminator. Ordinals refer to interpolations in author order. The job
retains those expressions and the original template span.

## Box expressions

cl_styles_sides consumes a preorder result tree. Each record has a kind
and little-endian u32 byte count, then that many bytes. Opaque (0),
two arms (3) and a body (4) have empty payloads. String (1) holds UTF-8
and template (2) contains the template parts above. Supply twice the
input length for flat scratch and eight times for normalized words,
plus private result storage. On failure discard all output except the
published diagnostic. CL_TAGS_BAD means invalid input or short storage.
Zero means no distribution. A high word of two or four selects that
many rows. Other positive high words locate the first error using the
node's byte offset plus one. The low word counts output bytes.

The result preserves preorder. Byte 5 rebuilds a wrapper around its
projected operands. Each leaf has one entry per row. Byte 0 retains
the original expression, 1 carries a length-prefixed string, 2 carries
a little-endian f64 and 3 carries a terminated sequence of template
chunks. The overlay reconstructs only those nodes and preserves the
Rust span, condition, subject, binder and interpolated expressions.

## Computed lists

Use cl_styles_computed_list before distributing a box shorthand. The input
is a little-endian u32 count, that many 17-byte nodes and a byte pool.
Each node contains a kind byte followed by u32 A, B, offset and size.
Node 0 is the root. Offsets are relative to the pool. Omitted payloads
have size zero. Children follow the parent except for function calls.

| Kind | Fields |
|---|---|
| 0 | Other computed expression |
| 1 | UTF-8 literal |
| 2 | B parts. The payload holds B u32 child indices, followed by the template encoding above. Text parts have literal children. |
| 3 | Concatenate A and B |
| 4 | Choose A or B in a ternary or match |
| 5 | Bind the UTF-8 name to A in body B |
| 6 | Reference the UTF-8 name |
| 7 | Call function with body A or CL_NONE for an unresolved function |

The caller keeps spans by node index and lends disjoint stack, flat,
word and diagnostic buffers. The adapter reserves 18 u64 stack words
per node plus one, at least the input byte length or 128 + 4 times
the name length for flat storage, eight times the input length for
words and 384 + 6 times the name length for diagnostics. Zero accepts.
On refusal the high word is the offending index plus one and the low
word counts the ID, NUL and message bytes. Discard all scratch on
CL_TAGS_BAD for invalid references, a cyclic binding or short storage.
No reference survives a call.

## Literal choices

Use cl_styles_literals to enumerate possible literal arms and
cl_styles_portable_literal to enforce the native keyword requirement.
The input is one byte per result node in preorder. Kind 0 is opaque,
1 a string, 2 absent, 3 a ternary or match with two arms and 4 a let
with one body. Keep spans and values by input ordinal. Conditions,
subjects and bound values are outside this result projection.

For enumeration supply a u32 slot for each node. A zero return
means a computed arm, and a positive return is the number of literal
indices plus one. An absent arm contributes no index. For a portable
check, zero accepts. A diagnostic uses the first offending ordinal
plus one in the high word and the ID, NUL and message size in the low
word. An absent arm offends here. Both functions return CL_TAGS_BAD
for a malformed tree or short output. Discard provisional indices
unless enumeration succeeds.

## Text box components

cl_styles_text_box takes the authored property and its UTF-8 literal.
Lend a u32 offset buffer of text length plus two, a lowercase buffer
as long as the input and result space of name plus text length plus
192 bytes. On success the high word is zero and the result holds the
trim name, NUL and edge name. On error the high word is one, identifying
the literal span, and the result holds the diagnostic ID, NUL and message.
The low word is the byte count. Invalid UTF-8 or insufficient storage
returns CL_TAGS_BAD. The job drops all unpublished data.

## Timeline components

cl_styles_timeline takes the property name and literal, a u32 offset
buffer of text length plus two and a byte buffer of combined input
length plus 192. A zero high word publishes the timeline name with
a little-endian u32 length, axis with a one-byte length and remaining
inset bytes for a view timeline. A high word of one publishes the
diagnostic ID, NUL and message at the literal span. The low word counts
bytes. On CL_TAGS_BAD discard all output. The caller retains all storage.

## Trim policy

cl_styles_check_text_box consumes the tag, parent tag (empty for none)
and a stream of declarations in source order. Each declaration holds
the name, literal-choice node kinds, then one UTF-8 string per literal
node. Each field starts with its little-endian u32 byte count. Keep
the source span at the first byte of each declaration. Supply two more
offset slots than the stream length, a lowercase buffer as long as
the stream and a result buffer 256 bytes larger than the stream.

Zero accepts. A diagnostic uses the effective trim declaration's byte
offset plus one in the high word and the diagnostic ID, NUL and message
size in the low word. CL_TAGS_BAD rejects a malformed projection or
short buffer. All work storage is private until a diagnostic is returned.

## Column components

cl_styles_columns takes a literal, a u32 offset buffer of text length
plus two and output space of 192 bytes plus the literal length.
cl_styles_columns_longhand takes a name and literal and needs only the
output buffer. A zero high word publishes width and count in order
or one longhand. Each result starts with a tag. Byte 1 precedes a u32
length and string bytes, and byte 2 precedes the eight bytes of an
f64. Integers and floats use little endian. High word one selects the
literal span and publishes the ID, NUL and message instead. The low
word counts bytes. CL_TAGS_BAD discards the output.

## Font shorthand

cl_styles_font_clear returns 1 for inherit, 2 for unset, 0 otherwise
and CL_NONE for invalid UTF-8. cl_styles_font needs 512 output bytes
for the pinned schema. A zero high word publishes style, NUL and size.
High word one publishes diagnostic ID, NUL and message at the literal
span. The low word counts bytes. Discard output on CL_TAGS_BAD.
Both font and timeline use the unchanged schema ROM from kernel/style.

## Text decoration

cl_styles_decoration takes the literal, a u32 offset buffer of text
length plus two and a byte buffer of three times the length plus 256.
Zero in the high word publishes the canonical string. One publishes
the diagnostic ID, NUL and message at the literal span. The low word
counts bytes. CL_TAGS_BAD discards the private buffers.

The role scanner is the values group's cl_edits_role_hint in
non-colour mode. For an admitted bare role, cl_edits_clause writes
the suggested spelling. The standalone driver reads overflow, style_syntax, format,
containment and edits from the same values directory that the joined
build uses. The edit declarations are included in mutation replay.

## State choices

cl_styles_state_choices takes the literal-choice preorder kinds and
one u32 little-endian length and UTF-8 string per kind 1 node.
The low bit marks a style metric anywhere among the results. Bit 1
marks an absent arm outside a let. CL_NONE rejects malformed input.
No stack or retained storage is needed.

## Constant fold budget

Start with cl_styles_fold_budget() visits per expression. Keep the low
word of cl_styles_fold_charge as the new balance. Operation 0 debits
visits. Operations 1 and 2 check a constructed string size in normal
and SVG mode. High word 0 permits the work, 1 refuses visits and 3
refuses bytes. CL_TAGS_BAD indicates a malformed call. On exhaustion
stop folding. Pass 1, 2 (call depth) or 3 to cl_styles_fold_diagnostic
with the span's line and column and 192 bytes of storage. CL_NONE
means invalid input or short storage. Other results count UTF-8 bytes.

## Numeric folding

cl_styles_fold_math takes two binary64 bit patterns and a one-word
u64 output. Operations 1–12 are negation, add, subtract, multiply,
divide, remainder, equal, unequal, less, less or equal, greater and
greater or equal. Kind 1 publishes f64 bits, 2 publishes a boolean,
0 is unsupported and CL_NONE means insufficient space. For kinds 1
and 2 cl_styles_fold_text writes JavaScript text into 32 bytes and
returns the length. CL_NONE rejects invalid inputs or capacity.

## Constant evaluation

cl_styles_fold takes a projected expression graph, mode, editable
u64 work array and byte storage. The root is at byte zero. See
[the graph adapter](oracle/adapter/fold_graph.rs) for construction.
A row is a tag and four little-endian u32 words. Pointers are absolute
byte offsets. Strings use start and byte length. Lists are arrays of
u32 row offsets. Each function has one shared body, even in a cycle.

For keyframes, start with a zeroed three-word state, a zeroed index
of 17 u64 words and a reply of zero. Each projected call initially
holds a length-prefixed name offset in its first word. The fourth
word is K's pending link. [cl_styles_fold_next](fold_requests.lsrk)
walks the projected body with the shared occurrence arena. It requests
each distinct function name once in reverse discovery order. Tag 1
identifies a name offset. Append the requested function projection
and return its definition offset, or CL_NONE on a miss. On tag 2
call cl_styles_fold_grow with the full graph and replace the index
only on success. A zero result publishes the linked graph. Discard
malformed data on tag 3. Rust supplies only the projected input and
the function lookup callback. K patches references and reuses misses
and recursive definitions.

The [name index](fold_link.lsrk) uses the base byte map. Its first
word holds a count followed by key and metadata pairs. Only K writes
the index. Earlier names may occur after the current name in the graph,
so keep all bytes visible during lookup. The standalone low-level
cl_styles_fold_link and cl_styles_computed_link accept a name at the
end of the buffer. Computed lists retain their separate node-number
protocol. The table below describes the linked graph.

| Tag | Row words in order |
|---|---|
| 0, 1, 2 | Unsupported, f64 low and high bits, or boolean word |
| 3, 4, 9 | Literal string, identifier, or plain template text range |
| 5 | Name range, value, body |
| 6 | Definition or CL_NONE, argument list and count |
| 7 | Parameter list and count, body |
| 8 | Part list and count |
| 10 | Condition, yes and no expressions |
| 11, 12 | Negated or inverted expression |
| 16–28 | Left and right expressions for add through greater-or-equal in numeric folding order, then and, or |

Modes 0–3 implement constant, constant_template, computed_string and
condition. Modes 4–6 expose raw values for test instrumentation.
Mode 5 is reserved for the pinned missing-limit fault injection.
Always select the mode in the compiler. Never take it from an author.

Start with at least 24 words. On status 6 or 7 discard private work
and retry from the same immutable graph with a larger word or byte
loan respectively. Status 5 rejects a broken projection. Status 1
means no known result. Status 2, 3 or 4 indicates visits, depth or
bytes exhausted. Only condition reports these as errors. On zero,
word 6 selects f64 bits, bool or string (1, 2, 3). Word 7 is the
scalar or offset in the high word and byte length in the low word.
Copy or consume the range before releasing the storage. The test
observer also reads remaining visits at 0 and constructed bytes at 8.

## Bundled typefaces

cl_styles_bundled_faces takes a token name, value and borrowed font
stream. Emit node uses in source order then declarations in BTreeMap
order. Each record starts with one byte for unknown, normal, italic or
declared (0 through 3). Follow it with the u32 name length, UTF-8 name
(empty for uses), u32 face count and pairs of u16 maximum weight and
u8 italic flag. All integers use little endian. Supply output space for
both inputs, the longest declaration name and 192 extra bytes. Zero
accepts the face. A positive size identifies a diagnostic ID, NUL and
message at the token span. CL_NONE rejects the projection or capacity.
Release all buffers on return. No family ID allocation happens here.

The parent README counts the driver, oracle and adapter separately.
Those counts exclude generated data and bindings.

## Type and family token selection

Call cl_styles_tokens_named with the attribute name, ordered theme leaf
results, the same font stream as bundled_faces, Forma kind (7 for type
or 8 for family) and the element children flag. Each response starts
with one byte for type, family or unrelated (9). Follow with the raw
spelling, u32 value count and each tuple value. Text fields are UTF-8
with u32 byte lengths. Use little endian. Supply output space for the
key, twice the leaf stream, the font stream and 384 more bytes.

The high word is zero for no match or one for ordered style bytes,
including an empty list for a family token. Two selects a refusal at
the attribute value. Three plus a zero-based leaf ordinal selects
that leaf's span. The low word counts output bytes, including the ID
and NUL before a refusal message. Discard output on CL_TAGS_BAD.
All buffers and the mapping from leaf ordinals to spans are caller
loans for this call.

## Theme stack declarations

cl_styles_theme_stacks borrows an immutable stream of entries with
one Forma kind byte, a u32 count including the default, then that many
u32-length-prefixed UTF-8 strings. The caller lends nine u32 words plus
three per value and an output loan of longest value length plus six.
Start with reply zero. Keep the stream and private state unchanged
until the next call, passing only the requested completion.

| Operation | Caller action |
|---|---|
| 1 | Call replace_family with the input slice bounded by state words 6 and 7, and the span of entry state[1]. Reply 65536 plus the returned stack ID, 1 for no new ID or 2 for error. |
| 2 | Push the pending error and reply 3. |
| 3 | Retain state[5] output bytes for the current entry and reply 4. |
| 0 | All entries are ready. Release the input and state. |
| CL_NONE | Projection or capacity failure. Discard all staged output. |

The producer owns its Plan stack handles. This pass caches only
successful IDs and visits the default and every alternate tuple.

### Type and family bindings

Run cl_styles_type_bindings with the selected flag and the ordered
style row bytes from cl_styles_tokens_named. Type is 7, family is 8.
A family has no input row bytes. Supply a 25-word output loan and
reply zero. The low word counts output rows. Each row has five words
for kind (0 prop or 1 style), wire ID, code offset, code length and
written flag. Consume those rows before returning a completion.

| High word | Next step |
|---|---|
| 0 | Fall through without writing a token. |
| 1 | Request typed code once for the attribute, scope and locals. Return reply 1 and the code range, or reply 2 on failure. |
| 2 | Request the true constant. Return reply 3 and the constant's code range. |
| 3 | Finish this attribute. |
| 4 | Propagate the pending type error. |

The all-ones result rejects the projection. Discard its output.
The Plan builder owns code storage. All rows for one selected type
share the expression range. Only the marker uses the constant range.

### Inline image alignment

Call cl_styles_vertical with reply zero and space for the original
text plus 256 bytes. The low word counts output bytes. The high word
indicates how to consume them.

| Code | Output |
|---|---|
| 0 | Alignment, NUL and eight bytes of little-endian numeric shift |
| 1 | Refusal ID, NUL and message at the original span |
| 2 | Alignment, NUL and text shift |
| 3 | Trimmed lowercase BaselineShift probe. Repeat with reply 1 for acceptance or 2 for refusal. |

All ones rejects a malformed projection or short loan. The adapter
passes only requests of kind 3 to the kernel.

### Missing class values and overlapping names

For cl_styles_class_absent, supply the attribute name, its ordered
style IDs and the IDs of unwritten defaults in source order. Keep
each default expression available by index. Start with reply 0 and
lend two words for the row cursor and the first default index.
The high word gives the following operations.

| Code | Caller action |
|---|---|
| 0 | Report mixed defaults. |
| 1 | Synthesize None at the caller's span. |
| 2 | Clone the expression indexed by the low word. |
| 3 | Compare the low word's expression with state[1]. Return reply 1 for equal, 2 for unequal. |

Keep both ID sequences and state unchanged until completion.
An all-ones value is an invalid loan or reply.

cl_styles_class_split takes that name and ID slice, a mixed flag
from the previous result and the peer pool for both arms. Prefix
each name and each array of row bytes independently with a u32
little-endian length. Result 1 requests longhands. Result 0 keeps
the attribute. CL_NONE rejects malformed input.

### Longhand projection

cl_styles_class_project takes the full name, wire IDs, a preorder
expression stream, the tag target, the values pass's four_sided result,
the previous reply and the completed value count. The expression tags
are 0 opaque, 1 string, 2 number, 3 none and 4 ternary with both
result arms. Tag targets match the descriptor bytes. Other or missing
targets are opaque. Start with reply 0 and count 0.

| High word | Meaning of low word and action |
|---|---|
| 0 | Decline expansion. Discard any staged values. |
| 1 | Call sides. Use reply 1 for no list, 2 for a list, 3 for error. |
| 2 | Request the shorthand component at the indicated index. |
| 3 | Request the flex component at the indicated index. |
| 4 | Repeat the original value the indicated number of times. |
| 5 | Use the indicated prefix of completed values. |

Reply 2 after appending a component or 3 for refusal. For operations
4 and 5, call cl_styles_class_longhand once per paired row in order.
A zero length declines the whole projection. Keep the original attribute
span and written bit for indexed replacements. All ones on either
surface rejects the loan or protocol.

### Absolute descendants

cl_styles_absolute takes the syntax events for a single view, a stable
component name table, and a mutable byte per definition. Begin with the
root view and zero bytes. Use little-endian u32 byte lengths for every
UTF-8 field, including each name in the table. Preserve definition order.
Emit each node before its descendants and include the children of a use.
For an element emit its own attributes followed by its resolved class
attributes. Failure to resolve the class contributes no class attributes.

| Event byte | Fields |
|---|---|
| 1 | Tag |
| 2 | Attribute name and literal string |
| 3 | Attribute name with any other expression |
| 4 | Component name |
| 5 | Children slot, no fields |

Results 0 and 1 are final answers. For any other result except CL_NONE,
subtract two and project the view at that definition index. Reuse the
same name table and state for the next call. K marks the first definition
of a name pending with byte 1 and marks a requested definition with 2.
Discard state after an answer or a malformed input refusal (CL_NONE).

### Resolving a class

cl_styles_class_find returns the one-based index of the first matching
attribute, 0 for no match or CL_NONE on malformed input. Pack the names
in source order with u32 little-endian lengths. Look up class first.
For a single resolved style, inherit every row whose name has index 0,
including repeated declarations of that name.

cl_styles_class_select takes three kind bytes for the root expression
and its two result arms. Use 0 for other or absent, 1 for an identifier,
2 for a ternary. Supply the root identifier or the first arm's name as
left, and the second arm's name as right. Begin with reply 0. Keep
the name bytes and the rows returned by successful lookups alive until
the final response. The high word describes the next action.

| Code | Action |
|---|---|
| 1 | Look up left. Reply 1 if missing, 2 if present. |
| 2 | Look up right. Reply 3 if missing, 4 if present. |
| 3 | Inherit the single style. Output is its source label. |
| 4 | Pair the two styles. Output is the combined label. |
| 5 | Report at the class attribute span. |
| 6 | Report at the first result arm's span. |
| 7 | Report at the second result arm's span. |

Codes 5 through 7 write a diagnostic ID, NUL and the message. The low
word is the number of bytes written. All ones refuses invalid input,
an impossible reply or an insufficient buffer.

### Pairing class arms

Call cl_styles_class_pairs on the projected rows from by_row. Supply
own in the same format as class_find. For every row of the first arm
and then the second, pack one written byte (0 or 1), a u32 little-endian
length and the UTF-8 name. Pass the first arm's count as split. Set
grouped when the list or scroll side defaults were applied. Reserve
five u32 words per input row for picks.

The return value counts words. Discard picks on CL_NONE. Every five
words describe one output in order. All indices are zero-based across
the concatenated arms. The first selects the source row. The next two
select the left and right values. CL_NONE requests absent on that side.
The last two select the left and right choice origins, with CL_NONE
requesting an unwritten choice at the source span.

### Combining conditional class values

cl_styles_class_merge takes a row name, both style names and two encoded
expressions. Byte 0 identifies an opaque expression, 1 an explicit unset,
2 a string followed by its UTF-8 bytes and 3 a number followed by its
eight little-endian IEEE 754 bytes. Pass the leading attribute's written
bit and both metric flags from cl_styles_state_choices.

The high word gives the action. Its low two bits are 1 to clone the
first expression or 2 to build a ternary using the original condition
and both expressions. Bit 2 marks the result written. Action 8 refuses
an unset styleable property. The low word then counts the bytes of
the diagnostic ID, NUL and message written to dst. Use the leading
attribute's span. All ones refuses an invalid buffer or input.

### Checking a style declaration

Pass the style and attribute names to cl_styles_class_check along
with the tag pass's expression text and preorder nodes. Start with
reply 0 and an empty hint. Preserve the inputs while responding.

| High word | Operation |
|---|---|
| 0 | Accept. |
| 1 | Ask for a placeholder hint. Reply 1 if absent. |
| 2 | Ask for a CSS hint. Reply 2 if absent. |
| 3 | Ask for active migration text using the replacement in dst. |
| 4 | Report the diagnostic at the attribute span. |

Reply 3 and the supplied hint bytes for a successful hint request.
The low word is the number of bytes written. A diagnostic contains
an ID, NUL and the message. An all-ones result indicates a bad loan,
encoding or reply.

### Indexing declarations

Encode the file's declarations as a u32 parameter count and a
length-prefixed UTF-8 name for each style. Start a four-word u32
cursor at zero. Pass the current class registry, declarations and
cursor to cl_styles_class_index. It returns 1 for a selected style,
0 at end of file or CL_NONE on refusal. On selection, the words hold
the next byte offset, zero-based file index, duplicate flag and
byte offset of the name length. Keep the declaration loan and cursor
together. Publish and store each result before resuming the cursor.
Parameterized styles never enter the registry.

After validation and inheritance partition, call cl_styles_class_publish
with the selected name, duplicate flag and number of omitted attributes.
The high word is 1 to remove the omitted entry or 2 to install those
attributes. Install the kept rows either way. When the low word is
nonzero, report that many bytes of diagnostic ID, NUL and message at
the declaration span. All ones refuses an invalid argument or buffer.

### Kept and omitted rows

The [class registry](class_store.lsrk) shares a single handle between
the kept and omitted views. Start with three zero u32 words. Their
values are the distinct name count, number of name bytes in use and
number of names with omitted rows. The name arena is the exact
length-prefixed stream used by cl_styles_class_read. The index
follows the header with three words per distinct name, in UTF-8 byte
order. Those words hold the name offset, stable one-based row handle
and omitted bit.

Pass the publication action and the name to cl_styles_class_store.
Lend space for one more record and four bytes plus the name length
on insertion. Replacement works with the original storage. K returns
the handle whose two row ranges to install. A duplicate with action 1
removes the previous omitted range. cl_styles_class_read returns the
handle for the chosen view or zero for an absent name or range.
CL_NONE reports refusal. Keep names and rows live with the job. The
adapter lends syntax arrays, indexed by the returned handles, to
class resolution, node omissions and selection capture.

### Scroll and list defaults

cl_styles_class_cover receives a covering tag and three projected
attribute streams in the tags format. Pass the node, first arm and
second arm, leaving the last empty for a scroll sheet. Begin with
reply 0. Result 2 requests grouped_choice for a list. Propagate its
error, or reply 1 for false and 2 for true. Result 1 requests the
side defaults. Result 0 preserves both existing arms. CL_NONE rejects
a malformed input or reply.

### Literal decoration declarations

Call cl_styles_paint_batch with one u32 attribute count per
declaration and six zero words. The cursor holds the staged byte
count, component phase, declaration ordinal, attribute ordinal,
confirmed byte count and outstanding request. Keep the counts
unchanged for the file. The high word identifies the operation.

* Operation 1 requests the attribute in the low word. Use the
  declaration in cursor word 2. Lend the first two words to
  cl_styles_paint_append. Reply 1 only after validation succeeds.
* Operation 2 requests insertion of the prefix counted by the low
  word, including an empty prefix for an empty declaration. Reply 2
  once insertion and duplicate checking succeed.
* Operation 3 finishes the file. The low word counts declarations.
* Reply 3 on either service failure. Operation 4 returns the failing
  declaration ordinal and closes the cursor. Propagate the original
  refusal, retaining any previously completed insertions.

Start with reply 0. Reject an all-ones result. Discard the private
buffer on failure and reuse it across successful declarations.

Call cl_styles_paint with the declaration name, attribute name and
expression kind (0 other, 1 string, 2 number). The upper result word
holds the operation. For 1 and 2, check a string or number at the
style ID in the low word. For 3, expand the shorthand at the component
index in the low word and resubmit the resulting kind plus three.
Propagate component and style failures before publishing any rows.

For a declaration stream, cl_styles_paint_append accepts the same
expression kinds, the projected string or binary64 bits, two state
words and caller storage. Start with zero words for the byte count
and phase. The append operation carries the component phase across
calls. Resubmit the literal kind without adding three. A request
leaves the row count in bytes unchanged. A string row uses six bytes
plus its UTF-8 payload. A number uses ten bytes. The two leading
bytes are the style ID and literal kind. On a short buffer neither
the byte cursor nor the phase advances. Keep all rows private until
the corresponding style checks succeed. Drop the entire stream on
any service failure. Insert only on the batch insertion request.

After inserting a declaration, supply kind 6 for a fresh key or 7
for replacement. Operation 4 accepts the new binding. Operation 5
gives the byte length of a diagnostic ID, NUL and message at the
current attribute or declaration span. Lend space for both names and
256 bytes, released on return. The all-ones result indicates a bad
projection or insufficient storage. The five admitted names each
have one style ID at the pin. A changed schema invalidates this shape.

### Scoped decoration names

Lend cl_styles_decor_table the sorted declaration names (u32 byte
length and UTF-8 bytes), scope presence, source ID and a sequence of
aliases. Each alias carries a u32 source ID and two counted strings
for its local name and target. Scope presence means there is at least
one source in the map, even if its list of aliases is empty.

Supply two u32 words per input name and alias. The result counts
output words. Each pair selects a name by byte offset and a declaration
by zero-based index. Read offsets in the alias buffer when scoped,
otherwise in the declaration buffer. Consume both before releasing
the borrowed generation. CL_NONE rejects malformed input or capacity.

For stored decorations call cl_styles_decor_size with these keys,
aliases, the scope count, source ID, index and packed data. It writes
the same plan and returns the exact selected byte count. Each selected
alias contributes its counted local name and the counted rows of its
target. The maximum u64 refuses bad input or an unrepresentable size.
Lend that count to cl_styles_decor_select with unchanged inputs.
Selection rebuilds the plan and checks every extent again. A smaller
output returns the maximum u32. Compare the selected count to the
planned count before rendering.

### TextDecorations bindings

cl_styles_decor_bind takes a tag, a record name (empty for nonrecord
types), the authored flag, a reply and a borrowed Plan code range.
Start with reply 0. Operation 1 requests compilation of the field
expression. Supply reply 1 and its type and code. Operation 2 emits
the authored prop row and requests compilation of the visible table.
Reply 2 gives the second code range. Operation 3 emits the implied
table prop and finishes. If compilation fails, reply 3 produces
operation 4 to propagate the original refusal. Retain any earlier row.

Use a five-word row as for type bindings. The operation occupies the
high word of the result. The low word counts new bindings, except on
operation 5 when it counts diagnostic bytes (ID, NUL, message at the
field span). Supply 160 message bytes and release both buffers on
return. The all-ones result indicates unavailable space or bad input.

### Decoration JSON

Use cl_styles_decor_json_size on the result of the scope plan. Lend
that many bytes to cl_styles_decor_json with the same input. Each selected
entry contains a counted UTF-8 name and counted row bytes. Lengths are
u32 little endian. Each row begins with a style ID byte and a kind
byte. A string (1) is a counted UTF-8 field. A number (2) is the
little-endian binary64 bit pattern. Preserve declaration order within
each entry. Global and alias order both come from cl_styles_decor_table.

K writes the JSON object and nested arrays. Nonfinite numbers become
null. All other numbers use base_display in JSON mode. Keys and values
use base_quote. Both formatters borrow the unwritten suffix of the
result buffer. The u64 result is the number of bytes, or the u32
maximum to request more space. The u64 maximum rejects malformed
input. Discard any partial bytes on either refusal. Release the buffer
after copying the completed payload into the expression generation.

Both JSON size functions use the same parsers as their writers.
They count valid UTF-8 bytes directly and pass control bytes, quotes
and backslashes through base_quote. A finite number goes through
base_display in JSON mode using a local scratch buffer. Reject
either maximum value from a size call before allocating the output.
Check the writer returned exactly the planned count before publishing.

### Atom declaration forms

cl_styles_atom_form takes the kind name, attribute name, projected value
and a string literal flag. Prior 0 means no form, 1 means link and 2
means prefix. The high word is the action and the low word counts
bytes written to the caller's buffer. Discard output on u64 maximum.

| Phase | Result |
|---|---|
| 0, one attribute | Store link (1), prefix (2) or role (3) from output. Carry 1 or 2 as the prior form. Pass style attributes (4) to the paint service. |
| 1, end of attributes | Finish style (5). |
| 2, paint states | Feed the state keys as repeated little-endian u32 lengths and UTF-8 bytes. Prepend the empty state (6) or leave paint intact (7). |
| 3 or 4, new or replaced map entry | Finish (7) or reject the duplicate after insertion. |

Action 8 carries a diagnostic ID, NUL and detail. Use the attribute span
during phase 0 and the declaration span afterward.

cl_styles_atom_declare walks all attributes up to the next style request
or refusal. Encode each attribute as a counted key, a one-byte string
literal flag and counted text. Use little-endian u32 lengths. Start
with six zero words. The cursor holds the next input byte and attribute
ordinal, the chosen form and normalized byte length, then the offset
and length of the last valid role in the input. Preserve both the field
bytes and the normalized output across calls. Allow the input length,
the name length and 256 further bytes for the output and diagnostics.

On action 4 the low word is the ordinal of the style request. Resume
only if the style check succeeds. On action 5 the output prefix holds
the form for packing. On action 8 the diagnostic follows that prefix.
The cursor ordinal selects the failing attribute, or the declaration
when it equals the attribute count. Call phase 3 or 4 after insertion.
The maximum u64 rejects a malformed projection or inadequate storage.

### Atom face bindings

cl_styles_atom_faces first requests typed code with action 1. Reply 2
propagates a type-service failure (action 4). Reply 1 provides the code
range, record name and container tag 0 (other), 1 (list) or 2 (bounded
list). A non-record uses an empty name. The high word selects action 3
for a completed five-word property row or 5 for an ID, NUL and detail
using the attribute span. The low word counts rows or diagnostic bytes.
Use separate row and message storage. Discard both on u64 maximum.

### Resolving Markdown atom lists

cl_styles_atom_names receives the raw names, declaration keys and
forms, and the aliases of this source. Strings use u32 little-endian
lengths. A declaration has its name, one byte for link (1) or prefix
(2), then the normalized form value. A scope entry contains the alias
and target. Mode 0 has no scopes, 1 has a visible scope and 2 has a
scope map without an entry for this source. Preserve alias order,
including repeated aliases. Pass the property syntax and literal flags
separately.

Action 1 publishes one four-word record per selected name in input
order. It contains byte offset, byte length, zero-based declaration
index and private form offset. Action 2 publishes the diagnostic ID,
NUL and detail. The low word counts records or bytes respectively.
Use cl_styles_atom_workspace with the names and both input byte
lengths before resolving. The high word counts four words per token
using the resolver's Unicode whitespace rules. The low word reserves
diagnostic bytes for both conflicting names, a form value or visible
key list, and the fixed message text. An unknown name builds a private
K arena of offsets sorted by the backtick-quoted spellings. Release
the arena on return. Discard the plan on any error. The maximum u64
rejects malformed descriptors or insufficient space.

### Measured atom styles

cl_styles_atom_finish accepts the three low presence bits for padding,
icon size and gap. Style 0 means missing, 1 means none and 2 means
solid. Width uses binary64 bits and a presence flag. Action 1 returns
the field mask in the low word. Bit 3 publishes a width in the separate
border slot. Action 2 reports a diagnostic byte count. Attribute the
error to the width span. Discard output on u64 maximum.

### Atom style row plan

cl_styles_atom_style takes kind name, full attribute key, literal bytes
and a string literal flag. Action 1 is ready. Action 2 requests color
validation on the indicated property with the returned text and
consecutive style IDs. Action 3 reports lower-atom-style, NUL and the
detail using the attribute span. The low word counts returned bytes.
Discard output on u64 maximum.

| u64 slot | Meaning |
|---|---|
| 0, 1 | State (base, hover, checked), byte offset of the bare property |
| 2, 3 | First text paint ID and consecutive count |
| 4, 5 | Numeric paint ID or zero, binary64 bits for paint or width |
| 6 | Measurement operation (none, padding, icon size, gap, width, border style, whole border) |
| 7, 8 | Solid bit and width presence |
| 9 | Open state before reporting the result of outline parsing |

Apply measurements before color validation. A whole border clears the
old width if none is present. Publish text paint followed by numeric
paint after validation succeeds. K uses cs_state_of from the vendored
syntax module and the atom variant of cl_styles_words.

### Per-declaration atom storage

Start each declaration with 13 zero u64 words and a byte arena. A
store owns both regions until the paint and measured fields have been
copied to the declaration. State references encode length in the high
word and arena offset in the low word. Reserve four more u64 words per
appended row and the length of the current text once, including when
several IDs share that text.

| Header words | Meaning |
|---|---|
| 0, 1 | Next byte offset and total paint rows |
| 2 through 4 | Padding, iconSize and gap references, or zero |
| 5 through 8 | Width bits and presence, style tag and last width span handle |
| 9 through 12 | State count and insertion order of base, hover and checked |
| After header | State key, paint ID, literal kind and reference or binary64 bits per row |

Feed cl_styles_atom_store the row plan and a color-service completion.
Reply 1 publishes success. Reply 2 retains changes preceding a failed
color check. Reply 3 retains state opening on an outline parse error.
False signals malformed storage or insufficient capacity. Discard the
declaration on failure. cl_styles_atom_summary applies the measured
field rules to this store and preserves the width span for a refusal.

Read slots in order with cl_styles_atom_rows. Zero ends the sequence.
The high word is the state key plus one and the low word counts bytes.
The stream uses the decoration writer's binary literal representation.
One text value can serve four color rows. For a separate row stream,
four times the arena length plus ten bytes per paint row suffices.

For a declaration, call cl_styles_atom_capacity with the lengths of
the name, value, role and arena, and the final store. Keep the store
and arena unchanged while cl_styles_atom_pack writes into the result.
The capacity counts each reference separately and includes an empty
base state when absent. It is exact for a valid declaration. For a
width refusal it reserves the name length plus 640 bytes, including
the decimal spelling and message. The maximum u32 refuses malformed
storage or an unrepresentable capacity. The packer lends the suffix
after each five-byte header to the row writer and fills the tag and
byte count on success. Its upper word is 1 for a declaration or 2
for an error message. The low word counts bytes. Discard all bytes on
the maximum u64. The adapter tracks spans and forwards color checks.

### Atom table rendering and binding

Call cl_styles_atom_sizes with the names, selection plan and stored
declarations. The high word counts kind bytes and the low word counts
paint bytes, including every repeated local alias in plan order. The
maximum u64 rejects invalid input or a length reaching the reserved
maximum u32. Keep those inputs unchanged and lend both exact buffers
to cl_styles_atom_gather. Check that the returned counts agree before
publishing either buffer. The maximum u32 alone reports a short buffer.

Call cl_styles_atom_json_size on the kind rows. Lend its exact byte
count to cl_styles_atom_json with the same rows. Each
row starts with the form tag, a border presence byte and eight
little-endian binary64 bits, followed by counted gap, icon size,
normalized form, local name, padding and role. Empty optional values
are omitted. K writes members in JSON map order, escaping the name
and formatting the border directly into the remaining output slice
through base. The maximum u32 requests a larger result buffer and
the maximum u64 rejects malformed rows.

cl_styles_atom_publish requests the atom list first and paint second.
Reply 0 starts. Reply 1 publishes the list property and requests paint.
Reply 2 publishes paint and completes. Reply 3 propagates the type
service failure. The upper word gives the action (1 to 4, respectively)
and the low word counts newly staged rows. Retain the first binding
if the second service call fails.

### Atom paint keys

cl_styles_atom_paint receives each selected name as a u32-length
string, a state byte (base, hover, checked) and a counted binary row
stream. It constructs the qualified keys, sorts by UTF-8 bytes and
replaces an earlier equal key with the latest rows. K owns a byte
arena for qualified names and a sorted u64 arena for pairs of key
and row offsets. It finds the insertion point by binary search.
An equal name updates the existing slot. Both arenas die on return.
Lend a result buffer up to twice the input length. The result is the
number of bytes to send to cl_styles_decor_json. The maximum u32
rejects malformed descriptors, short buffers and allocation failures.

## State parts

The routing entry point consumes names with little-endian lengths.
It selects the target refusal, source position and list checks before
evaluating the press opacity conflict. The expansion and base entry
points request component and side expressions by ordinal. The choice
entry point consumes an expression graph and emits the constructor
sequence, including capture avoidance. The press entry point
computes the scale quotient. The placement plan holds the order of
press checks, discarded duplicates, output slots, early indices and
class boundary. The adapter supplies the separate disabled-look
service and reconstructs syntax values and spans. See coverage.csv
for the remaining Rust and evidence.json for each replay snapshot.

`cl_styles_state_finish` takes the exact header and placement triples
from cl_styles_state_place and one byte per folded row for class
provenance. Lend one u32 per base row for early press indices and a
byte per row after the base. K checks contiguous output positions,
copies the fold flags and appends the late press flags in output order.
The return value counts the early indices. On CL_NONE discard both
outputs. Rust converts the two completed views to the syntax types.

`cl_styles_state_choose` receives preorder triples of kind, variable
offset and variable length. K stores the subtree end and unset bit in
a local arena of ClStateShape records. The path, inherited bindings
and command stream use private u32 arenas. Each call releases these
arenas on return. Pass false for snapshot and an empty work slice to
receive just the result. A high word of 1 reports the command count,
2 the diagnostic byte count and 3 the exact required command count
for retry. The plan stays unchanged on errors and short output.
An all-ones result indicates invalid input or storage failure.

The optional snapshot returns four words per expression in preorder.
The first two are the exclusive subtree end and unset flag. The last
two are reserved and zeroed. This form retains the old short-plan
reply of CL_NONE and rejects an undersized work slice.

`cl_styles_state_slots` takes the successful prefix plan, the number
of source expressions and a writable u32 per command. Zero means
an invalid command, source, tree shape or short buffer. Otherwise
the result is the number of expression slots to lend. Run the
commands in reverse. Each given slot is the destination. For a
three-child command, take children from offsets 2, 1 and 0, in
that order. For two children use offsets 1 and 0. For a single
child take the destination itself before replacing it. The root
occupies slot zero.

### Conditions and folded rows

`cl_styles_state_conditions` reads the base attribute stream. Five
pairs hold a one-based row ordinal and an instruction in the order
disabled, checked, aria-checked, aria-selected, aria-pressed. Zero
means absent. Instructions 1 to 4 copy, use false, use true or
compare with the string true. Bit 3 appends the term to an OR at the
first state span. A nonzero result asks for the expression type of
the indicated row. Reply 1 for Boolean or 2 for another type. Return
a compile error immediately. Ignore the partial pairs until success.

`cl_styles_state_order` takes counted state names and two condition
presence bits. It publishes triples of part ordinal, phase and bucket.
Host looks run in source order using buckets 1 and 2, assigned on
first encounter. Checked and disabled run in that order using bucket 0.
A missing condition suppresses only that phase. Press rows use their
own placement plan. For each visited row, expand the longhands in the
order returned by `cl_styles_state_part`. Stop on a service error.

`cl_styles_state_write` maintains one ordered table per fold operation.
Its first four bytes count occupied bytes after the header. Each entry
contains a bucket byte, a class flag byte and a u32-length-prefixed
name. Provide six bytes plus the name length for a new key. Replacement
moves the key to the end and needs no growth. The low word returns
the old one-based position in this bucket, or zero. The high word says
whether all contributions are class rows. Rust holds parallel Attr,
Expr and Fold values while K determines their order and provenance.

`cl_styles_state_under` takes a previous index, counted implicit names
and a base service reply. Initially pass CL_NONE as the reply. A zero
result asks for base_of. Reply zero for absent or a one-based index.
The high word of a final result selects a previous fold, a base, an
implicit value or an unset row (1 to 4). The low word supplies the
ordinal. An earlier fold suppresses both other lookups.

`cl_styles_state_source` receives the original row name and phase.
Input bits 0 through 5 mean written base, written row, metric, mapped,
prior selection and class. A nonzero high word requests the selection
with the returned UTF-8 key. Reply 1 for found and 2 for missing.
Output bits 0 and 1 retain base and row attribution. Values 4, 8 and
16 select an existing choice, base row or unwritten origin. Values 32
and 64 select the authored row or a class choice. A metric removes
written attribution while preserving any pre-existing selection.
All scratch belongs to this call chain. A refusal drops it before
returning the error. No output borrow outlives the source generation.

### Direct class rows

`cl_styles_class_single` receives counted names of the node and the
resolved declaration. It returns zero-based source ordinals, keeping
duplicate declarations in order and suppressing every occurrence of
a name the node supplies. This path does not split shorthand rows.

## Shorthand projection and binding

`cl_style_values` accepts the same UTF-8 bytes and expression nodes
as `cl_tags_attr_valued`. The output contains style IDs in publication
order. A high word of 0 returns no rows, 1 copies the input expression,
2 requests a sides result, 3 requests one component per row, and 4
uses the side at each index. Reply 1 if sides returned no split and 2
if it supplied expressions. Return service failures immediately.
The values group’s cl_values_four_sided matches the two-row and
four-row families in
the pinned schema.

`cl_styles_component` walks an expression projection in preorder.
Each node has a kind byte and a binary64 payload slot. Two stack
words and three plan words per node suffice. The caller follows the
triples of source ordinal, operation and component index. Leaf services
execute left to right. Constructors follow their children. They reuse
conditions, subjects, binders and source spans. K reuses the traversal
stack to publish the result storage plan. Word zero is the maximum
number of live expressions. For step i the destination is word 2i+1.
A leaf takes an empty destination. A let replaces its body in that
slot. A conditional or match also consumes the second input in word
2i. On success slot zero holds the only remaining expression. Release
the other loans and return that expression. On failure release all
live expressions. The width operation
preserves named lengths, converts point lengths by four thirds, and
parses the original text at binary64 precision after CSS admission at
binary32. Numeric errors use the vendored number formatter.

`cl_styles_border` walks CSS words with the same offsets as the
shorthand splitter. It returns a counted width, style and colour or
a diagnostic ID and message separated by NUL. The high word is 0 for
success, 1 for a diagnostic and 2 to 4 for service requests by word
index. Each word starts with reply zero. A dynamic kernel colour
check replies 1 if accepted and 2 otherwise. A role hint replies 3
with the lead text or 4 if absent. For a dotted design name, reply 8
plus bits for a bound theme, a named token, a scale base and a length
measurement. The returned storage belongs to the calling projection.
For request 3 use cl_styles_border_hint with the original attribute
name, full value, rejected word and byte position from the first four
output bytes. It calls cl_edits_role_hint in colour mode, shifts the
range with cl_edits_shifted and renders the proposal with cl_edits_lead.
Zero means absent. A positive length returns the lead bytes. Discard
output on CL_NONE. Rust supplies the kernel colour and design services.

After a successful parse, lend the three counted fields to
`cl_styles_border_part`. Slot 0 selects width, 1 selects style and
2 selects colour. The function validates every field and the final
offset. Result 0 borrows a string from the reply using the byte
offset and size in the low and high halves of the output word.
Result 1 returns binary64 width bits in that word. CL_NONE refuses
a malformed reply, invalid slot or missing output word.

`cl_styles_bind_shorthand` publishes triples for normalization,
component selection, typed compilation, validation, row publication
and the implied font marker. A type-font request returns before any
normal row. Reply 1 if already handled and 2 to continue. Clearing
the font compiles once and validates all nine rows before publication.
A normal component publishes as soon as its check succeeds. A later
failure retains that prefix. An invalid projection or short exchange
buffer returns CL_TAGS_BAD and publishes no command.

### Retained fold sources

For an element with multiple state contributions, use
[fold_sources.lsrk](../shared/fold_sources.lsrk) and the
[shared staging recipe](../EXPORTS.md#folded-state-sources).
cl_fold_write retains the complete history behind each ClFold.
cl_fold_heads emits the latest row of each longhand in final order.
cl_fold_select delegates the candidate and condition ordering and
numeric leaf rebasing to the sites group's selection routine. The
standalone Rust adapter still constructs the live choice expressions.
The stage-specific tests belong to the parent shared check.
