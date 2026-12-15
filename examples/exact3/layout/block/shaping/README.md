# Shaping and retained paragraphs

Run `./check.sh` with the parent crate's environment. `./check.sh replay`
uses the compressed reference records on all three K test builds.
`./check.sh mutate` performs a Wasm comparison against those same
records. The full gate records again and checks the fixture before
building the combined native adapter.

| Rust operation | K implementation |
|---|---|
| PreparedCoreCache::default, with_max_bytes | lb_cache_open |
| get, insert, close | lb_cache_apply, lb_cache_get, lb_cache_insert, lb_cache_close |
| unlink, push_back, move_to_back, pop_front | lb_cache_link, lb_cache_touch, lb_cache_evict, lb_cache_repoint |
| mix_text_node | lb_mix_text_node, lb_cache_mix |
| PreparationReply::receive, take_post | lb_preparation_reply_receive and lb_batch_dispatch operations 3 and 5 |
| BatchShaper::configure, deterministic | lb_batch_shaper_configure and the vendored layout shaper |
| collect, queue, answer, deliver, reserve, batch, poll_batch | lb_batch_index, lb_batch_same, lb_batch_shaper_batch, lb_batch_shaper_deliver and dispatch |
| poll_text | lb_batch_text |
| poll_shape, shape | lb_batch_decide, lb_batch_copy, lb_batch_glyphs |
| metrics, fallback, edit locality, window, segmentation, capabilities | lb_batch_metrics and service dispatch |
| Cancellation | Cache close, directory retirement and dispatch of outstanding holds to the caller's arena |

The K cache owns key equality, the dense slot directory, collision
chains, recency links, budgets and release order. A slot retains one
opaque prepared-core handle. The caller grows a loan when K requests
space, then retries with no prior state change. Successful insertions
return append or replace followed by ordered swap removals. The Rust
bridge executes those transfers on reference-counted payloads. Only
the private Rust test needs a view of the next links and head.
Retirement advances once per resident handle, independent of the
number of words in the loan.

The per-paragraph directory owns a bucket table for pending requests
and their replies. It allocates indices and distinguishes all request
fields, including size bits, revision and paragraph hash. Equal hashes
with different identities require byte comparison. The two font
directories use the same allocator. K selects transfers and returns
poll progress, bounds and completion. The bridge presents Rust trait
objects, lends immutable bytes, retains the actual Rust payloads,
executes queue transfers and materializes the returned glyph and flag
slices. The host remains responsible for optional font services and
the fragment arena. The deterministic path calls the unmodified
layout API K shaper. Text here originates in valid Rust strings.
The glyph entry also validates each UTF-8 part after aligning its edges.

The recorder wraps methods only in disposable copies. Cache histories
record operations in order including repeated lookups. The oracle
compares a rolling 64-bit digest of slot and eviction events, count,
bytes, head and tail. Failed runs compare each poll's cursor, count,
phase and publication plus a digest of every newly emitted glyph
field and both flags. The original private Rust tests separately
require exact glyph slices and reference identity through the native
adapter. The Wasm test frame uses a 256 KiB stack for a full 1,025-slot
cache and the two fixed-size glyph buffers. Production lends its stores.
Private checks cover short loans, invalid bounds, invalid UTF-8, hash
collisions, arithmetic saturation and malformed commands.

The forwarding and projection sources under oracle/adapter total
414 lines. Other group oracle sources total 733 lines. Both are
excluded from the K coverage counts.
