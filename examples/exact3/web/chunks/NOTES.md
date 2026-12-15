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
