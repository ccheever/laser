## For the lead

The tree/text duplicate reported at e1c90be60 is resolved in 57ddbe47c.
The root join now includes the text provider once. No shared record
changes requested. Scene uses the core directory, graph payloads and
lists space layout. Keep chunk identities stable until diff completion.

## Joining

Use SOURCES after shared, unit, base, core, lists and graph. The group gate
checks the combined name set. The lead can include other groups in PLAN order.

* Lend an immutable fragment projection indexed by ID, using 26 graph words
  per row. The directory is a word offset into triples of child ID, packed
  x/y and a shared chunk token. Zero means no shared chunk. Give each
  distinct shared chunk a distinct nonzero token for the duration of a diff.
  Set absent payload words to zero. Set word 4 of a vacant row to u64::MAX.
  la_scene_live rejects vacant and out-of-range IDs before arena holds.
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
  receipt owner before discarding the job. A kept receipt transfers through
  word 14, clearing both the count and tail. A second take is empty. See oracle/adapter/receipt.rs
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
  append writes into the caller's unused suffix. Malformed counts or
  incomplete input return u64::MAX. Limit each input and output loan to
  u32::MAX elements before passing it to the ABI.
* The interim state has 11 words. la_interim_plan validates row zero before
  checking children in reverse. On rejection word 10 distinguishes a bad
  root (1), an absent parent (2) and a parent that does not precede the
  child (3). On success the same word is the child run limit.
