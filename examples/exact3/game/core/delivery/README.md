# Game core delivery

This group follows [the join plan](../PLAN.md). Paths in coverage.csv are
relative to game/core in the Laser tree. The first three entries in the
table use the lead's [base join](../base/join) in place. The
[Delivery receipt](evidence.json) reruns these sources with the
current compiler. Outbox is partial at rung 2. See
the [owner handoff](NOTES.md) for the remaining decoder boundary.
Append the files in [join](join) once, in order.

| Rust interface | K counterpart | Owner |
|---|---|---|
| chance::CHANCE_ID, RollKey::words (Entity, u64, &str, custom), roll | GC_CHANCE_ID, GcRollKey, gc_roll_key_words_entity, gc_roll_key_words_u64, gc_roll_key_words_str, gc_roll_key_words, gc_roll | Pure address fold. World lends seed and tick. |
| save::lz::MIN_BYTES, compress, decompress | GC_LZ_MIN_BYTES, gc_lz_compress, gc_lz_decompress, gc_delivery_loan | K caps the first decode loan at 1 MiB and validates before authorizing a larger retry. |
| tests/roll_at Garden, Drawn, drawn and both laws | base/roll_at.lsrk | Garden owns draw rows until comparison. |
| Message { tick, topic, payload }, Message::value | GcMessage, gc_registered_shape, gc_registered_skip, gc_registered_write, gc_registered_read, gc_registered_custom, gc_message_value, gc_message_read | Outbox stores canonical bytes. The caller supplies a declaration or requests fields while decoding. |
| CueKind { id, name }, CueKind::named | GcCueKind, gc_cue_kind_named | The list retains name bytes. K admits UTF-8 and computes FNV-1a. |
| CueKey { tick, kind, source, n }, Cue { key, payload }, Cue::value | GcCueKey, GcCue, gc_registered_shape, gc_registered_skip, gc_registered_write, gc_registered_read, gc_registered_custom, gc_cue_value, gc_cue_read | Outbox assigns a per-tick, kind and optional entity ordinal. Payload lives with its key. |
| Outbound::{Message,Cue,Replayed}, Policy::{Live,Staged,Replay} | GcOutbound, GcEmission, GcPolicy | History chooses policy and confirmation. The recipient owns transferred rows. |
| Delivery::new, lifetime, through | GcDelivery, gc_delivery_new | Host holds the cursor. History issues lifetime stamps. |
| Outbox::{default,message,cue,take,discard}, messages, cues, digest | GcPending, GcOutbox, gc_outbox_new, gc_outbox_message, gc_outbox_cue, gc_outbox_take, gc_outbox_discard | Session owns two pending streams and one independent rolling digest. |
| Outbox clone, restore, take and discard in the native adapter | GcDetached, GcOutboxImage, gc_mail_capture, gc_mail_cut, gc_mail_read | The detached owner owns both row and byte arenas and the reader tickets for a complete checkpoint or a split. |
| Counts::{next,slot,clone,eq} | gc_delivery_next, gc_delivery_slot, gc_outbox_snapshot, gc_outbox_equal | Derived probe table belongs to the cue stream. It is cold on clone and excluded from equality. |

## Registered Data codecs

The [Data entry](registered.lsrk) imports the lead's records, shapes,
values and four Game Derive modules. [The builder](oracle/registered.py)
links them as siblings in scratch. Tags 0 through 11 select scalar
and text values. Message, CueKey and Cue use tags 12, 13 and 14.
Core supplies the declarations, including both label columns. K reads,
writes and skips a single canonical value, tracks absolute errors and
checks output capacity. The fixed-size key uses staged events. Growing
byte vectors use the streaming graph API.

The [named payload entry](payload.lsrk) imports the recoverable
reader and its Custom constructor with the lead's generated mail and
wire siblings. It returns the signed integer, tag and owned body and
name bytes only after both sections finish. The adapter opts in the
named top-level caller in the integration probe. Other composites
and arbitrary user code keep their field callbacks. Evolved reads,
codec faults, static About and slot tables still use the original
derive. See [the lead handoff](NOTES.md) for the missing bindings.

## Publication

The native adapter holds one generated session for GcPending and
GcDetached. Each has its own fields, arenas and methods.
GcPending retains two typed row arenas, their canonical byte arenas, a
header and the cue probe table. Growth precedes publication. Debug
probe counts and ordinals leave the cue call together. Cloning and
loading start with a cold live table. A drain that leaves all cues in place
preserves the warm table. A shorter cue prefix invalidates it.
Arena capacity can stay at its high-water mark until the outbox drops.
The host retains at most one empty session allocation per thread.
The generated restart releases every arena before that allocation
can be reused. Each new owner calls create and both start methods,
with a fresh identity. During unwinding the session drops directly.

