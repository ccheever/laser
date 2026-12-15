# Joining images

Use the production files in [order](order) as one module. The only shared
web imports are WebImgPolicy, WebRequest and WebCompletion. Copy the seven
base 006 modules unchanged. No production input comes from the Rust tree.

## For the lead

No change to the shared records requested. The scalar and slice boundaries
are available to nodes and output. The parent still needs to supply frozen
plan, lowering and per-build table views to replace the integration adapter.

- web_img_dims_decode(s) packs width above height in u64, zero for absent
  geometry and all bits set for a Rust Unicode boundary panic. Check the
  sentinel before using geometry. web_img_dims_binding takes triples of
  kind, ID and literal predicate and returns a one-based binding. Lower
  that expression in the parent and look up web_images_name(source).
  web_img_dims_write modes 0, 1 and 2 write CSS, HTML and JS respectively.
- web_media_read(tags) returns a video capability bit for facts and census.
  web_media_next takes binding triples and a zero-based start, returning a
  one-based binding or zero. Pass lowered values to web_media_literal.
  A -3 here means dynamic. Admit literal URLs at the sibling props boundary
  and send web_assets_url_for bytes to web_media_quote. web_media_row
  consumes ordered triples of ID, byte length and literal flag plus text.
  Hook modes 0, 1 and 2 are adopt, row and retire.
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
- web_assets_dims and web_assets_urls consume five-word rows of name,
  published path, geometry state, width and height in key order. State
  0 is unknown, 1 decoded without dimensions, 2 present. Output is a count
  of triples or pairs. Output supplies the new path handle and staged
  stamp to web_assets_install after a successful stat. Before hard linking
  check web_assets_reuse against a fresh non-following stat.
