# LLP 0035 child reference reservations — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable (claude-fable-5-2), high effort, subscription and no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the child reference proposal, previous work counts, Rust and K source excerpts and test criteria before timing. Dispositions are in LLP 0035.
**Input:** Laser-Child-Holds.AK7BxR/panel/pledge.txt, SHA-256 ab5cebfa00d3b30f13029626e547bf9af16c3718e9050fb41897518fcdc26d80

**Not ready to time; run the final ablation first.**

**Correctness**
- *Observed:* every refusal in `start_chunk`/`publish` panics inside `schedule`'s transfer and poisons the store. *Hypothesis:* the undo buffer is unreachable. Simpler: grow the queue first; any later refusal is an invariant breach (`own` retained every occurrence) and stays fatal.
- *Observed:* `release` leaves a last reference at (1,1) with tag 8 queued; a reserved sole-owner child is also (1,1) with nothing queued. *Hypothesis:* `try_retire`'s prefix scan (not shown) could confuse them. Test a tag-8 head before consecutive reserved IDs.
- "Duplicates observe prior assignments" contradicts the batch rule that duplicates carry one snapshot. Pick one.
- Dropping the continuation row leaves `need=n-1+…` one cell short → status 5.
- Progress/callbacks: `disown → later → schedule` puts the 32-assign burst on the caller's path, including inside `Items` callbacks, not only drain.
- Untested: a chunk re-owned and re-released mid-cursor.

**Trust** changes by construction. K stops seeing the successor's counts, so a skewed cursor is caught a step later at the head, or never if that ID carries another job's ticket. Inject cursor+2 and a sibling's ticketed ID; require rejection with rows and queue unchanged.

**Rust comparison**
- *Observed:* the Rust port costs +3.78% under the same rules, so this tests the ticket design, not the language. A/A spans [−1.31, +1.76]; a 1% gate at 61 rounds is underpowered.
- *Observed:* extra indexed operations ≈ gathers (6,651 vs 6,582, retained). *Hypothesis:* reservation still looks up every occurrence, removing only direct commits and row plumbing.

**Beating Rust** (*hypothesis*): reserved leaf children at (1,1) are what burst's bulk path consumes (−1.93 operations per completion vs base). Let tag-10 runs retire through it, each spending its ticket, charged via `Completed(n)`.

**Ergonomics**: K sees snapshots, not slots. A 96-word row slice re-creates the gather; per-slot `assign` crosses the ABI 32 times.

**Decisive negative**: a timing-only arm that skips successor ticketing. If that upper bound misses 1%, stop.
