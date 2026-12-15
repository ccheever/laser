# LLP 0035 child reference reservations — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon, no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the child reference proposal, previous work counts, Rust and K source excerpts and test criteria before timing. Dispositions are in LLP 0035.
**Input:** Laser-Child-Holds.AK7BxR/panel/pledge.txt, SHA-256 ab5cebfa00d3b30f13029626e547bf9af16c3718e9050fb41897518fcdc26d80

**Observations vs. Hypotheses.** [Observed] Both ports add +0.78–0.92 indexed ops/completion (6,582–47,631 continuations), same-page lookup saved nothing, and K trails the Rust port by +2.33% and base by +5.77%. [Hypothesis] Pre-reserving chunk tickets at `start_chunk` will cut runtime ≥1% without losing safety.

**Correctness, Failure, Progress, Callbacks.**
- *Rollback bug:* Restoring only `ClaimSlot` in the directory will not undo out-of-line K ticket-table writes (`self.2`); stage updates locally and commit only after `publish` succeeds.
- *Capacity undercount:* Removing the continuation from `rows` shrinks `n` by 1. In `complete`, `need = n-1+...` on `status==2` will undercount by 1 when `more!=0`, causing fatal status `5` on a full ring.
- *Failure & callbacks:* `schedule` holds `store.borrow_mut()`, blocking callbacks. However, `publish` panics on capacity refusal inside `transfer`, closing the session regardless of rollback unless refusal returns an error.
- *Progress:* One drain step now does up to 32 lookups/assigns instead of 1—bounded, so progress holds, though tail latency rises.

**Changing Trust.** Trust *does* weaken. Previously, K atomically verified and charged a ticket before enqueueing `tag 10`. Now K blindly enqueues `next_id`; a buggy host supplying a duplicate or already-ticketed ID escapes enqueue validation and can later spend another job's ticket.

**Rust Comparison & Beating Rust.** [Hypothesis] Shifting `k−1` lookups from `finish_fragment` to `start_chunk` keeps total lookups at `2k` and helps both ports, likely leaving K behind Rust port and ticket-free `base`. To plausibly beat Rust while preserving checks, index `(count, tickets)` by `FragmentId` inside K and batch-assign all ≤32 chunk IDs in one K call—eliminating host directory lookups for ticket-only touches and per-child boundary crossings.

**Ergonomics.** Manual `flags`, `NONE` sentinels, and `need` math in K are error-prone (already hitting Lean cutpoint and C-emitter bugs).

**Decisive Test & Simpler Alternative.** Test a retiring chunk child (`status==2`, `more!=0`) at exact ring capacity, plus a replayed `next_id` sharing another job's ticket. Simpler: run a no-ticket ablation first to bound maximum gain.
