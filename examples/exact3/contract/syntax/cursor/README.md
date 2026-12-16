# Parser cursor and lossless CST

The cursor owns token movement and raw-event publication. See the parent
PLAN.md for signatures. A parser borrows the initialized token prefix,
including EOF, and a decoded byte buffer. Discarded branches use private
side-table loans. Restore the saved counters on every return while
retaining token progress and the CST event sink. An expect failure
preserves the current token position.

The green tree builder accepts source bytes, a complete five-word raw
token stream and completed four-word parser events. K checks the source
partition, adds delimiter groups, sorts intervals with stable ties, removes
redundant neighbors, skips crossings and publishes preorder nodes.
For R raw tokens and E input events, loan R stack words, 6(R+E) order
words and 9(R+E+1) output words. On failure discard unpublished rows
and retry with larger loans. Drop the whole tree by releasing the loans.

Each node has nine words in the following order.

| Offset | Value |
|---|---|
| 0 | SyntaxKind ordinal |
| 1, 2 | First and past-last raw token indices |
| 3, 4 | First and past-last source offsets |
| 5 | Parent index or CS_NONE at the root |
| 6 | Zero-based node ordinal within the parent |
| 7 | First row following the subtree |
| 8 | Number of immediate node children |

Uncovered raw intervals are the token children. Paths are generated on
demand in K, starting at root. A source range reconstructs exact text
without copying all the descendants. Offset searches include both
endpoints, favoring the first sibling at a shared boundary.

Run ./check.sh with the same environment as the parent. The private
event projection in oracle/expose.rs is compiled only in scratch.
The original Rust crate independently produces expected public CSTs.
The parser still chooses when to call mark and finish and parses
the slipped source. K computes and emits each completed interval,
builds the tree and supplies paths and token projection. It reconstructs Rust values for the
original clients. The remaining parser methods have only partial coverage.

The lazy line index is a loan of start/end byte pairs that excludes
CRLF and a trailing empty line. p.lines is zero until a complete index
is available. A number returns a source range. Method edits have
three words per change, the token ID for both end spans and the start
and end offsets in a replacement buffer. The parser advances to just
after the closing parenthesis before it asks for a repair plan. Retry
a refused plan without consuming more tokens. Only a zero status
publishes the prefix. The private Rust oracle helpers are projections
appended to parser.rs and migrate.rs in the capture copy only.

The block frame has five words. A mark, live item count, phase,
discard mark and child start survive a call into the item grammar.
The parser owns the live and discarded side tables separately.
On a discarded child cs_p_block_resume restores the parent even
on failure. A failed child does not complete its mark. Event counts
remain observable on failure. PLAN.md gives the call sequence.

The public raw parser is the oracle for ungrouped imports, name
aliases and error locations with a nonzero source ID. Private block
items consume one identifier and allocate one temporary binder.
For diagnostic ordering the capture returns the lexical and parsed
streams before merging. The public raw parser supplies the final
sequence. The harness resolves each expected ID by comparing all
message and position fields. It covers the 20-error cap and the
retired-spelling exception. The migration group owns the predicate
supplied to the ordering stage.

Timer suggestions and type annotation diagnostics use base_display on
the token's binary64 value. Raw numeric spelling still borrows the
source when a type suffix or wire assertion needs the original digits.
The message writers return CS_NONE on insufficient space. The platform
key reader publishes its name and advances across the equals sign only
after the entire key fits. The first token and third token supply the
start and end positions of the name.

## Declaration loop

Start each request with a saved start token ID. Call cs_p_declaration
on the cursor and the current routes-presence flag. It resets in_block
and consumes any number of slashdash prefixes. A successful request
returns a CS_D_* tag. The requested production consumes its own keyword,
including enum, whose child decides between a Slate enum and a vocabulary.
Consume exactly one token for CS_D_SEPARATOR and none for CS_D_END.

Save p after the request. If its position differs from start, use
cs_p_discard_begin to save it and lend the child empty side tables and
an empty file. A chain of prefixes needs only one such loan. The
intermediate declarations have no side effects beyond their events.
Pass a failed request through as the child result. An ungrouped use
goes to cs_p_use_decl. Finish a grouped use through cs_p_use_tail before
resuming. A timeline goes to cs_p_timeline with a loan of previous
timeline keyword IDs. Only append a successful live timeline. The
name span is the next token's span. On a duplicate, the result value
identifies the earlier keyword and the diagnostic points to this head.

Render a dispatch, timeline or ungrouped use error before recovery
with cs_p_decl_message. Other productions render their own messages.
Keep the child's recovered diagnostics before its final error.
cs_p_decl_resume restores isolated tables, completes slashdash events
inside out and returns the running refusal count. CS_D_MORE starts
another request. CS_D_STOP rejects the file. CS_D_CLOSE hands it to
the deferred method, property, error ordering and normalization passes.
A first refused component suppresses the partial root. Capacity failure
cancels this attempt. The caller must retain neither a root nor an event
prefix on exhaustion.

## Arguments

Loan two zeroed words for count and depth and one output ID per
argument. Call cs_p_call_next after the opening parenthesis and again
after each comma, passing the deepest child so far. CS_P_ARGS_DONE
consumes the closing parenthesis and sets p.last. CS_P_ARG_COLON
leaves the cursor on the colon. On success the returned length covers
the key bytes before the equals sign, with dots and without spaces.
Zero requests an unnamed child. Only an unnamed argument can start
an arrow. A short name loan leaves the cursor at its original token.

