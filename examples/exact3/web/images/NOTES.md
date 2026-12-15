# Joining images

Use the production files in [order](order) as one module. The only shared
web imports are WebImgPolicy, WebRequest and WebCompletion. Copy the eight
base 006 modules unchanged. No production input comes from the Rust tree.

## For the lead

No change to the shared records requested. Read the full order file,
including index before assets, then flow, walk and cache. Build the
separate plan library using oracle/check.py plan_source to keep the
plan reader and validator in one proof unit. The vendored values_text
is the upstream plan/values/text module with a collision-free filename.
The helper contains base text and digest. The Rust integration calls
oracle/integration.py shared_modules to omit their duplicate object files
from a scratch copy of the image archive. Keep one definition of each
public symbol regardless of the order in which the caller links crates.
The helper library also joins the Contract hint validator for the linked
tests. The parent can use its existing Contract binding.

The scalar and slice boundaries
are available to nodes and output. The parent still needs to supply frozen
plan, lowering and per-build table views to replace the integration adapter.

- web_img_dims_decode(s) packs width above height in u64, zero for absent
  geometry and all bits set for a Rust Unicode boundary panic. Check the
  sentinel before using geometry. web_img_dims_binding takes triples of
  kind, ID and literal predicate and returns a one-based binding. Lower
  that expression in the parent and look up web_images_name(source).
  web_img_dims_write modes 0, 1 and 2 write CSS, HTML and JS respectively.
- For files beyond the u32 slice limit pass a 1 MiB window to
  web_img_dims_window with first and more flags. On a result from 1
  through u32::MAX advance by that many bytes and resubmit. Otherwise
  interpret the result as for web_img_dims_decode. Only JPEG continues.
- For large assets use web_assets_chunk with an aligned u64 byte offset,
  eight persistent words, complete 64-byte blocks before the last call
  and space for 64 hex bytes on the last call. Start at offset zero.
  Pass the digest and decoded geometry to web_assets_finish. See the
  linked collector for the exact retention and status protocol.
- web_media_read(tags) returns a video capability bit for facts and census.
  web_media_next takes binding triples and a zero-based start, returning a
  one-based binding or zero. Pass lowered values to web_media_literal.
  A -3 here means dynamic. Admit literal URLs at the sibling props boundary
  and send web_assets_url_for bytes to web_media_quote. web_media_row
  consumes ordered triples of ID, byte length and literal flag plus text.
  Hook modes 0, 1 and 2 are adopt, row and retire.
- web_assets_resource takes one complete plan value, resource ID, next
  row index and text offset. Pass disjoint slices of unused rows and text.
  On success the high word is the row count and the low word the byte
  count. Append both together. -1 means capacity, -2 malformed value,
  -3 reserved row zero. Row 14 links a field to its parent. Row 13
  carries a string and its path. Process initial then placeholder.
- web_assets_walk takes immutable 32-byte plan records, a UTF-8 pool and
  direct=false. See oracle/adapter/plan.rs for the wire format. Decode a
  sequence of little-endian u32 lengths and bytes. Append those results
  after the static sources and before font faces. web_assets_collect takes
  UTF-8 and exclusive end offsets and produces offset/size pairs in authored
  order. Its return value is the number of pairs.
- web_assets_begin and web_assets_advance operate on a fresh twelve-word
  job with a nonzero attempt epoch and one-based source handle. Words 0–5
  carry serial, epoch, operation, handle, reason and byte count. Preserve
  words 6–11 as the first stamp. Dispatch operations 1–4 to resolve, stat,
  read and restat. On status 0 use operation 5 for reuse or 6 for fresh
  bytes. Commit once into the draft counters and retire the job. Call
  web_assets_inspect on fresh bytes. It writes digest then published path,
  with two output words for geometry and retention of an installed copy.
  On cancellation or refusal discard the draft. No borrowed slice survives
  a call. The publication owner keeps the accepted tables and path handles.
- web_assets_index takes the pool and accepted pairs, returning sorted
  triples of offset, size and one-based source slot. Keep payloads in that
  order. web_assets_lookup returns a one-based position, zero on a miss,
  or a negative refusal. Discard failed drafts without replacing the
  session's old index.
- web_assets_dims and web_assets_urls consume five-word rows of name,
  published path, geometry state, width and height in key order. State
  0 is unknown, 1 decoded without dimensions, 2 present. Output is a count
  of triples or pairs. Output supplies the new path handle and staged
  stamp to web_assets_install after a successful stat. Use a zeroed six-word job with
  web_assets_link, a nonzero epoch and a handle for the installed copy
  (zero if absent). Its words carry serial, epoch, operation, handle,
  reason and byte count. On status 3, dispatch operation 1 to stat without
  following links or 2 to hard-link. Return the serial, epoch and handle
  unchanged. Status 0 commits, 1 needs more message space, 2 rejects a
  malformed or stale reply, 4 cancels and 5 refuses. Reasons 1 and 2
  supply a K diagnostic. Reason 3 propagates the host error.

## Join checks

At 74a884c05 I ran the lead's oracle/join.py build in scratch with
embed, chunks, sanitize, facts, images, styles and draw. All 36 main
image exports survived on native and Wasm. The full 40-group assembly
and the same assembly excluding images both stopped at the first
duplicate below. Removing records and then modes from the earlier
joined.json list exposed two further collisions.

    records/linked/private.lsrk: duplicate dg_boundary also defined in records/vendor/diag/record.lsrk
    modes/vendor/modes_join.lsrk: duplicate num_byte also defined in styles/support/printer.lsrk
    edits/vendor/num/records.lsrk: duplicate NumDecimal also defined in styles/support/printer.lsrk

At 0b618a2e6 with 91ed8193 and the appended shared records, the same
seven-group build again exposed all 36 image functions. Native and
Wasm each reported 4,713 approved and 2,340 residual sites for the
combined graph. The 42-group assembly and the 41-group control without
images both stopped before compilation with this diagnostic.

    edits/vendor/num/records.lsrk: duplicate NumWidth also defined in modes/vendor/modes_join.lsrk

The lead subsequently reported a successful 39-group assembly including
images, with styles, windows and modules held. See ../LEAD-NOTES.md
and ../oracle/held.tsv. That result predates the new window exports.

At b6a8643bd7 the 42-group assembly has 34 conflicts. Selecting the
39 groups in the lead's current script still brings styles back through
css/attributes.lsrk importing escape.lsrk for web_styles_html_css.
The reduced selection has nine conflicts. The controls excluding
images report the same counts and first diagnostics.

    edits/vendor/motion/linked.lsrk: motion_word_is_number differs from styles/support/printer.lsrk
    styles/support/printer.lsrk: motion_easing_validate differs from edits/vendor/motion/linked.lsrk

With the updated image group and compiler 335a4d45, I also ran the
lead's join.build on embed, chunks, sanitize, facts, images, styles and
draw in scratch. Native and Wasm each had 5,085 approved and 2,571
residual sites. Both exposed all 38 image functions. The 679,161-byte
Wasm module passed 189 embed calls.

## Malformed SVG progress

K returns where Rust does not terminate on an SVG header with `>` at
an attribute-name position. A malformed quote can admit this byte into
the opening tag body. The Rust scanner then repeatedly reads the same
byte. K advances and returns 2 by 3 for `<svg x="1" a">" width="2" height="3">`
and no dimensions for `<svg b'c width=5>' height=3>`. The two
[progress vectors](oracle/svg-progress.tsv) run in all three K arms.
Each Rust input runs in its own process with a two-second timeout after
startup. These two cases are excluded from equality counts.
