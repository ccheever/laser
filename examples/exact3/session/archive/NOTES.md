## For the lead

All three published interfaces are in use. The outstanding API work
is a session/api projection of Requested from two paged channels with
u64 offsets, and an engine/api loan of CapabilityInfo keyed by the same
slot and generation. get_ram must lend the resulting Abandoned after
the store mutex is unlocked until the next exclusive write to the slot.
The current Rust interface uses a OnceLock per slot for that conversion.
No new archive record is needed.

Include windows.lsrk after decode.lsrk in the archive join and
ses_archive_window in the adapter binding list. It accepts a byte
window, an absolute u64 offset, a final flag and the remaining row
loan. Success gives initialized row words and used[0] input bytes.
Advance both, preserving the partial line. Retry -3 with more bytes
and -1 with more decoder scratch. Reject -2. Accumulate all rows
before acknowledging the read. A single record and the full five-word
metadata table must each fit one u32 loan.

Please stage shared/{source_path,spill_handle,borrows,abandoned}.lsrk
beside types.lsrk in the isolated group runner. The group also accepts
SES_SHARED pointing at that directory. With a symlinked base it can
find the same checkout after verifying the types file byte for byte.
The production combined.py join of checks, archive and sources builds
for native and Wasm with the published imports.

For suite.py's large Wasm test stack, either replay archive separately
or inline shared/abandoned.lsrk once in the test root. Remove its
types import, retain SesAbandoned in the root types import, remove the
abandoned.lsrk import and make ses_pages_* private in that image.
The compiler rejects --wasm-ld-arg with cross-module arena loans.
See repro/paged_stack.lsrk and oracle/assembly.py. Reacquire the
JavaScript memory view after each test because arena growth can
detach the previous buffer. A scratch trial with that assembly
passed all 663 cases from checks, archive and sources. The production
build needs no linker flag.

## Resident protocol

SesCapability.kind is 0 for OneShot, 1 for Subscription, 2 for Durable
Idempotent and 3 for Durable Unknown, as in the model port. The byte
in the holder key is this ordinal plus one. Neither ticket nor generation
uses a sentinel. Carry the presence of the optional generation separately.

Archive uses sources.order with Studio's unchanged private member table
first. Keep that table once in a join. The seven base files match snapshot 007.
Standalone replay uses base.order and sources.order after the five
session providers in oracle/assembly.py.

For the archive with retained values use ses_archive_begin on an empty
u64 loan, grow it to the returned word count and retry until zero. The
session and epoch identify one resident. Its second u64 loan is the pool
and starts empty. Both loans must preserve the previous contents when
they grow. Call ses_archive_retain with a typed positional projection
including a present Requested, sequence placeholder and valid UTF-8.
The trusted projection supplies the complete schema in declaration
order. A nonzero result identifies the assigned RAM slot. On zero,
need[0] and need[1] are the two loan sizes requested in words. Grow each
nonzero request and retry. Two zeros mean an invalid call. The resident
must check representability before growing either loan.

The adapter measures the typed value with u64 counters before making
a loan. Pass word and byte counts to ses_archive_route. Route zero uses
the ordinary retain protocol through ses_archive_receive. For either
nonzero route, lend only the capability, presence flag and sequence
to ses_archive_receive. For every route, call ses_archive_assign with
the returned slot and its SesArchiveBorrow on the original lock. Keep the generation
returned by K with each loan. Resolve RAM through ses_archive_access
before projection, discard a replaced projection and retire the last
generation through ses_archive_unpublish on close.

For 0xfffffffe (pool overflow) and 0xffffffff (wide channel), call
ses_archive_plan with the real lengths. Supply one backing page per
one-based ID. Transcribe the channels through ses_archive_page using
logical u64 offsets. Keep the previous loan alive until the displaced
spill completes. For pool overflow, project the previous pages with
the sequence from the displaced SesAbandoned. For the wide route,
ses_archive_compact writes an absent Requested and the same sequence
from the first word page. The K encoder checks the budget.

An ordinary pending ID in ses_archive_view identifies a displaced chain.
Call ses_archive_extent with slot zero. The high 32 bits give the word
count and the low 32 bits give the UTF-8 byte count. ses_archive_project
fills those output loans and applies the spill sequence. Encode and
start ses_archive_spill before another retain. Poll and acknowledge
actions until op 0. Return 99 rejects misuse. Do not retain views across
a suspension. The pending host request carries the identity to echo.
The next admitted write can recycle the former spill chain.

For why, start ses_archive_find with an explicit generation presence
bit. Drive any reads to completion. The result tag uses the parent
enum convention. A found result uses a one-based RAM slot or zero for
a validated disk span identified by segment, byte offset and count.
An expired result uses 1 for uncertain and 0 for exact. Query
ses_archive_has_reference only after a successful qualified find cycle.
Bind the Unix path bytes and descriptor token with ses_archive_bind
after OPEN_DIR. Validate with ses_archive_directory_token on file
open, unlink and cleanup. Keep the token through END and let DROP_DIR
(op 15) consume it. Close drains one outstanding operation, removes
the two files, removes the directory and releases its descriptor. Release all storage on end.

The lower-level ses_archive_new and ses_archive_put calls remain
available for a caller with a separate indexed payload pool. Use one
storage mode for the lifetime of a store. Both use the same insertion
order, retirement filters, file protocol and lookup rules. An entry's
sequence does not set the local spill clock. Replacing a row invalidates
the published lookup. In the retained form, project a found RAM slot
using ses_archive_extent and ses_archive_project as above.

The runtime binding list and captured stock and integrated failure output
are in evidence.json. The closest dependent used here is
exact-session-host-engine. The integration harness stages a private
archive-ffi crate in scratch to keep unsafe code outside exact-session.
