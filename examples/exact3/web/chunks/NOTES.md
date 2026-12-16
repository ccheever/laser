# Joining chunks

Use the group order file. Stage types.lsrk and the unmodified base 007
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
* After -12, web_chunks_block_error takes the original source and an
  output buffer. For unclosed blocks in the fragment it returns the
  diagnostic length. It returns -12 for unsupported syntax errors,
  -2 for invalid UTF-8, -1 for short output and 0 for successful lexing.
  The latter says nothing about grammatical validity.

Map offsets are independent prefix-end and suffix-start positions. Their
ranges can overlap. A row flag of 3 denotes an absent file and returns
-13 only if reached. For that result and an out-of-range slice the
adapter reproduces the reference panic class. Earlier errors take priority.


Join unicode, chunk_diagnostic and chunk_semantic after chunk_closure.
The new web_chunks_resolve entry takes the Oxc query rows documented
in chunk_semantic.lsrk and oracle/adapter/oxc.rs. It owns the decisions
and rendering for the integrated public API. The standalone fragment
above remains separately tested.

The order file includes the unchanged base digest body once before
chunk_stream so K can reuse its SHA-256 block functions. Remove the
corresponding import in the flat unit. The four additional exports use
u64 offsets over u32 windows. A zeroed state holds eight u32 words for
hashing, fourteen u64 words for HTML or six u64 words for headers.
After each call the host lends the requested bytes again. Header origin
slots are zeroed u64 row IDs plus one, with capacity above the row count.
An empty slot slice selects linear lookup. See chunk_stream.lsrk for the
request codes and oracle/adapter/policy.rs for the calling convention.

## For the lead

At integration aa4e82d684 the embed pair and seven-group build pass.
Assembly of all 42 groups reports ten conflicts. The first is rtQuoted
in bindings/vendor/engine/core-eval/vendor/route/codec.lsrk and
routing/vendor/route/routing_route.lsrk. See oracle/joined.json.

Please remove web/src/chunk_closure.rs from the diagnostic seam in
SEAMS.tsv and NEEDS.md. Lines 8–18 use oxc_parser, oxc_semantic and
the Debug representation of oxc_diagnostics::OxcDiagnostic. There is
no exact_diag::Diagnostic, Diagnostic::new or diagnostic::refusal call.
The shared directory has no diagnostic module. The dg_new, dg_set,
dg_append, dg_render and dg_range helpers in ../../diag are private and
use a different object, coordinates and output format. Importing those
would not supply the error that the Rust API returns.

Keep the row on js-ast. The missing producer takes an ECMAScript module
in UTF-8 and returns Oxc 0.158.0 facts in traversal order. It needs the
first parser diagnostic with message, ordered labels (optional label,
byte start and end, primary), help, note, severity, code scope, code
number and URL. On valid input it needs function scope IDs in node order,
bindings by scope with resolved write flags, every declared symbol and
root unresolved references with decoded name, original byte offset, write
flag, parent kind and object shorthand flag. The consumer can use
web_chunks_resolve's six-word rows directly. No Exact3 diagnostic
record extension would remove that dependency.
