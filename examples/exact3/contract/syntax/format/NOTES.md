## For the lead

No shared record changes requested. Join sources.txt in the listed order
after the lexer and tree groups. Production functions use the shared
postorder store and accept successful parser results. They do not import
grammar internals. The standalone check adds cursor/cst_build.lsrk to the
test and ABI join to build hints from the parser event stream.

## Driving a formatter request

Begin with cs_format, cs_format_checked, cs_format_scoped or
cs_format_slate. Retain the full u32 reply for cs_fmt_resume. On a
dependency error discard the generation and pass the original error
through. Otherwise resume with true, except for the three comparisons,
which take their actual boolean answer. The low byte selects an operation.

| Op | Host reply or operation |
| --- | --- |
| 0 | Publish the staged bytes |
| 1, 13 | Caller checks original or staged bytes |
| 2, 11 | Raw partial parse of original or staged bytes |
| 3 | cs_fmt_tokens followed by cs_fmt_blocks |
| 4 | Parser optional type edits on the converted text |
| 5, 9 | Parse input or result tokens with normalization selected by bit 1024 |
| 6 | Caller checks the File |
| 7 | cs_fmt_layout with the File, raw and cooked tokens and CST |
| 8 | Lex result and call cs_fmt_same_tokens |
| 10, 12 | cs_semantic_eq on parsed or raw roots in one document |
| 20–22 | cs_fmt_diagnostic supplies a NUL-separated id and message at 1,1 |

## Loans

All slices are disjoint from writable scratch. Size ts for eight u32
words per token including EOF plus eight sentinel words. Size ls for
seven per physical line. Give work at least the length of the row word
slice, ends one per row and head one per edge. The tree and CST must be
validated loans for these source bytes. The layout result is the byte
length, or CS_NONE for refusal. A failed attempt can dirty scratch.
Never publish the destination of a refused attempt.

For migration, a zero-length marks loan disables logging on each rewrite
pass. Otherwise supply space for every (output, input) pair including
the terminal boundary. CsResult.status is the pair count, value the byte
count. CS_NONE in status means no output. Retry with larger loans. Keep
both slices truncated to twice their pair counts. cs_fmt_authored_errors
receives original, intermediate and final bytes plus the two marks loans
and edits five words per error in place. cs_fmt_restore projects one pass.
Keep messages, IDs and ordering alongside the spans. Preserve source_id.
