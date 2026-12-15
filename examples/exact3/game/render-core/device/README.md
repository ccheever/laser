# Device and command decisions

The 1,428 rows use the pinned renderer functions with an isolated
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
