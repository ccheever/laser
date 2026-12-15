## For the lead

At e1c90be60 the lead's combined build stops at duplicate base_compare.
tree/vendor/base/002/text.lsrk and text/vendor/base/text.lsrk have the same
SHA-256 (bd2ec48f8c864cb320dd677ed9525b14764567256acb38f4e75a8428edd3e5cc).
Please include this base text provider once in the combined manifest.
No shared record changes requested.

A scratch join with one copy included 70 files and 1,792 symbols. Lean
approved 4,755 of 8,484 sites on each target. Both the native archive and
the standalone Wasm module built. The producer list in the group gate
already contains one copy of each required source.

## Joining

Use SOURCES after shared, unit, base, core, lists and graph. The group gate
checks the combined name set. The lead can include other groups in PLAN order.

* Lend an immutable fragment projection indexed by ID, using 26 graph words
  per row. The directory is a word offset into triples of child ID, packed
  x/y and a shared chunk token. Zero means no shared chunk. Give each
  distinct shared chunk a distinct nonzero token for the duration of a diff.
  Set absent payload words to zero.
* A K diff receives state, stack, meta, pool, visit, priority, operation and
  consumed-node loans. Zero them initially. For the arena projection used by
  the adapter, N is two plus the edge count. Allocate 22 state words,
  4N stack, 81 + 16N meta, la_scene_page_words(rows) pool, 8N visits,
  2N priorities, 88N operation and 2N consumed words. Pair every new request
  with a drop. IDs in state words 0 and 1 request the holds. All-ones u32
  denotes no fragment, as the arena cannot allocate that name. State words
  12 and 13 are budget remaining and spent. State 16 signals exhausted
  backing. Discard unpublished work on trap or terminal refusal. On a
  successful poll the public prefix contains state[7] records of 22 words.
  Each operation has tag, node, fragment index, parent node, optional parent
  index, offset, ordinal and 15 geometry words. Move that prefix to the
  receipt owner before discarding the job. See oracle/adapter/receipt.rs
  for handoff of the core page loans to the release queue.
* For patched comparison build a table with la_scene_patch_table from
  (node, optional live ID, above membership) triples. The table is borrowed
  for each step. The first state[11] consumed nodes belong to the job.
* Give canonicalization an unpublished copy of normalized content and seven
  offsets per ID as described in canonical.lsrk. The first six result words
  are root and five counts. An ID selects an offset into the rewritten
  content. The caller must keep this backing alive through snapshot use.
* Byte writers return the required u64 size, even on a short loan. Use an
  empty loan to measure. Publish only if the returned length fits. A line
  append writes into the caller's unused suffix.