The portable entry points use loans. K allocates row and payload ranges in borrowed buffers. The caller must
keep the buffers and their opaque header together. Grow physical storage
on a capacity request and retry with the old header. No borrowed address
persists. Cancel by dropping unpublished storage. Discard a trapped job
with unknown charge. Hand off only the two confirmed prefixes, then
reclaim their ranges. Retain the digest across handoff and discard.
Checkpoints retain both streams and the digest.

[GcDetached](detached.lsrk) imports the lead's mail owner records
and functions. [The builder](oracle/detached.py) stages the declared
provider graph for portable tests and uses Core's internal projection
for native sessions. One describe and both reads run under the same
borrow of GcPending. Capturing these buffers or a verified open makes
a detached K image. For a drain, gc_mail_cut counts each confirmed
prefix. Both reads of the remainder use the same loan as the prefix.
The live owner receives rebased offsets and the unchanged digest.
K clears the image only after returning its ticket. It retains storage
and identity across restores. Every fork receives a new host identity.
A checkpoint uses the full image including tick u64::MAX. Saves and
autosaves take both byte lists and the digest in one call.

The scratch adapter reuses its temporary input buffers as output
after capture. The surrounding simulation and public Rust types stay in
the host. For open decoders Rust calls T::decode with a reader
that gets its scalar bits, ranges, progress and errors from K. Rust
chooses the field sequence and constructs the concrete T. K decodes
list headers and projects admitted rows through gc_delivery_row. Rust
copies the returned spans, converts the validated topic to a String
and constructs the host records. World, history and saves stay with their
respective groups. See coverage.csv for what has passed.

## Joining and calling

Append the manifest to the lead's base. The first three entries supply
the projected GDReader and unchanged game/data codec and shape snapshots.
The next two supply GDSeq and the game/data fixed container helpers.
The combined core join takes the first three from base/data.join once.
The remaining entries define kind admission, stream state, numbering,
handoff, value access, policy, LZ loan sizing and typed field access in order. The native
owner is built separately by [owner.py](oracle/owner.py) with the
lead's public record provider. It imports GcCueKey including its
source flag. The policy sum stays in the ordinary join.

A fresh gc_outbox_new header uses five empty loans. Each stream has a
byte store and a u32 offset store. Cues have one additional u32 slot
store. An append returns the next header and the last call's steps and n.
Install it only on status 0. For status 1, reserve bytes, rows and slots
from the request on the affected stream. Retry with the previous header.
Status 2 means the portable limit was exceeded, 3 means invalid text.
Sizes are logical u32 slice lengths. The cumulative byte arithmetic is
u64. Leave room for the four-byte count on transfer. The standard
debug path counts probes, the scan and search flags select the seeded
faults, and debug false suppresses both faults and returns zero steps.

* For a snapshot, copy live prefixes, retain the returned
  gc_outbox_snapshot header and drop the scratch table. On restore
  gc_delivery_open validates a canonical list into detached backing.
  Pair the two successful readers with gc_outbox_open and the saved digest.
* History checks lifetime and fork restrictions. Call gc_delivery_plan
  with mode 0 for live, 1 for staged or 2 for replay. A full plan
  requests a u64 word per item. A staged handoff keeps the entire
  outbox. Each order word refers to a row in the two lists from the
  upcoming take. The high word is 0 for a message, 1 for a cue, or 2
  for a replayed cue. The low word is the index. Commit through only
  after success.
* Use gc_outbox_confirmed for output sizing. Each list needs its byte
  count plus four. gc_outbox_take returns a full request in bytes
  (message output) and rows (cue output) if either loan is short.
  gc_outbox_discard needs neither output. The confirmed tick is
  exclusive. Indices into live stores expire on the next edit.
* gc_message_value and gc_cue_value take shape bytes, payload, capacity
  metadata and schema scratch. Pass one little-endian u32 in preorder for
  each string or sequence, including u32::MAX for growing fields. An empty
  metadata slice selects the uncapped wire format. Error 6 returns capacity
  in at and rejected length in why. GDReader carries the error or consumed range and
  scalar bits. This is the standalone schema interface.
  Provide eight u64 words per declaration node. Eight times the byte
  length of the declaration suffices. Parent links and pending work live
  in this loan. Typed reads have no fixed nesting limit. The separate
  game/data wire Shape decoder retains its own schema limit.
* gc_message_read and gc_cue_read take bytes, the current offset, an
  operation and a u64 argument. Start at offset zero and keep the
  returned pos even after an error. On success ty contains the bits
  or span length. The caller lends storage for the duration of a read.
  Operations 0–10 are the game/data scalar kinds. Operations 11–17
  request a byte span of the argument size, length, count, bytes,
  UTF-8, section and finish respectively. For 18 and 19 the argument
  is the Seq or Str capacity. For 20 it is the prior offset of a
  growing item. The scratch Rust adapter uses this interface without
  asking for T::shape. Open field dispatch, construction of arbitrary T
  and lifetime Rc remain Rust work. See [research](research.md) for limits.

