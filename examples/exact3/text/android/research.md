# Android shaping port study

The cluster column alone gives a scalar-slice interface with no glyph ABI
assumptions. The first 24 vectors included empty, singleton, equal,
reordered and seeded inputs in both directions. All three builds agreed
and rejected reversing direction. This does not yet test host offsets.

The packed decoder retains face offsets and lengths and raw IEEE words.
Trailing bytes are allowed. A zero publication count represents None,
including a bad index late in a run. All wire and map fixtures plus
truncations and corruptions agreed. The 65,536-face case needs a long
Pilot run. The native owner permits unbounded arena growth and retains
capacity between fills. Base snapshot 007 supplies UTF-8 validation.

The session comparison observes the stock test bridges at the Shaper
boundary. Ten independent traces include exact requests, completions,
cache hits and reset. The original five tests also run unchanged against
the adapter. The dependent requires both the Cargo feature and cfgs.
The host double exercises shape and metrics without Android.

Direct byte-indexed tables implement stable fallback grouping. After a
tie the last glyph owns the next interval. The first glyph still owns
any prefix before the first offset. This spends more space per byte for
sparse runs. Windows stay in FIFO order even when their glyphs have been
consumed. K retains lengths and state in arenas instead of charging a
host map for each entry.
