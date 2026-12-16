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

Above 65,536 bytes the adapter lends 16 KiB at a time to
`ah_media_window`. K advances a 64-bit offset and holds the phase,
remaining counts, flags and final row count in six caller-backed
words. It retries an incomplete UTF-8 scalar with its leading byte,
rejects stalled frames and stops before an unrelated following tail.
The wide EXVD projection includes the high word of the source offset.
For an inline icon K drops the unused SF name and trailing SVG asset.
The host appends the pieces of the draft, publishing only at phase 6.
See [NOTES.md](NOTES.md) for the protocol and [BLOCKERS.md](BLOCKERS.md)
for the remaining contiguous writer and SVG provider bounds.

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
encode. The adapter passes the ordered ID output of `ah_live_index`
unchanged to `ah_live_publish` together with the writer's marks.
[The shared API](../shared/nodes_api.lsrk) imports the only declaration of
`AhNodeSet` and the merge, commit, create and find functions.
Flight reset calls the same K clear operation. Rust converts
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

`./media/check.sh quick` uses the last native build to compare 4,096
inputs per family. Rebuild first if the K changed. The full check
also sends each generated tail through the segmented K reader with
31-byte input and 11-word output loans. For inline icons a second
comparison exercises 13-byte and eight-word loans before passing the
projected artwork to K. The float probe injects both
signed zeros, both infinities, subnormals and NaNs into each of the
seven transform fields. Copied columns and all non-NaN results compare
by bits. Under R4, an arithmetic NaN compares by class. We also count
raw differences, including the sign of the NaN from infinity modulo
360 on this host.

`./media/check.sh windows` reruns the small-window corpus on three
arms and Wasm. `./media/check.sh influence` uses the most recent
native build and the installer's entry list. Each selected test must
pass normally and fail after the generated bridge corrupts a successful
K reply. In a separate scratch build the same test sees a replacement
Rust answer. Both its runs must pass, showing that substitution masks
the corruption and would fail the sensitivity requirement. Nine
controls use original Rust bodies, including EXVC for the window
entry. The other five use Rust models for allocation and the live set.
The independent pre-call skip check covers the same entries.

Use `./media/check.sh influence vectors`, `transforms` or `video` to
exercise just one writer's membership operations after a native build.
The control binary seeds an existing set, writes an empty patch and
an empty whole frame and compares the bytes and set after each call
with the original writer. It watches both shared calls separately for
each writer. Skipping either must fail. A damaged K reply must fail
until a Rust replacement masks the damage. The fixture and Rust
replacements exist only in this test binary.

The default command and `audit` verify the per-file source, result
tables, compiler pin, provider graph, test and vector hashes in
[mutations.json](oracle/mutations.json). They reuse the recorded
directed and mechanical results for unchanged implementations. An
edited window or window test can be swept from the hybrid directory
with `python3 media/oracle/window_check.py sweep` and TMPDIR set as
in check.sh. The fast stage builds a small development Wasm module
and checks its fixed answers. Its Node process has a ten-second
watchdog. Only surviving edits go to the three-arm stage. The main
Wasm replay uses a release build.

The symbol provider uses the kernel schema and SVG parser, including
exact-num and the colour helpers. The join selects the original schema
suffix helper and SVG storage sentinel from their full source files.
The two text files from num and svg-parse are named num_text.lsrk and
svg_text.lsrk to keep the base text import unambiguous. All provider
copies are unchanged.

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

The six implementation files have 642 lines of K. Rust adapters use
402 lines plus the shared 34-line binding. The Rust oracle uses 848
lines in the main directory plus 123 in the extra observation target.
The local drivers use 1,053 lines of Python, 16 of JavaScript and 28 of
shell. K replay uses 541 lines for media and 56 for contract queries.
These scaffolding counts exclude generated code, provider copies and
shared drivers. Only implementation files count as the port.