After a named child, pass the text, child and first-token span IDs to
cs_p_named_arg with a loan of three cells. The returned variant belongs
to CsExpr. Register the new occurrence with the expression group over
the whole argument and store its row with the tree builder. Send that
row ID, or the unnamed child directly, to cs_p_call_resume. A zero
status requests the next argument. Forward any failure and discard
the unpublished list. The replay uses numeric children and local IDs
to check this interface independently of the expression grammar.

## Authored values and retired view keywords

Supply cs_p_margin_value with the parser's original source and line
index loan, the first and last value spans, a pending result span and
a byte loan. On success the byte count covers the original value with
LF between lines. A multiline result span ends at the first line's
exclusive end. CS_NONE with zero status skips a malformed range.
On capacity failure the caller may retry the same input. The line
index may already be cached, and the output span is untouched.

For cs_p_retired_view lend a slice of diagnostic keyword token IDs and
a separate slice of edit triples. Each triple identifies a start token,
end token and replacement text ID. Store the returned message bytes
at the diagnostic's index. No diagnostic or edit index advances until
both rows and the message fit.

## Pending calls at file close

Pass cs_p_finish_calls the declared function, shape and action names
and the hidden names as byte-range pairs into text. Each pending call
has five words. The name range comes first, then an in-block flag
and a half-open range of pending edit IDs. Place the free calls first
and methods second. The host flag means at least one component lists
members files. The plan index identifies the call and its original
span. Loan one plan word per call and a separate edit order with any
pre-existing edits first.

A CS_CALL_FORM plan publishes the free-call error and appends its
edits. CS_CALL_SHADOW requests a new method diagnostic. A later
decision preserves the call's in-block flag and either the original
free-call error or the message from cs_p_shadow_message. Send the
latter with if_action set. CS_CALL_SKIP discards an entry. Emit
retired errors between the free-call and method diagnostics, then
order the complete file errors. On insufficient space preserve the
input counts and retry with fresh output loans.

## File diagnostics

At end of input call cs_p_property_errors with component and property
counts and one message buffer. A nonzero length attaches the same
syntax-property-component message to each property keyword span.
Place these errors after the shadowed methods.

For every diagnostic supply its line, column and migration group's
is_retired bit. Loan one output word per input row. On a normal close
cs_p_file_refusals orders by line, column and insertion index, then
keeps the first 20 unless any row is retired. On an early stop skip
this pass. For the final merge, prefix this stream with the lexical
refusals and pass their count to cs_p_merge_refusals. It suppresses
parser errors on refused lines before ordering and capping. An empty
lexical prefix leaves the parser stream in its original order. Neither
call moves messages. Read only the successful count of output IDs.

The cursor integration installs oracle/install.py in a scratch copy.
It routes the reserved-word predicate, property-placement check and
both diagnostic passes to K alongside lexical scanning and CST building.
The parser still decides when to stop and whether to normalize.

## Style and keyframe attributes

Call cs_p_literal_next at the beginning of a line and after each
accepted value. CS_P_ATTR_END closes the row, preserving a closing
brace for the enclosing production. For CS_P_ATTR_CSS or CS_P_ATTR_FORM
call cs_p_literal_expected at the current token. Both correspond to
syntax-expected-attr. For an accepted key, the returned ID names the
key and the cursor points to its value. Have the expression group
parse the value and apply physical units before resuming.

Pass the resulting CsExpr tag, row ID, numeric bits and span to
cs_p_literal_resume. On success append the three words for the name
token, value ID and past-last token. The tree writer sets written
and records the extent under the original name span. On
CS_P_NOT_LITERAL or CS_P_UNQUOTED_UNIT read the returned message
length and span. Retry a failed buffer loan without advancing the
cursor or publishing a row. Duplicate checking spans the enclosing
style and uses the name group's separate pass.

## CST adapters

The installed lex_cst loans five words per possible leaf to K, then
decodes the returned SyntaxKind and byte ranges. For edit geometry
the parser still supplies the result of parsing the slipped program. The adapter lends the builder's published
preorder rows and raw tokens to cs_measure_edit_geometry. A delimiter
must occupy the full token at either end of the group. The K result
reports changed lines, the slip result and balanced exact round-trip.
The Wasm harness checks all three fields against the original Rust
results. Hand-constructed trees use the query stream below.

## Function and action signatures

Start cs_p_signature_next on the keyword with count zero and the
keyword token ID as head. The next token supplies the declared name
and its span. CS_SIG_TYPED requests a type and any refinement for
the parameter named by the result token. CS_SIG_BARE identifies an
untyped action parameter. Send the request and parsed type row to
cs_p_signature_add. Loan two words per parameter, the name token and
the type row or CS_NONE. On capacity failure keep the old count and
retry the append in a larger loan. Resume cs_p_signature_next with
the updated count and the same head.

CS_SIG_ACTION leaves the body to the action grammar. CS_SIG_RETURN
requests the return type and its refinement, followed by cs_p_fn_body.
CS_SIG_INLINE requests an expression followed by a newline, and
CS_SIG_BLOCK requests the indented body after its Indent token.
On CS_SIG_REPEATED the result identifies the first declaration and
the span belongs to the just-consumed parameter. Other refusals carry
the offending token ID. Render them with cs_p_signature_message.
The caller owns binding spans, refinement targets and final tree rows.