## Reproduction

Set LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR and LASER_CACHE_DIR. Set
RUST_TREE to the pinned Exact3 root for checks and benchmarks. Use the
workspace toolchain, offline locked dependencies, Node and the Bun version
in the Exact3 root package.json. The runner checks BUN, the matching
`$HOME/.bun-<version>/bin/bun` and PATH in order. The check records
K_PIN (or LASER_PIN or
COMPILER_PIN), EXACT3_PIN and the active rustc version. A Git checkout
can supply the reference commit when EXACT3_PIN is unset. The shared
base records its own larger trial separately.
Run from this directory or invoke the script
by path. All scratch trees are created under CARGO_TARGET_DIR.

* `./check.sh build` builds and verifies the join on native64 and wasm32
  and builds the native owner without an Exact3 checkout.
* `./check.sh` harvests test cases, runs the three K test arms, repeats
  the vectors on Wasm, rejects mutations and runs core and Drift in
  a disposable copy. It writes [evidence.json](evidence.json) on success.
  It also compares a million generated inputs per native decoder or
  name entry and one million mixed native operations against Rust's
  private Outbox. The owner replays the same nine Rust histories on
  all three native arms and Wasm. Six additional cases check storage,
  allocation refusal and table boundaries. The extra allocation test
  repeats two helpers with a failing push in a separate test copy.
  The integration probe must fail when each of its
  K bindings is skipped in turn. Shared LZ calls are tested separately
  on compression and decompression. Two controls replace just one
  direction with the original Rust implementation. Each typed reader
  is faulted for every operation. Scalar wire reads transport bits,
  including NaN payloads and signed zeros. No floating-point arithmetic
  or math-library result is compared.
  See [mixed.csv](oracle/mixed.csv) for the retained mixed-history rows.
  The large vectors are rebuilt from the pin and identified by SHA-256.
* `./check.sh bench` prints seven optimized pairs and a second Rust
  sample per pair. The runner records peak RSS from wait4 in KiB.
* `bash oracle/record_bench.sh "$out"` takes a fresh output directory
  from `./check.sh build` and compares public Message and Cue round
  trips with and without the integrated adapter. See the [raw
  pairs](oracle/derive-bench.csv) and [assessment](research.md).
* `bash oracle/sweep.sh "$CARGO_TARGET_DIR/sweep"` runs kmutate with
  at most 40 faults per implementation and two jobs by default. It uses Lean Wasm
  for the portable tests and laser test for the Garden Arena.
  The full check also runs all five Garden cases on Wasm. Use the
  Update 4 compiler or newer for freestanding Arena support.
  The [survivor list](mutation-survivors.tsv) records equivalent edits.
  For the Update 7 subset run the following from this directory.
  The [older receipt](oracle/sweep.json) preserves the previous pin.
  The [new receipt](oracle/update7-sweep.json) replaces the counts
  result and adds the owner. Each command uses the same scratch root.

      bash oracle/sweep.sh "$CARGO_TARGET_DIR/sweep" delivery/{counts,pending}.lsrk
      python3 oracle/audit.py "$CARGO_TARGET_DIR/sweep" delivery/{counts,pending}.lsrk

  The [derive and payload sweep](oracle/registered-sweep.json)
  checks both K clients, their vectors, the current providers, the two
  generated siblings and the compiler pin. Reproduce it with

      bash oracle/sweep.sh "$CARGO_TARGET_DIR/sweep" delivery/{registered,payload}.lsrk
      python3 oracle/audit.py "$CARGO_TARGET_DIR/sweep" delivery/{registered,payload}.lsrk

  To reproduce the [detached sweep](oracle/detached-sweep.json), run

      bash oracle/detached_sweep.sh "$CARGO_TARGET_DIR/mail"
      python3 oracle/detached_audit.py "$CARGO_TARGET_DIR/mail"

  This tests only detached.lsrk. The receipt checks the compiler,
  generated siblings, provider, vectors, client and driver hashes.
  The separate targeted mutations in check.sh require runtime failures.

The separate names.rs bridge uses `RUSTC_BOOTSTRAP=gc_names` for one
rustc invocation to enable const_eval_select. Constant declarations call
the data dependency's const fnv1a. Runtime constructors call K. Cargo,
rustdoc and the engine run with the workspace toolchain and ordinary
feature settings. No tests or reference files are edited.

## Accounting

The group has 1,272 lines of production K, including the two native owners,
registered and payload entries and two record projections. This excludes vendored sources and the
lead base. The oracle has 3,716 lines outside the 1,817-line adapter.
check.sh adds 80. These counts exclude generated bindings, CSV and JSON
data and scratch copies. No scaffolding earns coverage.
