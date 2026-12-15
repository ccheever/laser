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
of WebSpan pairs. On short output it returns -1 and writes the required
pair count to spans[0] if supplied. web_policies input rows contain
filename span, HTML span,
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

The previous vendor collision reports are historical. The current attempt
to assemble all 41 groups with top-level K files stops on NumWidth in
edits/vendor/num/records.lsrk and modes/vendor/modes_join.lsrk. The
same conflict remains with records omitted. The web lead can resolve
the duplicate number declarations in the shared assembly. Chunks makes
no change to either owner.

[The current builds](oracle/joined.json) link every chunk export with
embed on native64 and wasm32. The wider release assembly adds sanitize,
facts, images, draw and edits. It also exposes the 13 chunk exports and
passes 189 embed Wasm calls.