## View node dispatch

For cs_p_node pass p.view_depth, the token prefix beginning at p.pos,
the corresponding text and a message loan. Four rows suffice. End
a shorter prefix with EOF. Text ranges still address the whole text
loan. The function reads without advancing. On CS_NONE discard the
message. Check the row layout and retry a short loan at the same
cursor. The adapter reserves 512 bytes plus twice the input text size.

A CS_NODE_CHILDREN result consumes value tokens, including a newline
when present. Record the extent and append the Children row. For
other requests pass value as the depth while parsing the selected
child, starting at the original position. Restore the parent depth
on either return. CS_NODE_WHEN and CS_NODE_EACH request the retired
view edit before entering the if or for child. CS_NODE_DISCARD
requests a private child store. CS_NODE_CONTINUE identifies a
misindented attribute. Use cs_p_at_continuation directly to recognize
the same keys in an attribute block.

Refusal codes 20 through 28 return the number of message bytes.
Only CS_NODE_NEWLINE consumes the first token before reporting
the second token's span. The others leave the cursor on the head.
The integrated adapter translates requests into calls on the
existing Rust children. It still allocates the rows, invokes
retirement edits and records extents.

## Statement heads

Save the starting token ID and pass the collection grammar's at_write
result to cs_p_stmt_head. Success reserves a statement depth and
returns a CsStmt ordinal with the target name token ID. IF, MATCH and
WRITE leave the cursor on the keyword for the child grammar. WRITE is
a private request for the collection group. LET and ASSIGN request an
expression. Record the assignment extent before closing. SEND requests
a source target followed by cs_p_stmt_send and call arguments. COMMAND
starts at the first argument. For a four-token command head pass
dotted=true to cs_p_stmt_name. Resource verbs have no child.

A failed head leaves depth unchanged. Always close a successful head
once with cs_p_stmt_end, passing the result of its child or a success
for an empty child. Failure propagates after restoring depth. The
closer consumes an item terminator for non-branch statements. Report
cursor errors with cs_p_stmt_message and the span of the token in
the error value. A short byte loan returns CS_NONE and can be retried
at the same position. The caller publishes completed tree rows only
after success. The native adapter uses
cs_p_statement with at most five token rows and cs_p_statement_close
with the preceding, current and following rows. It passes one previous
row when available for newline hints. A shorter window must end at EOF.
The head returns the number of bytes of the name or error and publishes
four words. They are the consumed count, name or error token ID, child
depth and optional binder token ID. Translate token IDs relative to the
window. Record a present binder under the keyword span even when the
send equals sign is missing. The closer publishes consumed count, zero
and parent depth. A child failure closes without advancing. On CS_NONE
the state loan stays unchanged and any message bytes are unpublished.

Rust still evaluates the collection predicate, calls the child grammar,
publishes the name and extent maps and converts the results into Stmt.
It still consumes the opening parenthesis after the send source in the
adapter. The K-only differential also checks cs_p_stmt_send.

## Conditional statements

After a successful IF request, save the entered depth and consume the
keyword. Parse a condition and a required block. Use cs_p_if_body_error
on a failed open or close, passing the keyword token ID and cursor.
Pass through any child error unchanged. Store each live keyword ID,
condition ID and then-list ID with cs_p_if_then. A short loan reports
CS_TOKEN_FULL before writing. There are three words per live arm.

Call cs_p_if_next with first=true on the initial arm. END leaves
unrelated newlines untouched. ELIF consumes the keyword, reserves a
level and returns the new keyword ID. Continue with first=false.
ELSE consumes the line. Use cs_p_else_open with the current arm's
keyword ID, cs_p_block_more and cs_p_else_close. The live else body
does not discard disabled items. SKIP_BODY and SKIP_BRANCH require
cs_p_discard_begin, then either a required else block or a nested
statement. Pass the saved cursor, returned mark and child result to
cs_p_if_discard_end even on failure. Only a successful discard records
the disabled item. Use cs_p_if_message for branch errors.

Fold successful arms from last to first with cs_p_if_fold. Supply
the last else-list ID or an empty list, then a singleton list of
the just-built child at each earlier arm. The four returned cells
are condition, then, otherwise and span. Publish through the tree
owner. On every exit call cs_p_if_finish with the saved depth before
cs_p_stmt_end. The differential uses single-token conditions and
numeric assignments.

The native adapter lends the immutable parser token rows to
cs_p_if_suffix once each then-body has completed. Pass the current
position, depth and whether this was the initial if. The state words
give the next position, the keyword or diagnostic token and the
updated depth. Leave the state untouched on CS_NONE and retry with
a larger message loan. The adapter supplies the child expressions and
blocks, restores the outer depth on either outcome and folds the
returned arms into Rust Stmt values in reverse order.

## Match statements

Parse the subject and pass the result of cs_p_is_enum_match_ahead
from the expression group as multi. Initialize three words with
cs_p_match_init and open an ordinary block. Each cs_p_match_arm
consumes an optional case keyword. Save the starting token for
the span. SOME returns a binder token ID, NONE needs no binder
and PATTERN passes control to cs_p_parse_match_pattern. After the
pattern, cs_p_match_header checks retired braces, eats the optional
colon and returns a binder or CS_NONE for case_end. Run case_end
with statements and the optional name. Allow an empty indented
body. Errors retain the offending token ID. Use cs_p_match_message
with the original match keyword ID for diagnostics.

