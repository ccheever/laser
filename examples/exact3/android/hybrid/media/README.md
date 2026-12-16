# Android media

## Interface and ownership

The [group contract](../PLAN.md) fixes the public layouts in
[types.lsrk](../types.lsrk). At the scalar ABI a tail and its rows
are projected onto words in the order below. A reader returns a used
length. Only the caller of a successful read publishes that prefix.

| Rust module and item | K counterpart | Owner |
|---|---|---|
| video::VIDEO_TAIL_MAGIC | `AH_VIDEO_TAIL_MAGIC` | Immutable EXVD tag |
| video::VideoTailRow | `AhVideoTailRow` (node, flags, fit, start, length) | Frame owns borrowed UTF-8 bytes |
| video::VideoTail | `AhTail` and video rows | Reader lends whole flag, counts, removal IDs and rows |
| video::decode_video_tail | `ah_video_decode_video_tail` | K checks exact consumption and UTF-8 |
| video::encode_video_tail | `ah_video_encode_video_tail` | K writes a draft and selects live video IDs |
| vectors::VECTOR_TAIL_MAGIC | `AH_VECTOR_TAIL_MAGIC` | Immutable EXVC tag |
| vectors::VectorPartOverride | `AhVectorPartOverride` (site, flags, fill, stroke, current) | Root owns sorted relative paint sites |
| vectors::VectorTailRow | `AhVectorTailRow` (node, site, flags, current, count, inline parts) | K traverses children and resolves scopes |
| vectors::VectorTail | `AhTail` and vector rows | Reader lends counts, removal IDs, rows and parts |
| vectors::decode_vector_tail | `ah_vectors_decode_vector_tail` | K accepts a following tail |
| vectors::encode_vector_tail | `ah_vectors_encode_vector_tail` | K writes a draft and selects live SVG IDs |
| symbols::VECTOR_PREFIX | `AH_VECTOR_PREFIX` | Immutable UTF-8 prefix |
| symbols::encode_symbol | `ah_symbols_encode_symbol` | K owns schema lookup, SVG parsing, rounding and command bytes |
| transforms::TRANSFORM_TAIL_MAGIC | `AH_TRANSFORM_TAIL_MAGIC` | Immutable EXTF tag |
| transforms::TransformTail | `AhTail` and `AhTransformRow` | Six words store tx, ty, tx_pct, ty_pct, tz and angle in order |
| transforms::decode_transform_tail | `ah_transforms_decode_transform_tail` | K checks flags, widths and finiteness |
| transforms::encode_transform_tail | `ah_transforms_encode_transform_tail` | K chooses angle width and live transform IDs |
| transforms::Session::press_or_external_href | `ah_transforms_press_or_external_href` | K selects actions. The session lends engine, dialog and press operations. The engine owns its URL until transfer. |

Each session supplies independent backing storage to the K membership
owner. The engine supplies the settled input snapshot. The Rust test
adapter converts loans and materializes Rust return values. The session
retires the banks when it closes. No reader retains a caller slice.

The three tail writers consume a snapshot loan, node masks, changed IDs, removed
keys and the prior live IDs. K selects the records to retire or send,
orders them by node and publishes a new live set with the tail bytes.
The caller discards an undersized draft and retries with larger loans.

The readers borrow frame bytes and return a flat projection of AhTail
and its rows. Video strings are spans in the original frame. Vector
overrides follow their owning rows. Transforms carry the six original
binary32 bits, including the implicit positive zero for an absent
angle. Video requires exact exhaustion. Vector and transform readers
allow the next tail to follow.

The symbol entry borrows the name and writes the resolved Material
or inline icon into caller storage. The href entry sequences the
session fence, epoch comparison, dialog guard, engine lookup and fallback
press. A private six-word bank holds one outstanding request. Session,
revision, generation, node and operation must match on completion. The
session supplies a fresh bank for each synchronous call. The action
numbers and growth request tags are listed in [NOTES.md](NOTES.md).

## Publication and refusal

The indexed snapshot loan has twelve header words. They carry the
whole-frame bit, host scheme and scope bypass, target kind, side-table
and node-table numbers and six lengths. The six regions are sorted
snapshot rows, old live IDs, changed IDs, removed table and ID pairs,
node and mask pairs and child IDs. Each snapshot row has eighteen
words. After the node and kind come parent presence and ID, scheme,
child offset and count, side-row presence and ten payload words.
Video lends its source bytes separately. Changed and removed IDs
retain the original revision order.

