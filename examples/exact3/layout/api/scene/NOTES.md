## For the lead

The tree/text duplicate reported at e1c90be60 is resolved in 57ddbe47c.
The root join now includes the text provider once. No shared record
changes requested. Scene uses the core directory, graph payloads and
lists space layout. Keep chunk identities stable until diff completion.

## Joining

Use SOURCES after shared, unit, base, core, lists and graph. The group gate
checks the combined name set. The lead can include other groups in PLAN order.

* Lend an immutable fragment projection of 26 graph words per row: the
  fragments a call can reach (for a diff, everything below the base, the
  root and each patch replacement), renumbered densely in arena order so
  K's priority by ID is unchanged. The directory is a word offset into
  triples of child ID, packed x/y and a shared chunk token. Zero means no
  shared chunk. Give each distinct shared chunk a distinct nonzero token
  for the duration of a diff. Set absent payload words to zero. A named ID
  that is not live gets a vacant row: word 4 is u64::MAX. la_scene_live
  rejects vacant and out-of-range IDs before arena holds. The cost of a
  diff then depends on its trees, not on the rest of the arena.
* A K diff receives state, stack, meta, pool, visit, priority, operation and
  consumed-node loans. Pass 28 state words and start every loan empty.
  A shared fragment is visited once per path, so no size taken from the
  arena bounds a DAG's operations. Before each visit K reserves room for
  it. If a loan is short, la_scene_poll returns false with word 22
  nonzero: its high half names the loan (1 operations, 2 visits,
  3 priorities, 4 stack, 5 consumed, 6 page meta, 7 page pool) and its
  low half the new length in words. Grow that loan with zeros, keeping its
  contents, and poll again with the same state: words 23 and 24 resume the
  charged visit and the direct/chunked decision, so the budget is charged
  once. Word 26 caps the operation window (u32::MAX for the adapter). Past
  it the request is 8 with the low half a count: append that many
  operations from the start of the operation loan to the receipt and poll
  again; K writes the next ones from the start (word 25 counts the
  operations passed out). Word 27 heads the free list of visit slots.
  Word 22 is zero when no request is pending. A request above u32::MAX
  words is all ones and the adapter panics. With 22 state words the loans
  are fixed and a full loan sets state 16, which is terminal; 25 and 27
  words give the earlier elastic forms without the window or the free
  list. Pair every new request with a drop. IDs in state words 0 and 1
  request the holds. All-ones u32 denotes no fragment, as the arena cannot
  allocate that name. State words 12 and 13 are budget remaining and
  spent. Discard unpublished work on trap or terminal refusal. On a
  successful poll the receipt is the operations passed out followed by
  the first state[7] minus state[25] records of the operation loan, 22
  words each: tag, node, fragment index, parent node, optional parent
  index, offset, ordinal and 15 geometry words. Move them to the receipt
  owner before discarding the job. A kept receipt leaves the window
  (word 25 becomes its count) and transfers through word 14, clearing
  both the count and tail. A second take is empty. See
  oracle/adapter/receipt.rs for the growth loop and the handoff of the
  core page loans to the release queue.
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
  child (3). On success the same word is the child run limit. A plan loan
  longer than five words per row is accepted; la_interim_next reads run
  ends only from the rows that exist.
* la_apply_receipt returns 2 when an edit names a missing or removed key,
  as Rust's unwrap panics. Removals and the edits before the failing one
  are already applied and state word 3 counts the records kept, so a
  caller that catches the panic sees the scene Rust leaves. The root is
  published only on success.
