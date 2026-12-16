# Session API shared K interfaces

Names and field order in the published records are stable. Vendor the
listed files unchanged. The relative paths below start in session/api.
Concatenate dependencies once in the stated order, stripping module
imports in the temporary join as in oracle/replay.py. No Rust inputs
are needed. The consumers in shared/tests show the calling conventions.

## Requested and ProvenanceExpired

Use vendor/studio/board.lsrk, vendor/session/archive/schema.lsrk and
shared/requested.lsrk. The archive already joins the first two as its
Studio table and schema.lsrk. The projection uses that same table
for nested enums and lists, including Studio scenarios.

* SaProjection starts with sa_projection(words, bytes), the u64 totals
  for both channels of a complete archive entry. The word tape starts
  with CapabilityInfo, then the presence tag, Requested and the sequence.
  A tombstone has no projection. Supply the immutable UTF-8 byte stream
  from that same tape. Use sa_expired for a separate SaExpired answer.
  Its generation presence flag is independent of generation zero.
* Give sa_project_page the next contiguous word loan and its absolute
  first offset, starting at zero. Retain the same 72-word scratch slice
  across calls. Result 1 asks for more at p.word, 2 publishes p.row and
  p.sequence, 0 rejects the tape. Start a new reader after a rejection.
  Word values, counts and both logical positions remain u64. The reader
  checks extents and variant tags. The archive supplies typed strings,
  which can cross page boundaries within a UTF-8 code point.
* SaRequested has ticket, issued citation, handler extent and variant,
  optional source (Rust from), settlement presence, how, by citation
  and because. SaCitation carries turn, checkpoint, the entire input
  and its tag. Tags are the zero-based archive discriminants. Check
  has_from and settled before using their fields. SaExtent records
  word/words and start/bytes as two independent half-open ranges.
  Use sa_extent_words or sa_extent_read to copy the next window of
  a nested value into a short output. Pass done relative to that field
  and first relative to the channel. Advance done by the returned
  count. Zero indicates no progress, including at the end.
* Keep one sa_request_slot() per RAM slot. On an exclusive write,
  sa_request_install publishes a finished projection and a nonzero
  backing ID, advancing only this slot's version. Save that version.
  sa_request_find returns the backing ID and copies the typed projection
  on a match, or returns zero without writing. Keep the corresponding
  pages alive unchanged until the next successful exclusive install
  or sa_request_retire at the same version. A failed operation leaves
  the old view live. Retired and exhausted versions never wrap or revive.
  No page address or caller reference is retained by K.

## Joining the other four interfaces

Use the paths in order followed by shared/order, once per compilation
unit. A line with names keeps just those complete K declarations, in
that order, without foreign export annotations. This avoids the unrelated
TOML and CLI dependencies of the full diagnostic and web modules.
Run `python3 -B oracle/shared.py emit` in session/api to produce this
K source on stdout, or use `./check.sh shared` to verify it. A consumer
that already includes a peer should reuse those declarations once.
For just messages and waits stop after shared/until.lsrk and omit
the two archive lines. For Wasm keep the functions that take an Arena
inside the K entry point. The replay removes their pub modifiers in
the temporary Wasm join. Native and Pilot use the published visibility.

## WorkHandle, OpenVerdict, Reply, Op, Answer and Refused

Vendor shared/messages.lsrk with the dependencies above. The published
wire schema in schema.lsrk and handles.lsrk is unchanged.

* Keep one sa_store_new() and one fresh Arena[u8] per resident slot.
  sa_store checks and copies the typed value. Give it separate scratch
  loans for tape, diagnostic nodes, text and destination. The source and
  scratch can be dropped on return. A positive length publishes the
  prefix and increments version. A failed operation preserves that
  prefix and version. No version wraps. Grow destination on -1 and
  scratch on -3. Invalid input returns -2. An exhausted slot returns -4.
  A result needs at least one tape word per source byte of the Value.
  Diagnostic scratch is reusable across findings. Memory is limited by
  available storage and u32 slice indices. No small fixed record limit
  is imposed by the store.