Resume with body and pattern IDs and a span row. For PATTERN the
three cells form a StmtMatchArm (83). Only live entries go in the
arm list. For option arms the three slots hold the binder token,
some body and none body. A disabled arm still fills an option slot,
just as in the original closure. Do not lose that slot on discard.
After completing the block call cs_p_match_close. It checks both
option arms or a nonempty pattern list. Construct tuple 182 from
the binder text and some body for an option match. Pass that tuple
or the arm list as selected to cs_p_match_cells. Publish statement
type 51 with the variant returned by close. A short loan leaves the
cells unchanged. The native adapter still uses Rust for this child.

## Joining the tree and expression owners

The full join also includes assembly.lsrk. It depends on CsTree.
The cursor-only build ends at cell production so that group-specific
tests still run without the tree or expression modules. Use the same
document cursor before and after cs_p_parse_match_pattern. Store each
returned pattern with cs_p_arm_row. Pass only live arm IDs to
cs_p_match_row. For an option match the tuple is constructed there.
The caller lends a validated token stream, decoded text and slots
from cs_p_match_init. The result is a checked Stmt row, ready for a
parent list. The file owner retains sole authority to commit the root.

For if chains pass only the initialized arm triples to cs_p_if_row.
Use a real empty list for an absent else. The builder places each
nested conditional in a singleton list and preserves the source span
of each branch. The current condition and then-list handles must belong
to the same tree. Both builders use a private copy of all allocation
lengths. An exhausted row, cell, list or text loan leaves those lengths
unchanged. Discard out-of-prefix bytes before retrying.

## Parser map insertions

cs_p_side_insert takes token IDs and appends exactly four words in
the order in PLAN.md. The caller retains logs between calls. Kinds
2 and 4 take a single name or source token and a final zero. Kinds
5 and 6 take an inclusive range. Capacity, token bounds, order and
counter checks precede any writes. Use cs_p_match_logged when a
match arm contributes to NameSpans. It records a parsed binder even
when the closing parenthesis is missing. Supply a separate side
slice and log count for discarded arms. A short loan leaves both
cursor and log count unchanged for retry.


## Recording grammar events

With a CST sink, keep one raw token ID per logical token in file
order. Synthetic tokens use CS_NONE. Pass this column and the
current token position to cs_p_interval_mark. The result is a raw
ID or CS_NONE at the end. On success pass the saved mark, current
position, SyntaxKind tag and published event count to
cs_p_interval_end. Append its four words only for status zero and
value one. They give the first raw index, exclusive end, kind and
sequence number. A short loan leaves the log intact. A failed
production can drop its mark without calling finish. The full K
parser reads the same column at stride eleven and writes directly
into the event log.

## Joining an action body

Call cs_p_action_head at a statement boundary with trusted tokens.
It gets write lookahead from decl. After a Let or Assign request,
pass the same parser and the expression owner's CsEx state to
cs_p_value_statement. The caller retains its token stream, decoded
bytes, shared document, expression effects, stack and diagnostics.
Keep maps and logs separate from side and x.logs. Assignment uses
the view owner's last significant token to record the extent before
checking the terminator. Both statement variants use the target
token for their span. On CS_EX_FULL discard uncommitted bytes and
repeat from the accepted head. On a syntax error preserve the
returned cursor, expression diagnostics, completed events and
maps for recovery. Only success produces a checked Stmt row.

Use cs_p_action_begin when recording NameSpans. It consults the
same head parser and retains a successful send target even if
the equals sign is missing. For Command through Retry, follow with
cs_p_invocation. The source alias table uses the view group's
cumulative byte ends in triples. The optional source and target
records are separate. The argument list occupies stack words below
the expression child and becomes an ordered list only on success.
The native parser still provides these statement children in its
isolated check. The full graph uses the K producers.

## Statement ABI

cs_p_action_line parses one statement into a fresh generation.
Lend validated lexer rows and optionally an expanded template tail.
Use the view alias table. The state needs 24 words. Initialize
words 0 through 6 with position, original count including EOF,
expression depth, previous tree height, optional binder counter,
occurrence count and strict equality stop flag. Set 7 to one to
record CST events or zero to disable them. Word 8 is the incoming
statement depth.

Status zero returns a Stmt row. Status 201 requests an if, match or
collection write child, returns its tag and reserves its depth for
cs_p_stmt_end. Status 202 returns an expression diagnostic code.
Statement diagnostics return the original code and token. On 100
discard all scratch and repeat with more space. The state remains
unchanged. Never publish a root on a failed or incomplete call.

Words 0 through 6 hold the updated cursor, 7 the event count or
CS_NONE, 8 the current statement depth, 9 the expression log length,
10 through 13 the refusal span, 14 the message size and 15 the
expression work. Words 16 through 20 give row, cell, range, edge and
byte counts. Words 21 through 23 give map record count, name count
and head tag. Keep the two effect logs separate through publication.

## Nested action statements

cs_p_action accepts the same loans as cs_p_action_line. It drives
expressions, calls, conditional chains, option matches and pattern
matches through child completion. Use cs_p_action_line when the
caller needs to handle control requests itself.

