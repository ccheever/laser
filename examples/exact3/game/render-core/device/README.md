# Device and command decisions

The 1,440 rows use the pinned renderer functions with an isolated
writer for draw commands. Harness-only checks additionally cover
invalid loans, exhaustion, binding masks, clip restoration and
invalid ranges. The host stages the native archive in a copy of
the Cargo workspace. The original device tests see the commands
the adapter builds there. Run ./check.sh for the integration or
./check.sh bench to compare distinct instance spans.

The emitter state is four u32s for initialization, pipeline, real
geometry and scratch use. The core owns these between batches.
Binding masks and draw actions specify the writes in emit.lsrk.
User counts are two u64s per size. Depth and colour release are
distinct decisions. Declaration triples hold binding, size and
visibility. Each row consumes a slot in at least one stage.

## Instance fallback

RcZeroBase holds the enable flag, group count and current scratch
allocation. Its group rows retain opaque device identities. rc_zero_begin
yields the number of old groups to destroy in order, then the mode
for the next preparation. Rebuilding transfers only the mode.
rc_zero_spans selects distinct, nonempty, nonzero spans. The host
lends order bytes and storage at the aligned offset for rc_zero_pack.
rc_zero_storage and rc_zero_install govern replacement. rc_zero_publish
writes the five buffer bindings and makes a group visible to lookup.
The Rust sink issues typed commands and returns handles to K. The
12 traces from the pinned module compare repeated preparations,
scratch reuse and growth, pose rotation and the final disabled drain.
