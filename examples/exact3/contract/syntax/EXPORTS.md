# Contract syntax exports

Import the following stable interfaces from the named file in
[shared](shared/). Each parser entry owns a separate session. Do
not share a live token loan or document IDs between files.

## session.lsrk

* CsParseSession holds nine u32 fields in order. The source_id
  identifies the file. tokens is the original token count including
  EOF. pos is a token index. phase identifies the request or result.
  lexical counts lexer errors. file is a document handle or
  0xffffffff. margins and edits count the requested rows. failed is
  zero or one.
* cs_session_open(mode, source_id, tokens, start, lexical) creates
  the session. Modes 0 through 4 select initialization, normalized
  file, raw file, canonical option collection and attribute value.
* cs_session_request(s) reads the pending grammar tag, or zero when
  there is no request. Supply only phases created by this module.
* cs_session_resume(edit s, request, pos, file, margins, edits, failed)
  accepts a child reply once. A false return leaves the session
  unchanged. The last argument is a bool. The other arguments are
  u32. An attribute reply gives the first unread token.
* cs_session_write(s, edit dst) and cs_session_read(src) translate
  the nine-word scratch loan. Lend at least nine words.

Phase 6 merges lexical refusals and withholds the root, retaining
applicable edits. Phase 7 applies nonempty canonical edits. Phase 8
returns the file or partial result. Phase 9 preserves the source.
Phase 10 returns the last attribute token and phase 11 reports an
attribute failure. Completed sessions never issue a second request.
Drop the session after consuming the answer. Cancel by discarding
its unpublished handles.

Run shared/check.sh with the same compiler and scratch variables
as the root check. It tests a real sibling import, native parity
and a freestanding WebAssembly export.