Status 201 from cs_p_action identifies a collection write, including
one inside a nested block. The entire input state remains unchanged.
Hand the original statement to a driver with a collection owner.
Status 100 also preserves every state word. Discard all outstanding
scratch and retry with longer loans. A syntax error returns the
diagnostic and progress after restoring the input statement depth.
Only status zero publishes a statement row.

K owns a local arena of at most 64 suspended controls. A sibling
reuses its predecessor's slot. A pending control reserves eight
stack words, three more per completed conditional arm and one per
live list entry. Expressions borrow the suffix above those entries.
A disabled statement uses temporary side-table counters. Restore
both log lengths and the binder counter even when its child fails.
Events and token progress survive. Disabled option arms supply their
body to the enclosing match, matching the Rust closure. Disabled
enum arms and ordinary statements release their private tree rows.

## Opening an action match arm

Use cs_p_case_open after block_next. Pass the original match
keyword ID as head, the arm slots and the expression owner's tree.
Retain the entry token's span. Success returns CS_M_SOME with the
binder token, CS_M_NONE or CS_M_PATTERN with the completed pattern
row. The view owner checks the case terminator in statement mode.
Parse the body and pass the request, pattern row if present, body
list and saved span to cs_p_arm_row. Use an isolated map for a
disabled arm. An incomplete closing parenthesis still publishes a
successfully parsed binder. A short loan leaves the entry position,
tree lengths and map count unchanged.

## Line operations and option binders

cs_p_line takes an immutable token stream and the start position.
Mode zero skips newlines. Mode one tests block continuation and
consumes an ending dedent. Modes two and three require a newline
and an item terminator respectively. On success use value as the new
position. Only mode one can return status one for a continuing block.
Status 11 returns a diagnostic length with no movement. On CS_NONE
check the inputs or retry with more diagnostic storage.

cs_p_option_binder takes the sequence in state[0]. A successful name
advances the counter. On CS_NONE keep the original sequence. The
16-byte loan accommodates the largest supported synthetic name.

## Token expectations

cs_p_consume uses the same stream and position as cs_p_line.
Modes zero through four require punctuation, a keyword, a case
word, a binder and a field respectively. Pass the spelling in
the first three modes. Status zero returns the next position.
Statuses 8, 9 and 10 give the length of an expectation, reserved
word or name diagnostic. CS_NONE signals invalid input or a short
buffer. Only success advances the cursor.

## Name checks and key publication

The scratch installer replaces parser/names.rs as a unit. The adapter
encodes tokens, loans output buffers, requests a child expression from
the calling grammar and decodes the returned row. K decides which keys
and binders to accept, writes diagnostics and commits token positions.

Pass cs_p_name_policy the same initialized stream as cs_p_consume.
Modes 0 through 3 check a continuation, the initializer line, a type
annotation and persistence. On success use the returned position. The
first refusal uses the caller's context ID. The others have status 2
for an expected expression, 8 for an expectation, 11 for an expected
newline and 17 for persistence on a derive. The value is a byte count.
Mode 4 returns the dotted word count and mode 5 the platform key width.
Zero means absent. Neither lookahead moves the parser.

For cs_p_read_key pass zero words for a platform attribute or the
dotted word count for a named argument. On success state[0] holds
the position past the equals sign and state[1] the final name column.
Discard a short buffer and retry with the previous state. After
the expression returns, cs_p_named_row publishes the name, child
and original span handles followed by the new expression depth.

## Source text and migration edits

Use one state array of five words and an initially empty line loan
per source. Preserve state[0] and the line pairs until releasing the
source. Status CS_STACK_FULL asks for a larger line loan. In mode 0
cs_p_source_text returns the number's start and end offsets in words
1 and 2. Mode 1 writes normalized margin bytes and returns the first
line, start column, end column and source ID in words 1 through 4.
CS_TEXT_FULL leaves the result span unpublished. A successful result
of CS_NONE skips an invalid margin. A complete line index can be
reused even when the margin output requires a retry.

cs_p_method_plan consumes the cached token loan and the exclusive
end position. Supply nine edit words and the name length plus four
bytes. cs_p_view_plan emits one diagnostic reference, three replacement
words and the explanation. Publish them as a pair on success.

## Querying a tree after editing public fields

The compact tree uses contiguous ranges into the immutable source.
For a caller's edited tree use cs_cst_query. Encode preorder events
in groups of six u32 words. Tag 0 opens a node and carries its kind,
then the low and high halves of its start and end byte offsets. Tag 1
identifies a leaf and uses words 2 and 4 for the start and end in
the byte loan. Tag 2 closes the node. Zero unused words. Token text
need not agree with the source offsets or be contiguous.

Loan one stack word per level and four state words. On success
state holds the node count, leaf count, matching preorder node ID
or CS_NONE, and balance as zero or one. The result value is the
initialized output byte length. Discard partial text on failure.
State remains unchanged for malformed events and short loans.
K checks the first and last direct children of each delimiter
group. A covering sibling takes precedence over all later siblings,
even when offsets overlap or range order has changed.

## Indented body requests

Use a fresh seven-word state and eight event words per body.
Start cs_p_body_step with child set to CS_NONE. Pass the original
token loan and current position on every step. Status one requests
an ordinary item. Status two requests a disabled item with isolated
side tables. After a successful child resume with its handle and
next position. Propagate a child's error without resuming.

