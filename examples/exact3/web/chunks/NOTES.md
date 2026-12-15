# Joining chunks

Join vendor/base (codec, digest, text from 006), web/types, chunk_api and
chunk_policy in that order. Normalize indentation to two spaces in the
scratch join. All public functions use the web_ prefix. Span arguments at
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

## For the lead

No change to the shared type file. The broader JavaScript dependency
needs an ECMAScript parser and scope graph with Oxc-compatible diagnostics.