K requests four scratch words per row plus one per child edge and a
stack sentinel. The first region returns membership in bit zero,
publication in bit one and retirement in bit two. The rest holds
visit stamps, a traversal stack and the stable merge buffer for SVG
sites. K retains the last visit at each relative site in its
ordered output. A zero-byte result can still replace membership. The two
highest u32 values mean malformed loan and short storage respectively.
The caller discards the draft in either case. Decoder zero means
malformed wire. No image or URL is fetched by these functions.

The session lends three independent banks to the [K node set](../EXPORTS.md).
K merges the previous live set with event keys, supplies the sorted
snapshot requests and publishes membership only after a successful
encode. Flight reset calls the same K clear operation. Rust converts
typed scene data and loads the requested rows. For vector paint it
also lends the provider's complete structural node list and the keys
of its VectorPaint table. The order of these two input streams is
irrelevant. K walks child links and resolves parents and scopes.
The href adapter makes the engine and dialog calls requested
by K. The symbols adapter lends growable storage and returns a String.

## Checks

From the hybrid directory, run `./media/check.sh` with the environment
in [PORTING.md](../../../PORTING.md). The harness writes
[evidence.json](evidence.json) and uses the configured Cargo output tree
for disposable packages and generated bindings. The release manifest
is [join.txt](join.txt). Use `./media/check.sh build` for the two Lean
builds without the Exact3 Rust tree and `./media/check.sh replay` for
the committed wire corpus alone.

Capture records distinct inputs and results at the original Rust entries
in deterministic order. Each encoder vector carries the incoming live
IDs and the expected outgoing set and bytes. A separate generated
comparison exercises the four readers on a million inputs each.
`./media/check.sh bench` prints Rust and K nanoseconds and input bytes
for 100,000 vector decodes in each of nine pairs. Both paths materialize
the same owned Rust result. The sample columns give the pair index,
Rust ns, K ns and a second Rust control in ns.
The first two runs alternate order. The header records the output
collection capacities in bytes plus the K adapter's temporary draft.
These are live payload capacities, excluding allocator metadata and
stack. The workload is exvc-owned. Report medians without a speed gate.

`./media/check.sh audit` repeats the mechanical samples. Changes to
the four tail files run every tail and href comparison on Wasm.
Symbol edits use the full module. The main differential and directed
changes always use the full graph. The symbol provider uses the
kernel schema and the SVG parser, including exact-num and the colour
helpers. The join selects the original schema suffix helper and SVG
storage sentinel from their full source files. The two text files
from num and svg-parse are named num_text.lsrk and svg_text.lsrk here
to keep the base text import unambiguous. All provider copies are
unchanged.

The default command reruns the directed faults, checks the mechanical
results against their source lines and verifies the hashes in
[mutations.json](oracle/mutations.json). Use `audit` for an actual new
mechanical sweep. The sampled edits use a development Wasm build with
Lean. The main Wasm replay uses a release build.

The default check also runs two separable stages.

* `./media/check.sh paired` runs the full crate and then all five
  assigned test targets with video, vectors, vector images and hrefs
  omitted. For each configuration it compares test names and results
  with the original implementation. The K run joins media, delta and
  session. The generated bridge logs successful calls by test name.
  This includes the session gate for missing features and delta's paint
  projection for image backgrounds. No test source is edited here.
* `./media/check.sh contracts` runs an extra scratch target observing
  five cases. Its 101 observations cover the source searches, line
  counts, a directory entry and nine plan projections. The harness
  checks the reconstructed corpus against [its digest, offsets and
  answers](oracle/contracts/observations.jsonl). K checks the original
  bytes and plan expressions on all three builds and Wasm. Six edited
  Wasm functions must return false. This checks source contracts.
  It does not execute Kotlin or claim a general plan inspector.

The `assigned` map records every test case against these two stages.
The `queries` label identifies the extra replay. The `full` and
`omitted` labels identify calls observed in unchanged tests. The
pinned workspace has no dependent package for rung 3.

## Size

The five implementation files have 497 lines of K. Rust adapters use
349 lines plus the shared 34-line binding. The Rust oracle uses 495
lines in the main directory plus 123 in the extra observation target.
The local drivers use 612 lines of Python, 16 of JavaScript and 20 of
shell. K replay uses 416 lines for media and 56 for contract queries.
These scaffolding counts exclude generated code, provider copies and
shared drivers. Only implementation files count as the port.