On status zero publish the first state[1] handles. State[5] holds
the next position and state[6] the number of new events, including
a final disabled item and its enclosing block when both finish at
once. Pass the current event sequence or CS_NONE without a sink.
Statuses 11, 12 and 13 carry the diagnostic length for a missing
newline, a retired brace opener and an empty required body. Retain
any events on grammar errors. CS_NONE means the step could not
commit. Retry short loans from the previous cursor and state.

## Match callback requests

Use cs_p_match_request with three CS_NONE slots and the keyword ID.
Step zero reads an arm. Result 43 requests some, 44 requests none,
45 asks for a pattern child. The three info words are the next token
index, the result token and an optional binder. Record the binder on
a missing right parenthesis too. CS_NONE leaves info untouched on a
short diagnostic loan. Pass the successful arm status and token back
after the pattern. The new result selects the optional case_end name.

After the body, cs_p_match_store writes either the option slots or a
pattern, body and span triple. Discarding an arm isolates the name
map and prevents an enum triple from entering the retained list.
An option slot still changes. Step one closes with the retained count.
Tags 8 and 9 select the option and multi-arm forms respectively.

## Conditional chain handles

Call cs_p_if_then once per condition and body pair. Pass the
initialized prefix to cs_p_if_chain with the final else list ID
and four cells per arm. In order from innermost to outermost,
each row holds the condition ID, then list ID, otherwise list ID
and keyword token. Publish each non-root row as a singleton list
at the next ID after the previous tail. The last row is the root.
An empty chain, malformed triple, insufficient space or exhausted
handle range refuses the entire write.

## Discarded statements

Use cs_p_side_frame with ten words. In order they name the active
names, expression ranges, free calls, retired syntax, edits, option
edits, methods, recovered errors and hidden names, followed by the
binder counter. Provide no saved words on entry. The result selects
empty tables, disables canonical option edits and keeps the counter.
Use the child state and all ten saved words to return, including
after an error. Position and CST events stay live on both transitions.
The host supplies typed storage and exchanges only the slots selected
by K. cs_p_if_return restores the depth across an entire conditional
chain even when a nested callback fails.

## Token positions

Each token loan ends with EOF. cs_p_position returns the selected
token in status and the position after next in value. At or beyond
EOF it selects the sentinel and preserves the incoming position.
An empty token loan returns CS_NONE instead of a token. The
cs_p_lookahead index also saturates at EOF without adding one
to a potentially exhausted index. cs_p_word tests an identifier
in mode zero or punctuation in mode one. Mode two consumes matched
punctuation. Status one means a match, zero a miss, and CS_NONE
an invalid loan. Value holds the resulting cursor.

## Recovery entry points

cs_p_optional_pass detects the exact byte spelling anywhere in
the input. A hit enables the grammar pass. Only type positions
may contribute canonical edits. cs_p_recovery_result receives
the lexical refusal count, a candidate file handle or CS_NONE,
and the number of margins. Value selects the margin count for
the candidate. Status one requests refusal merging and removal
of the candidate even if its margins were just filled in.

For cs_p_attribute_boundary, pass the attribute name index, token
count and CS_NONE to find the start of the expression. Resume with
the position after the expression to select its final token. Use
the selected token's span so closing delimiters stay part of the
value. A truncated loan or invalid completion returns CS_NONE.

## Call argument protocol

Start cs_p_call_step with five zero words and the cursor after the
opening parenthesis. The words hold the published argument count,
deepest completed child, next cursor, last depth and the first key
token or CS_NONE. Pass CS_NONE as the child to request an argument.
Status 0 returns the UTF-8 key length, zero for an unnamed argument.
Parse the expression or arrow and submit its handle with the updated
cursor and depth. Status 0 on submission requests another iteration.

Status 26 ends the list. Status 25 rejects a colon and 8 reports
a missing closing parenthesis. The latter two return the diagnostic
length. On CS_NONE check the input and retry with sufficient key,
message and handle storage. The five words are unchanged on failure.
Ignore any handles beyond the published count, including a provisional
write made before a failed diagnostic.

## Numeric attributes

Pass the unary-negation flag, numeric-child flag, outer and inner
line and end columns, and the low and high words of the number to
cs_p_attr_fold. A result of one flips the sign bit and returns the
new end column. Zero leaves the expression intact. The adapter keeps
the minus token's other coordinates and records the folded occurrence.

For a numeric attribute, cs_p_attr_unit reads a single following token
row with its text loan. A nonzero byte count on success reports
syntax-unquoted-length. The result extends the span through the
adjacent identifier. A different line, gap or token kind leaves the
span alone. Retry CS_TEXT_FULL with more message space. CS_NONE
denotes an invalid loan.

## Literal lines

cs_p_literal_step reads an owner name and the token, text and
attribute loans. Pass head=CS_NONE to request the next value. On
status zero use the returned name token and state[0] as the start
of the expression. Status 27 ends the row. Submit the expression
handle, tag and six words giving the number's low and high bits,
line, column, end column and source ID. A successful submission
returns the new count of triples (key, handle, exclusive token end).

Status 28 is a malformed attribute, 30 a nonconstant expression and
31 a number followed by an unquoted unit. The value is the message
length. For 31 extend the number through state[1]. CS_NONE leaves
both state words unchanged. The caller can replace a short message
or row loan and repeat the step.

