# Game core delivery

This group follows [the join plan](../PLAN.md). Paths in coverage.csv are
relative to game/core in the Laser tree. The first three entries in the
table use the lead's [base join](../base/join) and [evidence](../evidence.json)
in place. Append the files in [join](join) once, in order.

| Rust interface | K counterpart | Owner |
|---|---|---|
| chance::CHANCE_ID, RollKey::words (Entity, u64, &str, custom), roll | GC_CHANCE_ID, GcRollKey, gc_roll_key_words_entity, gc_roll_key_words_u64, gc_roll_key_words_str, gc_roll_key_words, gc_roll | Pure address fold. World lends seed and tick. |
| save::lz::MIN_BYTES, compress, decompress | GC_LZ_MIN_BYTES, gc_lz_compress, gc_lz_decompress | The codec owns scratch and publishes a prefix on success. |
| tests/roll_at Garden, Drawn, drawn and both laws | base/roll_at.lsrk | Garden owns draw rows until comparison. |
| Message { tick, topic, payload }, Message::value | GcMessage, gc_message_value | Outbox stores canonical bytes. The consumer supplies the Data shape. |
| CueKind { id, name }, CueKind::named | GcCueKind, gc_cue_kind_named | The list retains name bytes. K admits UTF-8 and computes FNV-1a. |
| CueKey { tick, kind, source, n }, Cue { key, payload }, Cue::value | GcCueKey, GcCue, gc_cue_value | Outbox assigns a per-tick, kind and optional entity ordinal. Payload lives with its key. |
| Outbound::{Message,Cue,Replayed}, Policy::{Live,Staged,Replay} | GcOutbound, GcEmission, GcPolicy | History chooses policy and confirmation. The recipient owns transferred rows. |
| Delivery::new, lifetime, through | GcDelivery, gc_delivery_new | Host holds the cursor. History issues lifetime stamps. |
| Outbox::{default,message,cue,take,discard}, messages, cues, digest | GcOutbox, gc_outbox_new, gc_outbox_message, gc_outbox_cue, gc_outbox_take, gc_outbox_discard | Session owns two pending streams and one independent rolling digest. |
| Counts::{next,slot,clone,eq} | gc_delivery_next, gc_delivery_slot, gc_outbox_snapshot, gc_outbox_equal | Derived probe table belongs to the cue stream. It is cold on clone and excluded from equality. |

## Publication

K allocates row and payload ranges in borrowed buffers. The caller must
keep the buffers and their opaque header together. Grow physical storage
on a capacity request and retry with the old header. No borrowed address
persists. Cancel by dropping unpublished storage. Discard a trapped job
with unknown charge. Hand off only the two confirmed prefixes, then
reclaim their ranges. Retain the digest across handoff and discard.
Checkpoints retain both streams and the digest.

The scratch adapter supplies backing storage, Rust interface types and
the surrounding simulation. The generic Data implementation belongs to
the payload's declaration. World, history and saves stay with their
respective groups. See coverage.csv for what has passed.

## Joining and calling

Append the manifest to the lead's base. The first three entries supply
the projected GDReader and unchanged game/data codec and shape snapshots.
The next two supply GDSeq and the game/data fixed container helpers.
The combined core join takes the first three from base/data.join once.
The remaining entries define kind admission, stream state, numbering,
handoff, value access and policy in dependency order. Native plain record
imports cannot carry GcCueKey's optional source or a GcPolicy tag.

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
  scalar bits. The Rust adapter projects to the game's concrete T.
  Custom game Data methods, derive metadata and generic type construction
  belong to their provider. See [research](research.md) for limits.

## Reproduction

Set LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR and LASER_CACHE_DIR. Set
RUST_TREE to the pinned Exact3 root for checks and benchmarks. Use the
workspace toolchain, offline locked dependencies, Node and the Bun version
in the root package.json. The check records K_PIN (or LASER_PIN or
COMPILER_PIN), EXACT3_PIN and the active rustc version. A Git checkout
can supply the reference commit when EXACT3_PIN is unset. The shared
base records its own larger trial separately.
Run from this directory or invoke the script
by path. All scratch trees are created under CARGO_TARGET_DIR.

* `./check.sh build` builds and verifies the join on native64 and wasm32
  without an Exact3 checkout.
* `./check.sh` harvests test cases, runs the three K test arms, repeats
  the vectors on Wasm, rejects mutations and runs core and Drift in
  a disposable copy. It writes [evidence.json](evidence.json) on success.
  See [mixed.csv](oracle/mixed.csv) for the retained mixed-history rows.
  The large vectors are rebuilt from the pin and identified by SHA-256.
* `./check.sh bench` prints seven optimized pairs and a second Rust
  sample per pair. The runner records peak RSS from wait4 in KiB.
* `bash oracle/sweep.sh "$CARGO_TARGET_DIR/sweep"` runs kmutate with
  its default 40-fault budget per implementation. It uses Lean Wasm
  for the portable tests and laser test for the Garden Arena.
  The [survivor list](mutation-survivors.tsv) records equivalent edits.
  The runner checks those explanations against the actual fault locations
  and writes sweep.json in the requested output directory. See the
  [audited totals](oracle/sweep.json) for the most recent run.
  The separate targeted mutations in check.sh require runtime failures.

The separate names.rs bridge uses `RUSTC_BOOTSTRAP=gc_names` for one
rustc invocation to enable const_eval_select. Constant declarations call
the data dependency's const fnv1a. Runtime constructors call K. Cargo,
rustdoc and the engine run with the workspace toolchain and ordinary
feature settings. No tests or reference files are edited.

## Accounting

The local K files occupy 606 lines including the two record projections.
The vendored sources and lead base are excluded from that count. The oracle has
1,628 lines outside the adapter, the adapter 462 and check.sh 68,
excluding generated bindings, CSV and JSON data and scratch copies. The shared base also supplies its 88-line overlay and 88
lines of chance and section forwarding. No scaffolding earns coverage.
