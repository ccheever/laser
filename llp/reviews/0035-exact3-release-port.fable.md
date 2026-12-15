# LLP 0035 and its sub-RFCs — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI, fable alias resolved to claude-fable-5-2, Anthropic plan, xhigh effort
**Date:** 2026-12-12
**Redacted:** No substantive redactions. Formatting and trailing whitespace normalized.
**Method:** No tools or saved session. All reviewers received the same text independently in each round. The first round covered the research and RFCs .000 and .001. The second covered the revision and all three RFCs, including .002. The target-matched application results and corrected intervals came after the second packet. See the [research](../0035-exact3-release-port.research.md) for dispositions. Packet hashes refer to the companion evidence bundle.

## 2026-12-12 · Pass 1

Input SHA-256 `27f0c7535ecfc04623328ecc59143a918ba1af8cbf81cd0cf8f3c3960ed8ed7b`

**Bottom line:** implement neither RFC now. Both grew out of the packed queue, the design the data rejects. Re-port only K reference accounting, against the bounded queue that actually ships.

## LLP 0035: revise before acting

- **The "release order" half of the question is answered no, and the draft doesn't say so.** Where K truly owns order (`both`), it costs up to +34.6% and needs a ticket-keyed payload store on the Rust side, arguably the second representation the question rules out. Where it is cheap (`nospare`), Rust still advances cursors, indexes slots and runs callbacks; `renew` is about 40 lines of arithmetic called once per range. That row mostly times hand-written Rust against the Rust original, not K.
- **`refs` is the only promising row, and it is unverified.** It is paired with an unbounded deque, and `fragment_refs.lsrk` is not in the packet.
- **Simpler:** keep the Rust queue, and drop the window planner unless someone names a property K checks there that host code cannot break.

## Measurement

- The same-binary control reads +2.4% on grid and spans −9.2% to +7.4% on burst. `refs` therefore cannot be told from zero, and `nospare` is plausibly resolved only on retained and large.
- Evidence needed:
  - an interval per cell, with the control as the equivalence band;
  - the same planner written in Rust, to separate design cost from language cost;
  - total bytes (payloads, tickets, slot arrays) against the Rust original, since the drop from 280,640 to 147,520 compares two K designs;
  - slot memory for shallow queues, because non-wrapping growth lets a two-deep steady queue reach 4,096 slots.

## RFC 0035.000: park

- The per-ID foreign call exists only in the packed design; the window planner crosses once per range.
- Batching creates a host-side prefetch buffer, a second queue whose order under reentrant callbacks and cancellation K cannot check. That conflicts with "one observable step at a time".
- The contract mixes compiler admission rules with host conventions nobody enforces.
- If parity with the ordinary adapter matters, admit read-only input slices alone and wait for a consumer.

## RFC 0035.001: not yet

- **Its only consumer, `transfer`, is unnecessary.** A short `drain` means the queue is empty, so the host can copy its own tail: one scalar result, no new ABI. Add that to the alternatives.
- **This is deduplication, not safety.** Two `u32` fields can still be swapped; the gain is one protocol definition instead of two.
- **It misses the live hazard.** The duplicated protocol in the surviving design is `renew`'s status codes, matched in Rust as bare `1` and `2 | 3`. This RFC does not cover it.

**Confidence:** high on measurement and RFC motivation; medium on `transfer` equivalence and queue logic (read, not run); none on `refs`.

## 2026-12-12 · Pass 2

Input SHA-256 `da5f5da70bfe977a830977892392b6c3f3d7e130ddac6b7fca4a45ecba24b6d3`

**Verdict: keep Exact3 on Rust, ship the diagnostic, make no broader compiler change yet.**

**Parity rule: the fundamental problem**
- Three scalar transitions can at best compile to Rust's instructions. A true tie's interval straddles 1.00, so "upper bound ≤ 1.00" can never pass; the script's `parity` verdict needs float equality. The rule means "beat Rust by more than noise", which this slice cannot do. Rust-versus-itself would fail too.
- Alternative gate for boundary-only ports: zero residual calls in the application binary and retired instructions ≤ checked Rust, plus timing non-inferiority against a margin fixed beforehand from the control arm.

**Baselines and measurement**
- Runner bug: the binomial tail sums `range(i)`, but `q[j]` needs `range(i+1)`. It selects j=15; j=14 is correct, so simultaneous error is bounded at 7.4%, not 5%. Recompute the `slower` verdict (low 1.0087).
- Shipping Rust moved 3.692→4.163 ms (burst) and 59.3→65.3 ms (large) between tables; grid stayed 7.53. That unexplained shift dwarfs every effect.
- Runs last 4 ms; native burst control differs from itself by +2.29%, matching K versus checked (+2.51%). Loop in-process for ≥0.5 s.
- The thin arm predates the target-feature fix, so it likely tests no inlining.

**Attribution**

Checked Rust trails shipping by 2–3% on burst (4.26–4.28 vs 4.16 ms). Roughly half of K's 6.5% therefore looks like the stronger contract, not K. Gate on checked Rust; report the shipping gap as the checks' price.

**Most useful changes, ranked**
1. Code generator, after the pending run: emit a subset of rustc's target features so calls inline without changing host flags, which alters the baseline.
2. Port: pack `queued` into the count word, giving one load and store with the shipping slot layout. All checks survive; the cap becomes 2³¹.
3. Bindings: export the outcome codes, ideally as a closed enum, removing Rust's duplicated constants and panic arm.

**Diagnostic**

Justified. It is one match arm with no grammar or speed effect, and `finish_release` shows the nesting. Count `else:`-then-sole-`if` across the 21 examples; frequent use would justify a grammar RFC.

**RFCs**
- .000: deferral is right. It still carries two contradictory trap contracts (partial writes stand; no usable prefix). Delete the first.
- .001: deferral is right. Reconcile 28.5% with the LLP's 25.7%.
- .002: right experiment, wrong gate. None of the three exports is Lean-certified; their state space is small enough to check exhaustively.

**What would change this**

A corrected-flag run with no calls in the application binary, instruction counts ≤ checked Rust and non-inferior timing would justify compiler-supported, verified ThinLTO. A gap surviving inlining points at generated trap plumbing instead.

**Confidence:** high on the rule and off-by-one, modest on attribution, low on the packing gain.
