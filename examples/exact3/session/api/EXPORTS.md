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
