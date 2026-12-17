# LLP 0047.010, Laser K from first principles — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/principles101.txt, SHA-256 23465e546ea22f7695307601938e058a99abdca3edceb950363255ab456e96c4

## Independent review

I’d run **evolution and a clean-sheet checker in parallel**. Incremental replacement is the strongest deployment hypothesis, but it risks inheriting the very assumptions this experiment should test. Give it the paper counterexample first.

### Architecture

Starting fresh, I’d give portable K an executable semantics and machine code a separate semantics. An untrusted scheduler proposes correspondences at loop headers, calls, commits and failure exits. A small checker validates each intervening region against both semantics, including progress and resource bounds. Share source contracts, ownership rules, target definitions and fixtures. Independently recover source identities and linked operands.

Keep a typed graph for optimization. Its weakness as the semantic authority is that a perfectly typed graph can already have erased the dynamic needle. Conversely, attaching every path fact to every operation makes unrelated transformations expensive. Put facts at boundaries where they become necessary. Keep lexical loans and visible `edit` authoritative throughout.

My strongest counterexample is a helper returning to two callers with identical live register types but different row versions and outstanding permissions. Swap the continuations. If the checker accepts, its boundary relation is inadequate. If every caller requires replaying the helper body, composability is doubtful.

### Frozen comparison

Give both implementations the pinned writer, portable solver, fourth-trial listings, 749 expectations, real pass prefixes and Exact3 source negatives. Add a diamond between row debit and handler initialization. One arm calls the helper. Permute block order, then independently introduce a bypass, a backedge that repeats initialization without another debit, a stale self-edge read and the swapped return.

Require one consumable initialization permission per debit on every feasible path. Demand the failing edge and missing obligation. Separate acceptance of unchanged linked words from generation of faster words.

- **Evolution** wins cheaply if control-flow reasoning replaces listing-order dependence. Stop that approach if legal permutations still change admission or require solver-specific rules.
- **Incremental replacement** earns implementation if its graph eliminates duplicated reasoning. Stop if the adapter must reconstruct source evaluation or maintain a second ownership model.
- **Clean sheet** earns further study if one relation survives both schedules. Stop if harmless block movement requires new manual proofs.

Reserve an independently authored in-place byte compactor with overlapping reads and writes, bounded output and observable partial failure. Freeze its source oracle before revealing it. Reject transfer requiring algorithm-specific checker changes.

One engineer-day each buys a feasibility test. It strongly favors incumbents. Record unsupported coverage separately from unsoundness, plus trusted rules, author and review hours, adapters, verification latency, artifact bytes and peak memory. Any semantic or ownership violation disqualifies the result.

### Rust and performance

The original rebuild exaggerates K’s position. Integrated K lost 8.3–9.2% to compact tuned Rust. The packet supplies no fourth-trial timing verdict or shipping-configuration parity evidence.

Try borrowing compact caller storage and improving Rust’s skip rule in **both** languages. After pass one, an `after` change masked entirely by `uses` leaves `incoming` unchanged. Commit `after`, count the pass as changed, and skip propagation through eligible adjacent predecessors. Measure whether avoided work pays for the extra test. Preserve dirty refusal, every prefix and the step bound.

Compare matched, independently optimized safe and actual shipping Rust separately. Give both authors equal tuning budgets and layout freedom at the integrated boundary. Charge construction through consumption, measure memory, and retain the paired uncertainty and placement thresholds per application. A prepared win cannot settle integrated performance.

The largest framing risk is selecting a compiler architecture by its aptitude for one familiar recurrence. Include ordinary portable authoring in the holdout. Keep Rust in production.