* sa_lend(slot, kind, version) returns a SaValue at the requested version,
  or an absent span on a mismatch. Check sa_present before projection.
  All spans are half-open offsets into that slot's pool.as_slice().
  A JSON null has a nonempty span. Reacquire the slice after an edit.
  Discard every child view on a successful replacement. No pointers are
  retained. To borrow a payload use s.take(v.stop).tail(v.first).
  sa_decode_text unquotes a string into caller storage, including escapes.
* Use sa_variant for Op, Answer and Result. The name is a quoted tag.
  sa_case_is compares it with an unquoted UTF-8 name. Unit variants
  have no payload. sa_pick reads an object field. sa_items_begin and
  sa_items_next walk an array until sa_present is false. sa_work_handle
  returns u64 timings and the optional verdict. sa_open_verdict exposes
  result, text and every finding, including nested consequences.
  Foreign engine bodies remain complete wire values for the engine's
  decoder. The API does not validate engine-specific invariants.

| Wire kind | Projection |
|---|---|
| 10 Request | sa_request with seq and op |
| 11 Op, 36 Result, 37 Answer | sa_variant with name and payload |
| 33 Code | sa_code in Rust order 0 through 8, u32 max for unknown |
| 35 Reply | sa_reply with seq, checkpoint, ok and either answer or refused |
| 38 Refused | sa_read_refused with code and message |
| 40 WorkHandle | sa_work_handle |
| 41 OpenVerdict | sa_open_verdict |

## Until

Vendor shared/until.lsrk after shared/messages.lsrk. Start with a
dedicated store, arena and sa_wait_new(). Pass an Until value to
sa_suspend, including a borrowed wait.until payload from a Request.
Success stores the wire prefix and the exact binary plan in the arena.
The return value counts only the wire prefix. The checked plan comes
from the compiler. This interface checks the transport types, including
the u8 range and the StateRead paths and schema.

Keep SaWait by value and call sa_resume with its original slot, the
full pool slice, held schema bytes and decoding scratch. Return 1
authorizes a loan. Zero signals schema mismatch, -1 short scratch,
-4 stale or retired. host_problem(schema: true) supplies the host
message. A failed suspension preserves the prior version. End the loan
with sa_finish_wait or a successful replacement.

| SaWait tag | Fields |
|---|---|
| 0 state | expression and schema strings, ordered names and paths arrays, plan as raw bytes at [plan.first, plan.stop) even if empty |
| 1 presented | has_number and optional revision in number |
| 2 shows | test_id and text |
| 3 settled | ticket in number |

## Request and Reply transport, Code and answer diagnostics

Vendor shared/messages.lsrk, frame.lsrk and the dependencies above.
Use sa_fill to consume up to the first LF. Its low word is the count,
and the high word selects more input (0), complete (1), over 16 MiB
(2), retry (3), error (4) or grow destination (5). Advance only on
0 or 1. Pass the complete line to sa_receive_one with kind 10 or 35.
The final LF is optional and counts toward the limit. Empty input
returns 0 at EOF. Oversize returns -5. Other results match sa_store.
sa_send_one checks the version and emits exactly one LF with no receive
limit. Drive sa_write from zero for partial writes, retries and flush.
The high word selects write, flush, done, error or write-zero (0 to 4).
The host performs stream calls. For each answer diagnostic pass its
SaValue to sa_render_diagnostic with reusable u64 nodes, text and output
loans. Include vendor/diag/data.lsrk and vendor/diag/ingest.lsrk as
specified by shared/order. Growth codes are -3 for scratch and -1 for
output. Malformed diagnostics return -2.

## BuildRecord lookup and build_record::why

Vendor shared/build_why.lsrk and the web/records sources in shared/order.
The caller resolves the revision, canonical paths and directory metadata,
and reads the sidecar named by web_records_sidecar. web_records_io formats
missing or unreadable receipt errors. Pass the receipt, revision, app,
target and metadata to web_build_record_why with two status words. App
mode 0 skips the optional comparison, 1 supplies a resolved app and 2
reports failed resolution. Check the returned byte count before status.
Status 5 supplies an error message for web_records_build_refusal. Status
0 supplies the BuildRecord for sa_build_why. That function returns the
typed Why::Build JSON. Project it with sa_build_record, render it with
sa_render kind 6 and pass the subject, Why and display bytes to
sa_build_outcome for the CLI data object. Keep the display bytes as
the outcome text. The tests in shared/tests/build_why.lsrk exercise the
complete success and refusal paths without file access.
