# Joining chunks

Use the group order file. Stage types.lsrk and the unmodified base 006
codec, digest and text files as siblings. imports.lsrk declares the shared
imports for the production unit. All public functions use the web_ prefix. Span arguments at
the ABI are pairs of u32 words (start, count) over a single byte store.
The policy builders expect script rows first, then style rows for v2, then
the origins. Counts are row counts. The flags take 0 or 1. Negative return
codes -1, -2 and -3 follow PLAN, -4 means InvalidDigest and -5 means
InvalidFrameOrigin. The ratchet signature and error layout are in
chunk_api.lsrk. No shared type change requested.

Add chunk_documents after chunk_policy. web_inline_scripts returns a count
of WebSpan pairs. web_policies input rows contain filename span, HTML span,
map presence flag, relative start and end, and digest span. Output triples
give the document index and policy span. On error read info[0] for the
document and pass info[1..3] with the status and filename to web_chunks_message.

Join chunk_js and chunk_closure after chunk_documents. The closure group
is experimental. Its parser covers a fragment of ECMAScript. Keep the
reference parser in production until scope and diagnostic parity can be
demonstrated. The K closure functions never call it.

* web_session_names returns sorted comma-separated names, a vertical bar,
  then the written subset, also sorted.
* web_missing_session_helpers takes a module prefix and required spans in
  the same store. The result is a sorted comma-separated list.
* web_close_templates takes a session span followed by module source spans
  in template-key order. The keys remain with the caller. On success
  ends[0] counts analyses, subsequent words give exclusive module ends and
  the remaining bytes hold the context. On -11 the first two words instead
  identify the offending name. Pass it to web_chunks_closure_message.
  Other domain failures are -9 for no session function and -10 for a
  context declaration. -12 is an unsupported or malformed module.

Map offsets are independent prefix-end and suffix-start positions. Their
ranges can overlap. A row flag of 3 denotes an absent file and returns
-13 only if reached. For that result and an out-of-range slice the
adapter reproduces the reference panic class. Earlier errors take priority.

## For the lead

Shared types and ordering are unchanged. The closure module needs an
ECMAScript parser and scope graph with Oxc-compatible diagnostics.

At 74a884c05 the lead's pair build verifies all 13 public chunk functions
and 10 embed functions in the native archive and Wasm exports. The build
with embed, chunks, sanitize, facts, images, draw and edits also passes
unchanged. See [the recorded builds](oracle/joined.json).

The 34-group assembly still stops at duplicate dg_boundary. The records
group order now includes linked/private.lsrk and the lead's record_helpers
also includes the definition in records/vendor/diag/record.lsrk. Omitting
records stops at duplicate num_byte in modes/vendor/modes_join.lsrk and
styles/support/printer.lsrk. Please coordinate the two shared definitions
with these owners.

## Earlier assembly at 49a000de2

At the integration merge, the lead's build with embed and chunks passed
for native and Wasm. The full assembly stopped at conflicting json.lsrk
vendors including records/vendor/op and records/vendor/base. Omitting
records stopped in sanitize/vendor/contract/url.lsrk with missing
CtUrlRefusal from shared.lsrk. The newer join passes with sanitize.

The follow-up at 49a000de2 also tried the eight groups left after
excluding records and sanitize. The join reported "K line 5487: mixed
indentation" at the first field of WebEditsShift in edits/paint_ranges.lsrk.
A scratch-only conversion to two spaces exposed 12 Lean cutpoint failures
in draw, including web_draw_difference and web_layout_from_contract.
Both groups pass the new seven-group build.

From web, oracle/join.py build with the ordered list
`["embed","chunks","facts","images","styles","modes"]` passed unchanged
on native64 and wasm32. Each target had 1,798 approved and 1,040 residual
sites. The embed runner made 189 Wasm calls. This supplemental assembly
used the lead's harness and does not change the default two-group check.