## Element attributes

cs_p_element_next takes mode 0 on the element's own line, 1 on
continued lines and 2 for a nonconsuming continuation probe. The
probe returns status one only for an ordinary or platform key. In
the parsing modes, status zero requests a positional expression,
one a named value, two a bare autofocus flag, three stops before
a delimiter and four rejects a positional continuation. State holds
the next token and key end column. The value is the number of bytes
in the spelling or diagnostic. CS_NONE leaves state untouched.

cs_p_element_name sees the original key, whether the expression is
a string or template, whether autofocus was bare and the ranges
of earlier canonical names. It returns a key or diagnostic. Bit
zero requests a margin range and bit one reports a duplicate.
Record margins before checking units. For a duplicate bare flag
use the following token's span. Otherwise use the key span.

## Import declarations

Call cs_p_import_line at the use token with after=CS_NONE. K
consumes ungrouped names, aliases, the path and the line ending.
Status 16 requests the grouped child at the opening brace. Resume
with the same start and the cursor immediately after the group.
The child owns its names. K supplies the path and keyword token IDs.

A successful declaration begins with the keyword, path and number
of pairs. Each pair holds a name token and an optional alias token.
CS_NONE means there is no alias. The three state words give the
new cursor, the result count or offending token, and the first name
token to enter in the source map. The last can be present even on
error. CS_NONE as the result status leaves state unchanged. Replace
short output loans and retry from the original position.

## Completing a declaration

After the typed child returns, give cs_p_decl_result its starting
and current token indices, failure and recovery flags, prior and child
refusal counts, and whether the file has no components yet and its
first component was refused. The result count includes all refusals
from the child and the current error. Status 0 continues, 23 stops
without a file and 24 closes the file. The state words are the next
cursor, number of hidden name pairs and first-component refusal bit.
Each pair contains keyword and name token indices. Retry CS_NONE
with more pair storage after checking the token and state loans.
Only the published count makes hidden names visible.

## Pending calls at file close

cs_p_call_plans receives the count of free calls, a flag for
components with external members, and the declared, hidden and
pending name loans. Free calls precede methods. Each row has a
name byte range, an in-block flag and a range of pending edit IDs.
The value returned on success is the number of selected edits.
Append that prefix to the existing order.

Plan 0 drops the pending call. Plan 1 keeps the original free-call
diagnostic. Plan 2 reports a method shadowed by a local declaration.
Plans 3 and 4 defer a free call and a method respectively. For
plans 2 and 4, cs_p_method_error returns the message length or
CS_NONE for insufficient space. Keep the original error spans.

## Top-level dispatch

cs_p_decl_head leaves the keyword for the typed child and selects
IDs 0 through 25 in declarations.lsrk. IDs 26 and 27 mean separator
and EOF. ID 28 asks the caller to isolate the next declaration in a
discard frame. The routes flag belongs to the current file, so an
isolated child starts with no routes. On a syntax error the result
value is the UTF-8 message length.

cs_p_timeline_row takes earlier timeline keyword indices in source
order. It returns the next token and the name token in two state
words. CS_NONE in the second word means no name was recorded. A
duplicate still records the name and consumes the terminator. On a
short message buffer, retry with more space and the original cursor.

## Function and action parameters

cs_p_signature_step takes the keyword index and the current cursor.
Use mode 0 for a function or 1 for an action. Pass completed parameter
pairs and space for one more. Each pair holds the name token and
the parameter slot for a typed argument, or CS_NONE for a bare one.
State holds the cursor and the owner's name token if available.
A short loan returns CS_NONE without committing state.

Status 32 requests a type and optional refinement. Status 33 adds a
bare action parameter. Advance the pair count only after the child
succeeds. Status 35 starts an action body. For 34 read a return type
and its refinement and resume with mode 2. Status 46 starts an
indented function body. For 47 read an expression and its line ending.
On a diagnostic, the result value gives the message length. The
duplicate points at the previous token. Other failures use the cursor.

## Plain blocks and diagnostics

cs_p_indent consumes only an indent and returns status one on a
match. A missing indent returns zero and the original position.
cs_p_required returns zero for a nonempty body and writes the
required-block diagnostic for an empty one. This parser has no
slashdash item rule. Its message includes the word "indented".

cs_p_spelling formats one eleven-word token row. cs_p_repeated
takes the line and column of the first declaration and the kind and
name of the repeated declaration. Both return the message size in
bytes or CS_NONE for a failed loan.

## Publishing declarations and files

cs_p_decl_conflict accepts kind 14, 19, 21 or 22. Lend the earlier
declaration names of that kind as ranges into text. Status 21 selects
the first conflicting row. For members, any earlier block conflicts.
Status zero returns the slot at which to publish. Launch selectors
remain with the steps owner.

Call cs_p_file_outcome after deferred calls and misplaced properties
have contributed their errors. Result zero publishes a clean raw file.
One requests normalization, which can return a refusal. Two retains
a partial file and three discards it. Keep the hidden declarations
and sorted errors on both partial paths.

## Joining signatures with type and refinement parsers

