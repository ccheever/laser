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
