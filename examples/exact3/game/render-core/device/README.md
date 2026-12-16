# Device and command decisions

The 1,864 rows use the pinned renderer functions with an isolated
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

## Batch emission

The ordered command codes and RcEmitCursor in emission.lsrk extend
the mask, clip and draw decisions in emit.lsrk. A batch never reads
past the shorter clipped prefix. rc_emit_pull returns u64::MAX at
exhaustion. A missing scissor can consume a span without producing a
draw. rc_emit_submit updates the active clip only on a committed draw.
The adapter issues each requested command using typed handles. The
recording emitter covers 256 cases in addition to the fallback traces.

## Buffers and samples

The 40 additional reader traces check admitted endpoint identity as
well as serial counts. The 128 retirement traces use the pinned Rust
partition with a recording release sink. The per-view table stores
both binding tokens and the payload it was made against. A view can
release an old group without losing its buffers. A sample bucket
can retire before a stale view mark is removed. The two owners use
different tokens. The Rust bridge keeps access to the typed producer
and device. It lends backing storage to the K cursor and issues each
requested creation, binding or retirement. See the shared interface
notes in ../EXPORTS.md and the paired trials in ../research.md.

## Named targets

The name lookup uses a view index and a sorted range of borrowed
UTF-8 names for each view. K chooses each comparison, hit and
insertion point. A sampling group keeps the ordered identities of
its input views. Replacing one view invalidates the group even
when its size stays fixed. The 128 ordered-map traces check the
first and last entries, absent names, prefixes and replacements.
See [the measurements](../research.md#named-targets-on-3214567e).

## Pipeline and image preparation

The device owns pending layouts and shader ids. A hint reads a
pending cell without consuming it. A draw takes at most one cell.
Registration and per-frame work use K request words with one action
per nibble, starting at the low end. The host translates each action
into a typed descriptor, producer callback, buffer loan or device
command. A rebuild discards variant tables and target views while
retaining the producer's immutable bytes.
See [the comparisons](../research.md#pipeline-and-image-preparation-on-3214567e).

## Shader command stream

[The K stream](stream/module.lsrk) takes a source or a borrowed
32-byte key and issues a typed shader command with a staged GPU
handle. It can encode the frame, commit on acceptance and cancel
on refusal. [Results](stream/results.json) cover direct release ABI
calls and sibling module tests. See the [ownership rules](../EXPORTS.md#staging-shader-commands)
before adding another writer. The unmodified renderer still submits
its other commands through Rust. The trial gives no extra coverage
credit to gpu.rs or gpu/pipelines.rs.

### Real frame replay

The optional GPU run in oracle/adapter/readbacks.py also invokes
[the recorded-frame test](stream/recorded.py). The six stock files
hold ten GPU frames. Four have shader source at offset zero after
four resource creations. The test removes the encoded shader command
and those source bytes. The K stream must reissue them at the original
position and finish the frame in both recording and live modes.
Rust supplies the surrounding non-shader commands. Each target also
checks refusal with one byte missing in either loan before retrying.
See [the replay result](stream/recorded.json). To replay existing
captures use the following from the render-core root with RUST_TREE
and the lane environment set.

```sh
python3 device/stream/recorded.py "$JOINED_WORK" "$CAPTURES/stock" oracle/adapter/readbacks.json
```

The [installation handoff](stream/install_test.lsrk) pairs renderer
keys with the device stream. After preparation the test clears its
scratch image, cancels a submission and rebuilds a second generation.
Both the producer and the pixel key must survive unchanged.
