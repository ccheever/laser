# LLP 0049.002, Linked values — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/valuecode108.txt, SHA-256 5f25057c2d92933aa3c10193994a95724f41ba1e0d05e382360d8dca76521936

## Independent review

**High — Entry semantics can disagree with native execution.** `Claim` initializes registers with `foldl (load a)`, so the last binding wins. Native `site()` uses `.find()`, so the first wins. If duplicate bindings survive parsing, bind `x0` first to scalar `a`, then to scalar `b`, and return `b` using `mov x4,x0; ret`. Lean can prove this universally while native execution returns `a`. The packet does not establish uniqueness. Reject duplicates explicitly and add this regression with unequal arguments. A matching word digest cannot detect the discrepancy.

**High — Special-register state has two representations.** `save`, `restore`, and `call` update abstract links without updating `State.x`. Entry and output indices lack corresponding restrictions in `Claim`. An accepted `x17` input/output could appear preserved through a save that physically overwrites it. Require independently checked register domains and test forbidden bindings and outputs, including `x30`.

**Medium — Access permission loses provenance.** `allowed` authorizes an address through any eligible argument. It cannot establish that a load stayed within its intended slice. `inputs` also permits overlapping editable views. The recurrence proof remains meaningful under that broader heap model, but ownership, disjointness, initialization, and the caller’s construction of equal lengths remain separate obligations. Document the ordinary-memory assumptions behind the extra read.

## Evidence and tests

The reported four replays provide substantial evidence for the quoted recurrence, including arbitrary scratch, poisoned length upper bits, early termination, ordered writes and bounded completion. The packet shows one concrete theorem instantiation. Shared quotation and decoding errors survive all four replays.

Prioritize:

- Prove the shortened body fails `AllInputs` with disjoint lengths `(1,0)`.
- Produce executable Lean counterexamples for a wrong producer, reversed stores, wrong seed, stale flags and changed portable helper. Distinguish semantic disagreement from failure of an existing proof script.
- Independently check decoder masks, signed branch boundaries, relocation, and digest sensitivity to entry and output changes.
- Transfer to braid with noncommutative helper arguments to expose argument-order errors hidden by XOR.

## Rust comparison

No timing or Rust implementation evidence appears here. Compare equivalent optimized Rust and shipping Rust separately, including wrapper costs, early-exit distributions, paired uncertainty and memory costs.

K’s strongest opportunity is to establish the minimum length once, inline the scalar update and eliminate redundant counters and private-call traffic. Preserve ordered writes, wrapping arithmetic, ownership and prefix termination. Give optimized Rust the same opportunities and inspect both linked loops before attributing any advantage to K.