cs_p_typed_header borrows a fresh declaration arena and CsEx. Start
on the fn or action keyword. The token text must include the original
digits of list bounds as in decl/README.md. Parameter pairs hold name
tokens and private type row IDs. CS_NONE denotes a bare parameter.
Allocate one six-word rule per parameter and one more for a function
result. Tag zero is absent. Tag 18 requires a nonempty value and tag
19 holds a numeric range. The other words are the where token and
two low/high binary64 pairs. Only read the fields for the given tag.

On a body request, meta holds the parameter count and return type
row, or CS_NONE for an action. Type errors use the declaration arena
and message. Refinement errors use CsEx. Other diagnostics follow
cs_p_signature_message. Retry CS_EX_FULL from the original cursor
with fresh scratch. The two meta words remain untouched on failure.

## Importing expression effects

cs_p_expr_effects reads the initialized four-word records added by
one expression child. Pass its in-block bit and distinct map, pending
call and repair buffers. State stores their three published counts
in records. Append only the new child suffix. The child has already
advanced occurrence and retirement counters. Call counts publish later.

- Kinds 0 and 1 retain their occurrence ranges and typed hole tokens.
- Kind 5 becomes a kind 2 cursor binding.
- Kinds 2 and 4 append five-word pending calls. Keep the four
  expression words and the in-block bit. Retain the argument list
  handle and the closing cursor through resolution.
- Kind 3 saves the else token and two text range IDs in a repair
  triple. Resolve those ranges against the expression tree. The map
  gets the else token and two zero payloads.

Capacity failure returns CS_TOKEN_FULL and the record that did not
fit. CS_NONE rejects a bad record width, tag, block bit or published
count. Neither case publishes any output. Retry the entire suffix
using the original lengths.

## List maximum spellings

Use cs_p_decl_loan before cs_p_typed_header on ordinary lexer output.
Pass the original UTF-8 bytes, raw token rows, the initialized token
prefix ending at EOF and the initialized text prefix. Supply separate
row and byte buffers. Success returns the byte length for the new
token loan. Token indices, source spans, bits and raw IDs are unchanged.
Number text is the original decimal spelling, so 3.0 remains distinct
from 3. Decoded strings keep their lexical values. Discard both output
buffers on failure. Retry CS_TOKEN_FULL or CS_TEXT_FULL with more room.
CS_DECL_INPUT rejects a missing raw number or out-of-range spelling.

## Preparing expression calls for resolution

Once all successful expression suffixes have been imported,
cs_p_collect_calls consumes the complete initialized pending prefix
for one document generation. Give it the same valid token and text
loans, initialized list ranges and kinds, and a parser whose free
call and method counts are zero. Keep the token indices of expanded
expressions valid. The resolver can then borrow the original text
with its declared and hidden name ranges.

Loan five words per call plus one index per call for links. Each
link points back to the original pending row and its diagnostic
token. The output places free calls first and methods second,
retaining encounter order within each section. The two counts
publish together. A free call's last two words select edit triples
in a separate buffer. Each triple contains a token and a half-open
range in the replacement bytes. The success value is the byte
count. Pass the rows and original parser to cs_p_finish_calls.
Only apply the edits it selects.

Discard all four scratch outputs on error. Retry CS_TOKEN_FULL
with additional rows or CS_TEXT_FULL with additional replacement
bytes. CS_NONE rejects a busy parser or inconsistent pending rows.
An invalid closing cursor can yield CS_P_EXPECTED.

## Checking the installed calls

`check.sh` runs the audit. To repeat it, run `bash omissions.sh "$work"` from this directory after check.sh,
where work is the cursor scratch directory printed on its first line.
In a root run this is the first line of cursor.log. Keep the Cargo
target and checked workspace together. The audit uses the original
stock outputs and compiles fresh drivers against the generated
bindings. It does not write into the installed parser.

The audit finds every binding in the installed crate except the
lexer calls tested by the parent. It requires one target per name in
oracle/omissions/targets.txt. The match driver compares eleven
binary streams. The repair driver compares the printed attribute,
element and optional rewrites. The output driver also observes CST
addresses, leaf fields, geometry, binder names, hints, diagnostic
ordering and edits. It appends identical observations to copies of
the original and installed parsers.

Controls must agree before the audit runs one binary at a time
with the selected call returning its default value. A changed result
or a Rust panic counts only after observing the selected binding.
A timeout or a missing call fails the audit.

## Generated trees

The cursor check compares one million seeded sources against the
unchanged Rust crate. For every input it compares the lossless
leaves, all node fields including addresses, query results at a
sampled byte offset, edit geometry and the Debug representation of
the partial parse. The generation includes stray closers, lone
controls, interrupted strings, slashdash, nested view elements,
truncated declarations, properties, overloaded names and invalid
numbers. The first difference prints its case index, source, offset,
source identity and the two differing output windows. The parser
still delegates several productions and normalization to Rust.

## Occurrences and names on the parser session

During the installed run, cs_p_store_extent either writes the next
one-based ID or extends the range for an existing occurrence. The
parser lends a spare row and publishes the returned count. Closing
an interpolation calls cs_p_extent_close with its saved count even
on refusal. cs_p_span_map takes the ten-word span pairs for a file
and an optional five-word key. An empty key returns the first key
and last value ordinals in coordinate order. The populated key
returns zero or one value ordinal. IDs remain local to the same
source. The Rust adapter packs transport words and returns the
selected spans to grammar consumers still using Rust collections.
