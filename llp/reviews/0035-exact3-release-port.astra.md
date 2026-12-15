# LLP 0035 and its sub-RFCs — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI, gpt-6.3-astra, xhigh effort
**Date:** 2026-12-12
**Redacted:** No substantive redactions. Formatting and trailing whitespace normalized.
**Method:** Ephemeral read-only session. All reviewers received the same text independently in each round. The first round covered the research and RFCs .000 and .001. The second covered the revision and all three RFCs, including .002. The target-matched application results and corrected intervals came after the second packet. See the [research](../0035-exact3-release-port.research.md) for dispositions. Packet hashes refer to the companion evidence bundle.

## 2026-12-12 · Pass 1

Input SHA-256 `27f0c7535ecfc04623328ecc59143a918ba1af8cbf81cd0cf8f3c3960ed8ed7b`

**LLP 0035 — Keep as research. Retain the bounded Rust queue in Exact3.**

The strongest finding is how much responsibility remains in Rust. K computes disjoint ranges, while Rust establishes their relationship to initialized slots, commits occupancy, manages spills and preserves callback order. The experiment has yet to demonstrate that moving cursor arithmetic into K improves correctness or authoring.

`ChunkWindow::reserve` advances `write` and `live` before the caller installs a payload. The current caller fills it immediately, but abandoning a reservation would make `take` unwrap `None`. Encapsulate installation and counter updates in one operation. Compare against an equally structured, entirely Rust implementation of the window planner.

Keep label shorthand. The reported authoring improvement and identical lowering support it independently of queue performance.

**RFC 0035.000 — Narrow the experiment to borrowed output first.**

The fundamental issue is ownership across partial execution. Poisoning an owner after a trap leaves unanswered how Rust identifies and disposes of accepted, dequeued and untouched payloads. Specify recovery or terminal destruction, then inject traps after successful mutations and verify exactly-once destruction.

Test a callback that enqueues new work and recursively drains while earlier prefetched work remains. Define precisely when a producer’s stack suffix joins the logical queue. Expiring slice borrows alone cannot establish FIFO semantics.

**RFC 0035.001 — Defer the owner ABI extension pending a simpler re-port.**

Try one `drain` into the destination, followed by Rust copying the valid tail prefix into remaining space. This reproduces the shown transfer algorithm in one foreign call, removes the packed result protocol and avoids simultaneous input/output admission. Rust can construct `Progress` locally.

If another substantial port independently needs multiple results, the proposed restricted record reuse looks reasonable. Named fields improve readability but two `u32` fields remain interchangeable. Test swapped assignments and stale bindings after a same-layout field reorder. Layout agreement alone cannot establish semantic compatibility.

**Measurement and next pass**

Re-port reference accounting against the original bounded Rust queue. The unbounded control changes two variables. Compare packed transfer, named transfer and host-tail copying with identical workloads and buffering policies. Report absolute times, paired confidence intervals, foreign-call counts and total peak and idle memory including Rust storage. The burst control spread warrants uncertainty estimates before interpreting small differences. Measure batching against its own scalar counterpart as well as Exact3.

**Confidence:** High on retaining Rust and testing the simpler interface first. Moderate on relative performance and recovery behavior given the summarized measurements and partial host source.

## 2026-12-12 · Pass 2

Input SHA-256 `da5f5da70bfe977a830977892392b6c3f3d7e130ddac6b7fca4a45ecba24b6d3`

## Independent second-round review

**Keep Exact3 on Rust. Do not advance to the next port.** The revised work substantially improves attribution, but the statistical implementation contains a material error.

### LLP 0035 — Release port

The fundamental problem is the placement of the language boundary. K handles a handful of scalar instructions while Rust retains storage, allocation, dispatch and destruction. The packed design duplicates representation. The window design delegates ordering back to Rust. Neither establishes a compelling ownership advantage.

The bounded comparator and isolated transitions are useful improvements. The planner substitution ratio of 1.002 offers little support for optimizing planner arithmetic. Investigate representation size, cache density, enum layout and host bookkeeping independently. Measure allocation counts and retained capacity alongside process peaks.

The reference transitions look sound for reachable states. Clarify that a second release can legitimately succeed after reacquisition. `LAST` also means two different things across methods. Generate shared outcome constants from one declaration before considering richer result types.

**Approve the diagnostic only.** Recognize an attempted `else if` header narrowly, suggest the supported nested spelling, and regression-test valid headers, malformed conditions and source locations. No grammar extension is warranted.

### 0035.000 — Paged borrowing

Defer. The revised retirement contract addresses partial mutation, but poisoning transfers considerable cleanup responsibility to the host. Require executable exactly-once destruction tests with injected traps and recursive drains. A single borrowed output is a reasonable future experiment for an independently useful owner. The current batching loss provides insufficient motivation.

### 0035.001 — Named results

Defer. Named fields improve readability and remove fragile packing, but the existing suffix-copy solution eliminates this application’s need. Same-layout field reorder remains an ABI hazard. Require semantic linkage identity and an independent surviving use case.

### 0035.002 — Native boundary

**Fix the interval calculation before interpreting any verdict.** The tail calculation sums through `j-1`, while zero-based `q[j]` requires the tail through `j`. Use `q[j-1]` and `q[-j]`. Recompute existing samples. The advertised simultaneous coverage is unsupported as written.

Keep the zero-slowdown gate. It effectively demands evidence of a win under continuous measurement noise. Prespecify a one-sided upper bound and justify round count through power analysis. Check serial dependence and position effects.

The highest-value experiment is compatible-target ThinLTO with final application disassembly, plus a matched out-of-line Rust ABI comparator to isolate crossing cost. Preserve every check. The checked Rust comparator’s infallible `Result` can optimize away.

Authorize broader compiler work only after reproducible section and integrated wins, verified inlining, acceptable build costs and portable fallback behavior.

**Confidence:** High on deferral and the statistical defect. Moderate on boundary elimination delivering parity.
