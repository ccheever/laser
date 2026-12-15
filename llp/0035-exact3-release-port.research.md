# LLP 0035 — Porting Exact3 fragment releases to K

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Interop, Exact3
**Author:** Codex
**Date:** 2026-12-12
**Related:** [LLP 0034](0034-k-systems-architecture.research.md), LLP 0034.003, LLP 0034.005, LLP 0035.000, LLP 0035.001, LLP 0035.002

## Question

[confirmed] Charlie Cheever, 2026-12-12, asked for a reassessment with each port, covering authoring, syntax, correctness and performance. Review language changes against the original application before moving on when a second pass can change the decision. He asked us to aim to beat optimized Rust on every port and show at least parity before adoption. Every design reviewer should challenge the comparison and look for language changes that could make K faster while keeping its guarantees.

[inferred] Can K own reference accounting and release order while Rust continues to own objects with destructors? The criterion is one observable step at a time, including callbacks that release or drain more work. Avoid a second payload representation.

## What happened

[observed] We ran temporary archives of Exact3 `27bcc1cf9f`, files `layout/api/src/fragment.rs` and `pages.rs`. The original uses one growing deque up to 4,096 entries, then a linked list of bounded deques. The K baseline already included the directory and three cache policies. [Reference accounting](../examples/fragment_refs.lsrk) stages a final release in a copy until the queue accepts it. Acquiring again before drain must preserve a live reference. A child cannot spend a reservation belonging to the queue. The [current example](#single-lookup-and-typed-results) incorporates the later changes described below.

[observed] The first queue kept a pair of links per ID. Rust stored callbacks, child lists and chunks separately and unpacked tags. The packed queue in the evidence bundle (`k/release_queue.lsrk`) amortizes two links over 31 entries and may compact one run on a take. At 17,408 tasks this reduced live native backing from 280,640 to 147,520 bytes, excluding Rust payloads and allocator metadata. Both release all backing after drain. Retaining larger runs for reuse eventually required zero new native allocations across repeated fills but held 165,952 bytes idle.

[observed] The alternative slot planner (`k/release_windows.lsrk`) computes disjoint readable and writable ranges. Rust owns one array of optional payloads per chunk. It consumes a prefix by advancing the appropriate cursor and updating the live count, then calls K when a range is exhausted. Rust still allocates, manages spills, runs callbacks and destroys payloads. A zeroed planner grows from four slots. Spills begin at 4,096. Growth and the public queue API remain host responsibilities.

## Authoring and correctness

[observed] Same-name label shorthand shortened 194 calls or fields across 21 K examples, saving 916 source bytes with unchanged lowered code. Repeated labels still dominate some record construction. The compact reader rejected an attempted `else if` header. An early return was sufficient for this case. The awkward part that remained was returning two counts. The paged adapter originally rejected a borrowed output slice. After a local prototype admitted it, a transfer still needed shifts, a mask and paired casts to encode how much input it consumed and how much output it wrote. The paged host API admits scalar results and opaque private messages. Plain results need different treatment.

[observed] The port matched 1,820 Rust snapshots, callback order and cancellation of 10,000 payloads. Separate tests exercised 1,431,050 pushes across wrap and spill boundaries. At nine depths, including 0, 4,096 and 16,384, forcing Rust slot reservation to fail preserved the original reference and returned the unqueued owner. This simulated a capacity error. It did not cover host linked-list node allocation. The public release API still treats terminal allocation failure as fatal. The host must bind a window to its own backing, update the cursors correctly and avoid holding a borrow across a callback.

## Timing and confidence

[observed] Apple M5 Ultra, release builds, one discarded round followed by 41 randomized rounds. Percentages are the median of paired elapsed-time differences relative to Rust. Checks on layout bytes ran outside the clock. The burst includes 184,320 steps across four waves. Retained and grid run 64 turns with 96 rows. Large runs 12 turns with 4,096 rows. The experiment bundle `Laser-Fifo.V9sMQ7` contains the sources, patches, samples and scripts. Its `times.csv` labels follow below.

| Variant | Retained | Large | Grid | Burst |
|---|---:|---:|---:|---:|
| K refs with Rust deque control, `refs` | +1.3% | +2.0% | +2.5% | −0.4% |
| K links with sparse tickets, `both` | +8.4% | +3.8% | +7.8% | +34.6% |
| K ranges with Rust slots, `nospare` | +5.0% | +3.9% | +3.0% | +6.9% |
| Same Rust binary again, `control` | +0.3% | +0.3% | +2.4% | −1.5% |

[observed] The deque control uses a single unbounded Rust deque. It is a cost comparison and cannot establish the bounded spill property. The burst control's middle half ranged from −9.2% to +7.4%. Batching both directions still cost 25.7% over Rust in the packed design. Neither the window design nor batching demonstrated a speed win. The memory comparison above concerns native ID storage only.

## Bounded comparison

[observed] The packed queue needs a second, ticket-indexed representation. The range planner leaves the actual ordering decisions with Rust. Its first draft advanced the live count before installing a payload. A caller could abandon a slot. The revision installs the value first and commits the counters inside the same method. Holding one item and repeatedly adding and removing a second grew the backing to 4,096 slots (131,072 bytes). The revision also passed the refusal, wrap and recursive drain tests. This does not establish recovery from traps in the packed design.

[observed] We repeated with the original bounded Rust queue, K counts and the previous K page directory and caches. The following are 41 new randomized rounds with one warmup. Each observation takes the median of five retained, one large, three grid or five burst processes. Times are absolute medians. Intervals are per-cell 95% order-statistic intervals for the median paired change. See `control.csv`, `control.summary.csv`, `peaks.csv` and `recheck.log` in the experiment bundle.

| Workload | Rust ms | Combined K ms | Paired change [95%] | Change vs prior K with Rust counts | Rust vs itself |
|---|---:|---:|---:|---:|---:|
| Retained | 3.524 | 3.735 | +2.71% [+1.98, +5.47] | +1.19% | +0.35% |
| Large | 59.313 | 60.926 | +2.97% [+0.74, +4.70] | +0.64% | +0.94% |
| Grid | 7.535 | 7.707 | +2.69% [+1.97, +4.99] | +0.79% | +1.08% |
| Burst | 3.692 | 4.003 | +9.72% [+8.15, +10.43] | +5.39% | +1.47% |

[observed] The revised K planner took 11.07% longer than shipping Rust on burst. Changing only the planner to Rust yielded a K/Rust ratio of 1.002 [0.988, 1.029]. Draining once and copying the suffix in Rust removed the packed counter result with one call. Versus packed transfer the ratio was 1.008 [0.994, 1.018]. Neither change closed the gap. Median peak process footprint on burst across nine runs was 6,980,016 bytes for Rust, 6,996,400 for combined K and 7,258,544 for the revised planner. Process measurements include host storage and unrelated costs. They cannot establish exact heap totals or idle retention.

## What to change

[confirmed] Charlie Cheever, 2026-12-12, wants each K port to be faster than equivalent Rust or at least as fast. Include this in every review. Compare the integrated result as well as the section under test.

[inferred] Leave Exact3 on Rust. Preserve both queue prototypes as experiments. Defer [paged borrowing](0035.000-paged-borrows.rfc.md) and [owner results](0035.001-owner-value-results.rfc.md). Make a syntax error more useful by pointing an attempted `else if` header to an `else:` block with an indented `if`. No new grammar or evaluation rules. Preserve accepted forms and source line diagnostics. Bare numeric outcome codes duplicated in bindings remain a concern. Check ordinary exported records before adding a new ABI.

[inferred] Measure [inlining across the host boundary](0035.002-native-boundary.rfc.md) for the reference transitions alone, with the Rust directory, caches and bounded queue. Hold Rust as the implementation unless correctness and speed both pass. Do not offset a regression with a different workload's gain.

## Isolating the transition cost

[observed] With all other components back in Rust, both native objects and the first ThinLTO configuration passed five replay and callback tests per arm. The native K release burst cost 6.55% more than the original (simultaneous interval +0.06% to +10.56%). Against equivalent checked Rust it cost 2.51% more (−1.66% to +7.28%). The first ThinLTO burst cost 2.70% more than the original (−3.60% to +5.45%). All other simultaneous intervals included parity. See `parity.csv` and `decision.csv`. A repeated Rust invocation differed by +2.29% on the native burst. A large amount of jitter remains. No result here establishes parity.

[observed] The first calculation chose a zero-based array index from a one-based binomial bound. We corrected every interval above using the original samples. For 41 pairs, use ranks 14 and 28. For each 16-comparison family of 51 pairs use ranks 15 and 37 (at least 97.16% simultaneous coverage under independent rounds). `check_stats.py` independently checks the ranks, balance and paired outcomes. Absolute times and median ratios did not change. Results within a run may be correlated. These intervals do not capture all machine or build variation.

[observed] A matched-target follow-up used the same 51-round design. The second Rust build used the same target settings as K. The ordinary builds were included in each round as external controls. The numbers below use `v8decision.csv`. Ratios are computed per round before taking the median, so they can differ from ratios of the time columns.

| Workload | Matched Rust ms | K ms | K vs matched Rust [simultaneous interval] | K vs matched checked Rust | K vs ordinary Rust |
|---|---:|---:|---:|---:|---:|
| Retained | 3.737 | 3.638 | −1.43% [−3.86, +0.99] | −0.09% | +0.70% |
| Large | 63.491 | 61.521 | −0.87% [−2.36, +1.80] | −0.81% | +0.28% |
| Grid | 7.414 | 7.484 | +0.83% [−1.98, +3.55] | +0.83% | +1.21% |
| Burst | 3.615 | 3.616 | +1.22% [+0.01, +2.35] | +1.85% | +0.19% |

[observed] The burst against checked Rust remained slower [+0.73%, +2.65%]. The matched Rust self-comparison on burst was +0.10%. The burst median difference was +1.44% over the first 25 rounds and +0.73% over the last 25. The first ThinLTO run varied considerably more. The app link map retained `laser_finish_release` inside the release path even though the small probe had no separate calls. The map rebuild and timed binary have identical text sections. See `stats.log`, `codegen.log` and `layout.log`.

[observed] The stored page slot `Option<(Fragment, Refs)>` is 256 bytes in this build, the same as `Option<(Fragment, u32)>`. A fragment is 248 bytes. Both release enums occupy 32 bytes and both bounded queues occupy 72 bytes before dynamic backing. Reserving a counter bit would shrink the supported range without shrinking the slot.

[observed] The last variant marked all three generated scalar exports for inlining. All were dead in the final burst map. On the four workloads in table order the paired changes versus matched Rust were −0.38%, +1.47%, +1.26% and +0.81%. The interval on large was [+0.31%, +3.85%]. Burst was unresolved [−2.28%, +2.89%]. All four intervals against matched checked Rust included parity. These are separate exploratory runs. Cross-run changes in absolute timings, Rust controls and the trials of several configurations preclude selecting a best time as proof. See `forced-decision.csv` and `forced-map.log`.

[observed] We checked the two most sensitive workloads in longer samples. Each timed process followed an untimed iteration with 180 bursts or ten large layouts. After one warmup round, 21 shuffled rounds included the same Rust binary twice. All three exports disappeared from both K link maps. The paired median and simultaneous intervals below use one-based ranks 5 and 17 for four comparisons. See `steady.csv`, `steady.log` and `steady-build.log`.

| Workload | K vs Rust | K vs Rust with the same checks | Rust self-comparison |
|---|---:|---:|---:|
| Burst | +0.98% [−4.36, +2.19] | +1.19% [+0.71, +5.81] | −1.26% |
| Large | −0.87% [−5.65, +0.52] | −0.07% [−1.01, +1.91] | +0.25% |

[inferred] A faster median on large does not establish a win. Even after eliminating all three calls, the burst missed the checked Rust target. The self-comparison and discrepant short and long runs caution against assigning the whole difference to any one compiler mechanism.

## Panel and author dispositions

[observed] [Astra 6.3](reviews/0035-exact3-release-port.astra.md), [Fable](reviews/0035-exact3-release-port.fable.md) and [Neon](reviews/0035-exact3-release-port.neon.md) independently reviewed two packets. Both rounds covered the complete draft family at that point. They agreed to defer paged batches and owner result records. The second round supported the diagnostic. The revised measurements above include work performed after the reviews. The reviewers did not see or approve the final results.

- [observed] Astra and Neon identified an abandoned-slot risk. The revised prototype installs the payload first. Fable's two-deep test reproduced excessive retained capacity. We preserved the prototypes outside the active emitter. No recovery from partially mutated queues is promised.
- [observed] Astra and Fable found the interval calculation error. Fable and Neon challenged whether a strict upper bound could establish a tie. A repeated Rust invocation can fail this criterion. The conclusion here is insufficient evidence for adoption. A different timing criterion would require a separately specified experiment.
- [observed] Fable and Neon proposed packing the flag. The measured page layout and the full u32 contract rule that out in this port. The new native test exercises reacquisition followed by release before drain, including at maximum count. A second release after reacquisition may legitimately succeed. A duplicate release without reacquisition must leave the reservation intact.
- [observed] All three saw friction in duplicated outcome codes. `LAST` means reserve on defer and destroy on finish. The portable effect report for each of the three exports records no allocation in the IR call graph. The initial generated module separately reported zero of three arithmetic sites Lean-certified. These claims cover different properties.
- [observed] Four `else:` blocks across 21 K examples start with `if`. Only two contain just that branch. The compact reader now suggests the existing nested spelling at the original line. Tests cover both forms of the rejected header, malformed headers and successful formatting and lowering of the nested branch.

[inferred] Keep the diagnostic and regression tests. Keep the ordinary Rust queue and reference implementation in Exact3. A standalone check of the reference code is insufficient to authorize an integrated change. The remaining experiment should compare an idiomatic checked Rust implementation and a matched out-of-line Rust ABI against K, separating status handling, state changes and host bookkeeping. Before adding shared outcome bindings, test whether existing ordinary value returns can express these outcomes clearly and at least as efficiently. Do not shrink the count range, relax the reservation rules or introduce global target flags.

## Single lookup and typed results

[observed] In the next pass over this same section we tested the simpler interface proposed during review. [Reference accounting](../examples/fragment_refs.lsrk) uses the existing record ABI. A deferral returns whether to enqueue, a completion whether to remove, and both include an acceptance bit and proposed next state. Distinct entry point names keep earlier callers expecting incompatible results from linking to these new exports. The host still owns publication and must hold the slot exclusively until it commits or discards a plan. A copied plan cannot establish freshness by itself. Shared outcome constants, owner ABI extensions and changes to the grammar were unnecessary.

[observed] The first record variant used direct field arithmetic. All three arithmetic sites kept their runtime checks. Taking one scalar snapshot of the count, checking its upper bound directly and keeping subtraction inside a positive branch let Lean approve all three sites. The current exports declare both no allocation and no traps. The [CLI regression](../crates/laser-cli/tests/effects.rs) checks cold and warm builds and removes one guard at a time. Both verification and build reject each mutation. The [native test](../crates/laser-emit-c/src/owner_tests.rs) checks unchanged refusals, release before and after reacquisition, terminal states and allocation attempts.

[observed] In the companion `Laser-Release-Study.TXafLK` bundle, `oracle.rs` accounts separately for live holders and a queue ticket using wider arithmetic. It compared the ordinary native archive across all 2³² counts, both ticket states and four operations, including invalid inputs. All 34,359,738,368 single transitions matched. The test rejected a mutation suppressing enqueue. Lean verified the arithmetic sites. Neither test proves host scheduling, reentrancy or the entire optimizer.

[observed] The original release step looked up the fragment to decrement its count, then looked up the same fragment to remove it. The temporary Exact3 adapter now visits an occupied slot once, removing it only when requested. We gave the same helper to Rust. The implementation reviews by Astra and Neon used the same code independently (`panel/` in the bundle). Based on the reviews we injected an interruption before publication at depths 0, 1, 4,095, 4,096, 4,097 and 8,192 and verified that retry queued the ID once. We checked both live counts, retained slots and the page moved to replace a deleted page. The public allocator still treats exhaustion as fatal.

[observed] Timing used the same Apple Silicon machine and Exact3 revision as above. Both languages used the compatible-target ThinLTO setup. The timing experiment explicitly marked the K reference exports for inlining in the generated C. That is an external experiment. The ordinary native build is unchanged. Each round shuffled fresh processes, with an untimed warm invocation in each process, then 50 retained, three large, 25 grid or 60 burst iterations. After one warmup round we took 31 measured rounds per workload. The paired changes use ranks 8 and 24 for simultaneous intervals over each family's eight primary comparisons under independent rounds. The additional comparisons are exploratory.

| Isolated reference changes | K vs shipping Rust | K vs checked Rust with one lookup |
|---|---:|---:|
| Retained | +1.08% [−0.02, +2.05] | −0.99% [−2.29, +0.90] |
| Large | +0.22% [−1.27, +1.14] | −0.08% [−1.88, +2.21] |
| Grid | −0.64% [−2.88, +0.25] | +0.39% [−2.23, +2.49] |
| Burst | −8.74% [−12.42, −5.34] | +1.34% [−1.14, +4.87] |

[observed] With the same K code, changing two lookups to one reduced burst time by 8.63%. Rust with its original checks and one lookup improved by 9.72%. The repeated shipping Rust control differed by −0.66% on burst. The K versus checked Rust difference was +4.31% over the first 15 rounds and −0.43% over the last 15. See `times.csv`, `analysis.csv` and `compare.log`. This supports a change in the number of lookups. It gives no reliable language advantage.

[observed] We then included the K directory, fragment cache and intrinsic cache. The matched control shares all three, substituting the checked Rust reference transitions. Both keep the single lookup, Rust queue and Rust payloads. We reran the isolated variants in the same blocks to check sensitivity. Isolated K burst time was again lower than shipping Rust (−7.91%) and unresolved against checked Rust (−0.44%, interval −2.87 to +2.70). The identical shipping binary run twice differed by +0.98%, +1.84%, +0.12% and +0.64% in table order. Its interval on the large workload spanned −8.56% to +8.77%. The first two comparisons are especially noisy.

| Integrated elapsed time | K vs shipping Rust | K vs checked Rust counts in the same integration |
|---|---:|---:|
| Retained | +1.21% [−7.04, +13.25] | −1.65% [−7.36, +7.78] |
| Large | +1.34% [−4.77, +6.59] | −0.18% [−4.13, +9.99] |
| Grid | +1.91% [+0.26, +6.83] | +0.96% [−1.36, +6.13] |
| Burst | −3.15% [−7.46, −0.67] | −0.08% [−2.97, +1.60] |

[observed] The bundle includes the raw rounds in `integrated.csv`, comparisons in `integrated-results.csv` and seven fresh-process memory observations per configuration and input in `peaks.csv`. Median peak footprint on the large case was 22.80 MiB for shipping Rust, 22.47 for isolated checked Rust, 24.58 for isolated K, 23.16 for the matched integration and 23.08 for integrated K. On burst the respective figures were 10.11, 9.42, 9.14, 11.23 and 9.53 MiB. Process peaks include the host and allocator. The isolated ordinary archive passed 296 Exact3 layout tests with 22 ignored. All nine timed implementations passed the five replay tests and reproduced the observation log and layout outputs.

[inferred] Keep Rust in Exact3. Across both eight-comparison families there are two wins over shipping Rust on burst, one grid regression and 13 unresolved comparisons. No comparison with the equivalent checked Rust showed a reliable win or established parity. Keep the named K results, the guard pattern and the tests as an example. A future change to the page lookup should give the same algorithm to both implementations. Investigate the integrated directory and cache costs separately before attributing the grid loss to reference accounting. The smaller burst time alone does not justify a compiler default or a migration.

[observed] A separate reuse test in `launcher/check.sh` found that the CLI verifies the portable helpers and a scalar adapter with Lean, but both the standalone and TypeScript launchers reject the helpers' certification declarations in [bridge validation](../crates/laser-cli/src/bridge/signatures.rs). Removing just the declarations in temporary controls allowed both executables to run. The measured Exact3 port uses native library bindings. Any future launcher support must check these promises during that build and keep script callbacks outside the certified computation.

## Does a smaller release function help?

[observed] A separate arm64 probe used the same Rust wrapper around each implementation, with the same mutable state and observable result. The wrapper skips queue work and returns a status for the host. We inspected the linked functions, excluding alignment padding. With compatible ThinLTO and the experimental inlining hint, the finish wrapper contained 31 instructions for K and 20 for checked Rust. The acquire wrappers contained nine each. The plan wrappers contained 14 for K and 13 for Rust. These are static counts for the probe. How many instructions run in Exact3 depends on the input and call site.

[observed] Eight ways of writing the K finish guards generated 20 to 23 instructions. Before retiming we selected the 20-instruction version with a separate zero check and a removal flag computed from the proposed count. It uses ordinary K, retains all three arithmetic approvals and passed the exhaustive single-transition oracle and both application replays. Equal counts still leave different branches. See `codegen/step.rs`, `codegen/steps.log`, `codegen/split-next.lsrk` and `codegen/split-next.log` in the bundle.

[observed] The new comparison used the same four inputs, iterations and 31 measured rounds. The eight primary comparisons test the rewrite against the previous K implementation, in isolation and integrated. We corrected the secondary family size during collection before computing results. Two configurations by two Rust controls by four inputs require 16 simultaneous intervals, using ranks 7 and 25. These confidence statements apply per family. They do not account for selection across successive experiments.

| Change in elapsed time | Retained | Large | Grid | Burst |
|---|---:|---:|---:|---:|
| New vs previous K, isolated | +1.86% [−1.14, +5.75] | +2.21% [−4.31, +7.44] | −0.90% [−2.82, +1.41] | +0.42% [−0.76, +2.06] |
| New vs previous K, integrated | +1.29% [−2.61, +5.53] | −2.64% [−6.82, +6.87] | −0.87% [−3.03, +1.24] | −0.27% [−2.92, +1.62] |
| New isolated K vs shipping Rust | −0.47% [−5.98, +4.54] | +0.54% [−11.07, +6.33] | −1.67% [−3.35, +0.42] | −8.12% [−11.30, −5.11] |
| New isolated K vs checked Rust | +0.01% [−4.35, +5.55] | +0.30% [−4.64, +8.56] | −0.54% [−5.53, +2.24] | −0.61% [−2.81, +1.49] |
| New integrated K vs shipping Rust | +1.71% [−4.34, +8.05] | −1.23% [−8.59, +4.37] | +0.57% [−3.28, +2.53] | −2.53% [−5.10, +0.30] |
| New integrated K vs matched counts | +0.09% [−6.12, +7.15] | −0.41% [−7.01, +7.82] | −0.61% [−5.41, +3.51] | +0.34% [−1.72, +2.40] |
[observed] Every comparison of the guard rewrite against the previous version includes zero. Only the isolated burst against shipping Rust excludes zero among the 16 secondary comparisons. In the same order as the columns, median peak process footprint for integrated K with the rewrite was 4.25, 22.36, 4.83 and 6.94 MiB. For the matching Rust counts it was 4.25, 22.97, 5.02 and 6.70 MiB. See `codegen/follow.csv`, `codegen/follow-results.csv` and `codegen/peaks.csv`. The repeated Rust control on the large workload varied from −6.44% to +7.27% at the diagnostic interval bounds.

[inferred] Retain the shorter source with the original guards. Reducing static code size in one wrapper did not establish a speedup in any workload. Keep the rewrite as an experiment. The robust gain remains removing the second lookup. Keep Rust as the application implementation and the single-lookup optimization available to both sides in future comparisons.

[confirmed] Charlie Cheever, 2026-12-12, permits continuing experimental ports after correctness checks and baseline measurements. The fragment release experiment meets that threshold. The grid regression and unresolved comparisons with checked Rust remain open for the subsystem optimization pass. Keep Rust in production until K demonstrates at least parity.

## Guarded field arithmetic

[observed] We repeated the reference-count section using [direct field guards](../examples/fragment_refs.lsrk) under [LLP 0034.007](0034.007-agent-authoring.rfc.md#guarded-record-reads). Each of the three functions used to need a local copy of `refs.count` for verification. Removing the locals took the file from 1,490 bytes to 1,474. The guards, input range, record interface, checked arithmetic and required effects remain the same. The port still needs an exclusive slot and the host commit protocol described above.

[observed] The design panel disagreed. [Astra](reviews/0035-guarded-fields.astra.md) supported a narrow shared transformation. [Neon](reviews/0035-guarded-fields.neon.md) preferred diagnostics alone because miscompilation would affect execution. [Fable](reviews/0035-guarded-fields.fable.md) preferred verifier-only tracking with diagnostics. All questioned the link between proving more sites and beating Rust. The later independent Astra and Neon implementation reviews of the first patch raised missing controls for loops, writes via another parameter, short circuits and slot pressure. Both packets and five responses are in `Laser-Field-Proofs.8iGyFi/panel`. These reviews preceded the final changes.

[inferred] Retain the narrow shared transformation as an experiment. One scalar in the program gives Pilot, Lean and native execution the same value. Verifier-only tracking would need a separate argument that every read still denotes that value. The shared transformation is still trusted. Comparing both backends only after the rewrite could hide a shared mistake. We therefore included the previous compiler as a separate control and kept the diagnostic for unsupported cases.

[observed] Before the change, direct guards passed 0 of 3 arithmetic checks in Lean. Afterward they passed 3 of 3, including kernel replay. A call that could reset the count invalidated the fact and failed `no_trap`. The first revision also changed generated C for an unrelated Ibex header. Restricting snapshots to reads reused for checked operations restored that fixture. The [tests](../crates/laser-cli/tests/effects.rs) now include iteration-local guards, a second mutable parameter and exhaustion of spare slots. Across 76 generated functions and 144 inputs each, Pilot and optimized and sanitized native code agreed with the previous compiler on all 10,944 cases, including 877 overflows. We compared successful returns and both final fields, or the overflow category, and compared site lists between Pilot versions.

[observed] The independent wider-count model matched the new native archive on 34,359,738,368 single transitions and rejected a deliberately incorrect enqueue decision. The four workload outputs and release trace matched the archived Rust results. The isolated arm64 disassembly and exported symbols were identical for the new source, the old compiler with explicit locals, and the old compiler with direct reads and runtime checks. The last control omitted only the unprovable `no_trap` declaration. It retained three emitted checks before Clang optimization. Only the first two variants meet the declared verification requirement.

[observed] On Exact3 `27bcc1cf9f`, we repeated the compatible-target ThinLTO experiment above, including the external inline annotation. The isolated comparison replaces only reference accounting. Integrated K also includes the directory and two caches. Checked Rust uses one lookup with equivalent checks. Matched Rust uses that same reference logic with the K directory and caches. The queue and payloads stay in Rust. Every timed arm is a full host. The comparison measures the port against Rust, without attributing differences between timing sessions to field spelling.

[observed] After one warmup per workload, 31 paired rounds used a randomized order of all five builds plus a second run of the shipping binary. Entries show median paired elapsed time changes in percent with simultaneous 95% intervals across 16 comparisons, using order statistics 7 and 25. Negative values favor K. The shipping repeat differed by +0.19%, +0.58%, −0.20%, −0.50% in column order.

| Compared implementations | Retained | Large | Grid | Burst |
|---|---:|---:|---:|---:|
| K references vs shipping Rust | +1.14% [−0.22, +3.04] | −0.14% [−2.68, +1.62] | −1.16% [−10.16, +3.05] | −9.13% [−12.67, −7.13] |
| K references vs checked Rust | −0.52% [−2.94, +1.66] | −0.19% [−2.29, +1.44] | −1.29% [−6.76, +1.79] | +0.02% [−1.33, +1.37] |
| Integrated K vs shipping Rust | +1.55% [+0.41, +3.50] | −0.65% [−2.60, +1.54] | +1.52% [−3.67, +5.22] | −2.91% [−6.85, −2.06] |
| Integrated K vs matched Rust | −0.13% [−2.69, +1.54] | −1.22% [−4.05, +1.24] | +0.43% [−2.49, +4.04] | +1.95% [+0.14, +3.17] |

[observed] Median peak process footprint in MiB over seven separate runs per workload and build follows. The companion files in `timing/` include RSS, binary sizes, raw timings, per-iteration milliseconds, comparisons between halves of the run and the repeated control.

| Build | Retained | Large | Grid | Burst |
|---|---:|---:|---:|---:|
| K references | 4.31 | 22.78 | 4.75 | 6.69 |
| Checked Rust | 4.42 | 22.36 | 4.75 | 6.70 |
| Integrated K | 4.34 | 21.42 | 4.69 | 6.69 |
| Matched Rust | 4.34 | 21.52 | 4.77 | 6.69 |
| Shipping Rust | 4.25 | 23.03 | 4.77 | 6.69 |

[observed] Of the 16 primary comparisons, two favored K, two favored Rust and 12 remained unresolved. Both K wins were on burst against shipping Rust. Integrated K lost on retained against shipping Rust and on burst against the matched control. The latter difference persisted in both halves of the run (+1.95% and +1.46%). On burst, changing just reference accounting gave −9.13% against shipping Rust and +0.02% against checked Rust with the same lookup count.

[inferred] Keep Rust in production. The earlier single-lookup comparison explains why the shipping baseline alone can mislead. There is no evidence here of a speed advantage from the new spelling. For a separate optimization experiment, profile integrated burst and retained, then test specializing direct and deferred finish calls with equivalent work in Rust. Preserve both guards and the release protocol. Do not infer performance parity from the other 12 intervals.

## Break token ownership

[observed] In Exact3 `27bcc1cf9f`, `layout/api/src/fragment.rs` uses `Interner<Vec<u8>>` to store break tokens. The public insertion API is documented for tests. The callers found under layout are in `tests/fields.rs`. This is a payload ownership trial in the real framework with synthetic inputs. The [K owner](../examples/break_tokens.lsrk) holds the bytes and both indexes, counts references and recycles slots. The scratch Rust adapter lazily creates its session, borrows the input for one call, allocates a returned Vec and converts refusals to fatal errors. Rust still owns the graph, scheduling, original and returned buffers, and session lifetime. No Ibex or garbage collector is involved.

[observed] During one session, equal live bytes share an ID, retired IDs never return, and fresh IDs run from zero through 4294967294. Hash hits compare every byte. Slots store the first eight bytes inline. Each additional eight bytes takes a linked word with a next index. Final release splices a whole chain back to the free list. Every growth that can refuse precedes publication. Free slots, spare words and a larger index can survive a failed insertion. Entries and the next ID must survive unchanged. A trap poisons the host session. A new session starts a new ID domain. The owner binding limits a single buffer to 2147483647 bytes. The Rust Vec API does not carry that restriction. This trial excludes larger inputs and cannot replace Rust.

[observed] In `Laser-Breaks.sdJLX4`, `consumer.patch` replaces only the interner and its clone-out. The 254 passing and 21 ignored tests across exact-layout and exact-layout-block matched. Two added tests passed with original Rust, K and a safe Rust version of the same storage design. A 100,000-operation independent replay issued 12,829 IDs before a final long value. It covered a full 32-bit hash collision, zero bytes, stale IDs, undersized outputs and caller mutation. C ASan and UBSan probes refused each of 17 native growth requests and exercised retry and cancellation separately. All allocations were recovered on destruction. These probes exclude host allocation failures. The first release build approved 34 of 88 portable sites in Lean. It retained 54 native checks. The no-allocation claims cover reads, retain and release inside the portable owner. They exclude Rust allocations and say nothing about semantic equality.

[observed] A plain record with a head and tail was enough to reclaim variable length bytes without nested owning values. The [authoring RFC](0034.007-agent-authoring.rfc.md#arena-loop-bounds) records a proof failure for the natural counted loop. The host needs two calls for copy-out and a RefCell for shared reads. The plain owner binding requires mutable access even for a length query. Current syntactic shorthand handled the helper calls. Simultaneous updates to two fields in the same bucket still required load, modify, store and reload. Making a second snapshot before the first write could undo the first update. The [owner results proposal](0035.001-owner-value-results.rfc.md) does not solve the need to allocate the output. Leave paged borrows and native inlining deferred.

[observed] We measured 128 distinct tokens per job, repeated each insertion, read the bytes, retained references and released them. Integrated jobs use real constraint spaces, fragment insertion, canonicalization and deferred cleanup. A fresh process warmed up once. After discarding round zero we used 31 shuffled rounds on one M5 Ultra with release Cargo and the ordinary K owner archive. Cells give median paired changes in elapsed time with simultaneous intervals using ranks 8 and 24 for eight comparisons. The matched Rust control uses the same algorithm in safe Rust with Vec backing and a single lookup on read. It can inline. Original Rust uses a word hash and retains ownership of the supplied Vec. K copies bytes and hashes each byte. Measurements mix these differences.

| Phase | Bytes | K vs original Rust | K vs matched Rust | Original repeat |
|---|---:|---:|---:|---:|
| Interner | 8 | +16.90% [+9.80, +23.93] | +8.05% [+2.17, +13.84] | +1.25% |
| Interner | 257 | +301.22% [+255.08, +330.65] | −4.08% [−8.83, −0.26] | −1.24% |
| Integrated | 8 | +3.31% [−6.98, +15.90] | +3.13% [−6.03, +10.38] | −0.04% |
| Integrated | 257 | +87.06% [+67.04, +94.80] | +1.45% [−2.69, +4.81] | −2.85% |

[observed] The K session needs 3,264 bytes plus backing. The two sizes needed 6,144 and 71,680 native backing bytes respectively. They retained all of it after drain, requested no further storage on refill, and freed it at teardown. Seven process peaks per variant had medians of 2.77, 2.72 and 2.53 MiB for original, matched and K on integrated short, then 2.88, 2.89 and 2.72 MiB on integrated long. The process measurements include unrelated costs. They cannot establish a heap win.

[inferred] Retain Rust. Test the existing word hash approach on both languages before changing storage or the ownership boundary. Preserve exact equality and include forced collisions, retry, teardown and the cold cost. Consider larger blocks or contiguous storage only after isolating hashing. The synthetic jobs alone cannot establish an adoption case.

## Break token review

[confirmed] Charlie Cheever, 2026-12-12, endorsed ownership of a complete subsystem as the next milestone.

[observed] [Astra 6.3](reviews/0035-breaks.astra.md), [Fable](reviews/0035-breaks.fable.md) and [Neon](reviews/0035-breaks.neon.md) independently received `Laser-Breaks.sdJLX4/panel/breaks.txt` with this research through the first trial and its related RFCs. All recommended keeping Rust. Astra wanted a word hash and internal checks after each operation. Fable wanted longer timed samples and storage controls. Neon preferred moving directly to contiguous storage and shared reads. The panel reviewed the first trial. Subsequent measurements and the decision here are the author's.

[observed] Astra's distribution concern reproduced. Across 128 final buckets, the original generator placed the short inputs in only 14 buckets with a longest chain of 24. It placed the long inputs in 128 with no collisions. In `word/src` the K and matched Rust variants use the low 32 bits of the Exact3 word hash on this machine. Occupied counts rose to 78 on short and fell to 84 on long, with a maximum of four for both. This changes both mixing cost and traversal. Comparing the two K builds in 31 paired rounds, long integrated time fell 26.41% [18.91, 32.51]. With common prefixes it fell 29.38% [13.39, 36.48] and with pseudorandom bytes 23.52% [16.38, 35.79]. The corresponding short direct changes were −28.25%, +12.62% and −2.18%. See `word/summary.csv` and `dist/summary.csv`, using ranks 7 and 25 across separate families of 12 and 24 candidate comparisons.

[observed] The longer follow-up on the original generator froze all three word builds and repeated the original executable. Each fresh process timed repeated jobs, including setup and teardown of each interner. After a short discarded round, 208 process samples ran from 0.949 to 3.369 seconds. Eleven fell below the one-second target. The table gives paired median changes with ranks 2 and 12 in 13 randomized rounds, at least 95% simultaneous coverage across 12 contrasts assuming independent draws. See `long/times.csv`. The identical executable intervals show substantial variation even here.

| Phase | Bytes | K vs original Rust | K vs matched Rust | Rust repeat vs original |
|---|---:|---:|---:|---:|
| Interner | 8 | −18.16% [−23.67, −6.15] | +9.83% [+3.89, +23.42] | +1.70% [−5.81, +10.50] |
| Interner | 257 | +101.49% [+74.10, +119.40] | −9.85% [−21.62, −1.65] | +3.86% [−7.68, +15.56] |
| Integrated | 8 | +5.07% [−2.05, +17.00] | +3.85% [−5.55, +34.91] | +1.56% [−6.67, +10.76] |
| Integrated | 257 | +38.44% [+33.10, +54.38] | +4.13% [−5.48, +13.10] | +1.31% [−4.73, +9.97] |

[observed] `word/memory.log` counts Rust allocator requests net of frees. `word/fail.log` and `word/stress.log` count native arena backing separately. The host already counts the K session. With 10,000 distinct 1,024-byte tokens, outstanding heap requests were 11,298,920 bytes original, 34,472,032 matched and 34,475,200 K. Releasing all but ten left 429,944 original and unchanged amounts in both linked implementations. All three kept the last ten values of the same sequence. All fell to zero after destruction. These are requested sizes, excluding allocator metadata. In the smaller integrated runs, median process peak footprints across seven runs were 2.86, 2.58 and 2.67 MiB respectively at eight bytes and 2.83, 2.81 and 2.83 at 257 bytes.

[observed] Both K versions preserved 254 passing and 21 ignored baseline outcomes plus two passing lifecycle tests. The revised build approved 38 of 95 portable sites in Lean and emitted 57 native checks, eliding 18. The two sets of checks count different things. A mutation removing byte comparison after a hash hit built successfully and failed the collision test. The revised oracle passed 100,000 operations. Another 20,000 mixed operations checked both indexes and every live and free chain after each step. Retry and cancellation passed for each of 17 allocation refusals. Injecting a trap in generated C immediately after a bucket clear during growth, a word write or an unlink write poisoned the owner. Both existing Rust arena aliases refused further reads, insertions and canonicalization. This tests terminal failure under unwinding. The adapter never restarts a session with live references. Bare IDs cannot distinguish a new session, and a caught panic does not roll back the graph.

[inferred] Keep the word hash in the example and the narrow [counted-loop diagnostic](0034.007-agent-authoring.rfc.md#arena-loop-bounds). Keep production on Rust. The 257-byte gap persists across input distributions. The matched implementation shares K's high idle storage costs. Before pursuing another micro-optimization, test storage that can return empty blocks while preserving IDs and recheck both languages. Shared reads, bulk byte operations, field updates, automatic extent proofs and the full storage comparison remain open. The next production workload should exercise ownership through a caller used outside tests, including final edge release and cancellation. No change to the owner ABI or the three release RFCs follows from this trial.

## Constraint space ownership

[observed] Exact3 `27bcc1cf9f` in `layout/api/src/space.rs` uses a normalized value, a caller-supplied 64-bit hash, an index from value to ID, an ID directory and a 64-entry recent cache. `layout/api/src/fragment.rs` acquires an exclusion and a break token for **every** space hold. Each release queues both edges in that order when present, even if the space is still live. The earlier wording about final release alone was incomplete.

[observed] The [K table](../examples/space_table.lsrk) replaced the entire store used by `FragmentArena` in disposable builds. It owns the normalized values, both indexes, the recent cache, monotonic IDs, counts and slot reuse. The unmodified public Rust interner remains available to standalone callers and as a control. The adapter converts all fields to nine u64 words using explicit presence bits, including both optional edge IDs with the full u32 range. Exact3 still supplies normalization and hashing, owns linked objects, schedules their releases, allocates the session and handles terminal errors. A lookup returns a copy to the internal adapter. No Rust mirror, GC or Ibex is present on this path. This changes internal borrowing and does not replace the public borrowed API.

[observed] The first native build rejected a nested plain value in a persistent arena. See [the proposed storage rule](0034.005-layout-and-storage.rfc.md#nested-arena-values). With the prototype the compiled owner has a 96-byte entry and a 12-byte bucket. Lean approved 49 of 85 portable sites. The C build emitted 36 checks and elided 39. The no-allocation claims cover lookups, reads and reference operations inside K. They do not cover growth, session creation, host queues or full functional correctness.

[observed] K labels and record fields express the table without new syntax. The copy, edit and store sequence is error prone when two keys address one bucket or share a predecessor. The call boundary needs an explicit value codec, a two-word edge result buffer, numeric status codes and a RefCell even for read-only lookups. [Named results](0035.001-owner-value-results.rfc.md) could help the edge API. They would still leave the input codec and the borrow question. The codec uses semantic field values and explicit alternatives, avoiding raw Rust padding or enum representation.

[observed] In `Laser-Spaces.3epLLs` the original release suite passed 256 and ignored 21 across exact-layout and exact-layout-block, including doc tests. Adding a per-hold edge test brought original Rust to 257 passes. K and a safe Rust control with the same codec, chain indexes, cache and recycling passed 259 each with the same ignores. The two extra tests compare forced collisions and 100,000 mixed transitions with the original interner plus an independent reference count model. All three builds matched the earlier retained, large and grid canonical byte streams and job counters and the burst release counts. The jobs run the actual incremental engine using deterministic shaping. They exclude rendering.

[observed] The sanitizer probe checked live and free partitions, cache membership, stale IDs, exhausting IDs and references, and cancellation and retry at each of 11 native allocation points. The session required 2,192 bytes. Eight live rows fit inline. At 2,048 live rows the arenas requested another 229,248 bytes, retained after drain and freed on drop. Refilling the same capacity required no new native requests. Failed growth can leave unused capacity, including an unpublished bucket suffix. Retry is supported in the owner. The framework adapter treats exhaustion as fatal.

[observed] Introductory release timings used 17 randomized pairs on M5 Ultra, with ranks 3 and 15 for the paired median change. Negative means lower elapsed time. Eight live rows, recycled 256 times, cost 27.2% less time than original and 42.5% more than matched Rust. One wave of 2,048 live rows cost 10.1% and 39.2% more. Burst cost 8.2% and 9.5% more. Retained, large and grid had intervals spanning parity against both. The matched control can inline the table, uses direct field updates and avoids a dynamic borrow. The median process footprint for burst was 16.89 MB K, 10.32 MB original and 11.93 MB matched across seven runs. Within each arm it varied widely. A longer comparison of the frozen builds is reserved in the plan.

[inferred] Keep Rust. Profile the live reference path before changing the source language. A candidate second pass would separate common ID and count updates from copying the payload, compare it with the same Rust change and check the ABI crossing cost. Preserve full value equality, every edge, refusal before publication, no-allocation certification and the original layout results. Revisit the codec, inlining or storage layout with evidence.

## Constraint space review

[observed] [Astra](reviews/0035-spaces.astra.md), [Fable](reviews/0035-spaces.fable.md) and [Neon](reviews/0035-spaces.neon.md) independently reviewed the same first-pass sources and proposals. All recommended retaining Rust, tightening the private layout experiment and testing the direct and integrated paths again. They did not review the subsequent changes. The packet included the donor programs without the step in `src/patch.py` that replaces their entry points. The actual generated drivers are in `Laser-Spaces.3epLLs/drivers`. They execute one warmup, then time the requested count, checking each result. At nine times the count, internal elapsed time grew by 8.54 to 9.55 times over 18 job and binary combinations. All measured intervals fit the external process clock.

[observed] Two reviews questioned whether burst uses the table. In the instrumented K run, fragment insertion used one default space. Burst did 65,536 retains and 65,536 releases of ID zero. It exercises reference traffic, with no index growth or payload lookups. Retained, large and grid made 6,799, 45,092 and 13,879 lookups with peak per-session populations of 7, 7 and 15. Their drivers did no full ID reads. The counters in `profile.log` only track operations in K. All three builds count host heap requests separately from timing. Burst peaked at 4,938,912 outstanding bytes in K, 4,939,364 original and 4,937,896 matched. It fit inline. These numbers cannot attribute the variable process footprint to a large table allocation. At 2,048 values K needed 231,440 bytes including native backing and its host session, versus host peaks of 1,120,912 original and 221,184 matched. These are requested sizes, excluding allocator overhead.

[observed] The reserved 11 longer pairs on the initial binaries gave a warm change of −29.1% [−39.3, −25.2] versus original and +46.2% [−5.8, +63.8] versus matched. Churn was +6.8% [−46.1, +23.9] and +36.0% [+9.0, +63.3] respectively. All four integrated intervals crossed zero against both controls. Even two runs of the same original binary gave a large-layout interval of −21.3% to +129.0%. The machine was shared. See `timing/long-summary.csv` and `plan.md` for all intervals and the assumptions on pairing.

[observed] Astra's interruption case reproduced in both implementations. A test-only instance hook raised a panic after committing a final release or after queuing the exclusion. A surviving alias observed zero or one queued releases respectively and the break remained held. A separate untimed Rust guard carried the remaining releases on the stack and finished them in order on unwind in both cases. This only covers the two injected gaps. It cannot repair an interrupted enqueue, a failed acquisition or an arbitrary partial graph update. Injecting a native trap during reindex or unlink poisoned the K session and prevented reuse. Discard the affected graph on terminal failure. No guard or hook is in the timed build.

[observed] The [layout trial](0034.005-layout-and-storage.rfc.md#nested-arena-values) now checks offsets and padded records. K passed the shared-predecessor, sparse ID, allocation refusal and poison tests. Moving the edge output after the table write still left a 96-byte store. Moving final retirement into the unlink helper reduced the normal reference write to a single 32-bit store in the linked arm64 code. Lean and emitted check counts stayed unchanged. An additional safe Rust control (`called`) uses out-of-line calls, dynamic borrowing for shared access, checked output buffers and statuses. It still lacks the native session routing, cross-compiler ABI and trap handling. A direct probe by numeric ID with chain fallback was also tried in K and Rust.

[observed] The revised comparison used 21 new shuffled pairs with ranks 3 and 19 for each of 84 comparisons. The table shows paired median time change in percent for the version with separate final retirement (`kcold`), with intervals. Short batches screen candidates. Positive means K took longer. See `revision.md` and `timing/revised-summary.csv`.

| Job | Original Rust | Same design in Rust | Out-of-line Rust |
| --- | ---: | ---: | ---: |
| Eight live, recycled | −36.5 [−42.0, −28.6] | +31.7 [+23.3, +44.6] | +23.7 [+17.3, +44.6] |
| 2,048 live | +0.1 [−11.5, +9.2] | +27.3 [+19.4, +41.1] | +20.2 [+12.2, +35.6] |
| Retained | −0.9 [−9.5, +25.2] | +3.2 [−8.6, +18.9] | −1.2 [−9.9, +15.3] |
| Large | +5.3 [−8.1, +26.6] | +1.4 [−4.5, +16.6] | +3.1 [−5.1, +22.4] |
| Grid | +1.4 [−10.4, +30.6] | +0.7 [−12.7, +19.6] | +4.5 [−4.9, +17.4] |
| Burst | +3.1 [−4.1, +14.9] | +5.3 [−3.3, +13.7] | +2.0 [−1.7, +11.0] |

[observed] All six revised versus initial K intervals include zero. The dense ID probe did not establish a K gain and its burst result was +14.4% [+3.8, +21.2] against original Rust. Median process peak footprints across seven trials of the revised K build were 1.84 MB on the small direct job, 2.46 MB on the larger one and 12.04 MB on burst. The new burst medians for original and matched Rust were 16.04 and 13.48 MB. The ordering changed between trials. See `timing/revised-peaks.csv` for process measurements and `kcold-probe.log` for the separate backing measurements.

[inferred] Keep the smaller reference store in the example for its simpler generated code. No measured speedup over initial K is established. Keep the original Rust backend in Exact3. Matched Rust demonstrates that the small-table win over original Rust is available without switching languages. Forced calls in safe Rust still leave a gap. A replay of actual lookup and reference traces should guide any experiment on shared reads, validated chain bounds, split rows or inlining. Keep the host guard separate until the failure policy covers acquisition, scheduling and all linked owners. For a larger port, exercise the graph and pending queue together, including interruption and drain. No new syntax, shared-read guarantee or cross-owner rollback rule follows from these results.

## Layout lifetime graph

[observed] The [combined owner](../examples/layout_graph.lsrk) replaces the three internal interners and orders all pending work for `FragmentArena` in a disposable copy of Exact3 `b08a67701b`. This revision kept `layout/api/src/{fragment,space}.rs` byte-identical to the last study. The previous port had each Rust caller acquire or schedule dependencies after K had changed a space. The combined owner validates both optional IDs and reference limits before a space hold, then acquires both before returning. Separate byte tables share one implementation and preserve independent monotonic ID sequences. Exclusions encode four signed coordinates and a named side in 17 bytes per rectangle. Empty exclusion sets still return absent. Empty break tokens remain valid.

[observed] A direct release or a release reached by draining the FIFO reserves room for all dependent jobs before decrementing. Refusal may add unused capacity but preserves every hold, the work order and any queued parent. The first dependent release is always the exclusion. Every step spends one unit, including forwarding a task for a Rust destructor. K carries scalar IDs for fragments and lines and a marker for each opaque Rust payload. Rust retains those payloads in FIFO order, normalizes and hashes spaces, executes callbacks outside the arena borrow and owns fragments, children and line tables. The generated private interface trusts this adapter to transfer existing holds. Typed public methods do not prevent misuse of copied IDs. A Rust-side payload failure, a panic inside a callback and a partially inserted fragment are outside the graph transaction. Native traps invalidate the whole graph. The adapter still treats insufficient capacity as fatal.

[observed] In `Laser-Graph.nE1EHG`, original Exact3 passed 257 tests with 21 ignored. Original, matched safe Rust and K then passed the identical 261 with the same ignores. New checks cover duplicate holds, reentrant callbacks queuing more work, equal IDs in separate domains, both explicit and implied references in one fragment, and 100,000 mixed operations against a separate queue and hold model. I corrected the test to compare both sides after the full requested batch and kept one-step order checks. Three incremental layouts reproduced 39,365,906 bytes of earlier canonical output. Burst matched 184,320 operations. The mixed fragment and edge job drained 25,408 in 687 calls.

[observed] [The native binding test](../crates/laser-emit-c/src/owner_tests.rs) forced a refusal with zero or one spare cell for immediate and queued releases, retried and cancelled. The separate sanitizer probe saturated the second dependency, exercised all 15 allocation points in a 1,024-space collision and drain trace, and injected traps after one acquisition, an unlink or one enqueue. Subsequent graph methods rejected reuse. A session occupies 9,776 bytes. The trace retained all 180,160 bytes of requested backing after drain until drop. The first build approved 122 of 227 portable sites in Lean and emitted 105 runtime checks. No claim of graph correctness by proof follows.

[observed] The allocation instrument counts host and native requests together in separate builds. It recorded zero residual requested bytes on every job. Peak requested bytes on the 64-key waves were 28,673 K, 124,808 original and 21,345 matched. On the 2,048-key mixed job they were 1,623,328, 2,499,800 and 1,597,696. The contiguous queue retains high water and growing it can move all cells, unlike the bounded chunk movement in original Rust. This is an independent adoption obstacle. A step limit bounds jobs, not allocator latency or hash-chain traversal.

[observed] A single owner lets the two domains share functions, though every helper must name many separate arenas and scalar fields. Explicit presence bits, status values, FIFO tags, copy-out buffers and dynamic borrowing remain manual at the boundary. See [named results](0035.001-owner-value-results.rfc.md) and the [private storage trial](0034.005-layout-and-storage.rfc.md). No new syntax was needed. Keeping separate K and Rust tag definitions synchronized is the most concerning authoring issue.

[inferred] Test a library change before introducing a language feature. Have one K call execute a bounded prefix of internal jobs, stopping before the first host callback. Return that prefix length or dispatch exactly one host job. Never run past a callback, hide a failed parent, overcharge a budget or let a half-published pair be observed. Reuse a queued parent's cell when reserving space for its children. Compare both changes against corresponding Rust and frozen baselines. Keep the direct release failure contract and challenge this proposal in review.

[observed] In 21 shuffled rounds on M5 Ultra with ranks 3 and 19 for paired elapsed-time change, the 64-key job was −20.5% [−25.8, −16.5] versus shipping Rust and +21.1% [+13.3, +32.1] versus safe Rust with the same data structures. Mixed was +12.2% [+1.7, +21.9] and +27.2% [+21.2, +32.8]. Burst was +26.2% [+19.7, +37.3] and +21.4% [+11.3, +34.0]. All comparisons for retained, large and grid crossed zero. See `plan.md` and `timing/baseline-summary.csv`. K crosses the separate native boundary for every enqueue and drain step. Matched Rust can inline calls and uses normal references, Vec and a lazily boxed byte table. These are end-to-end costs. The differences do not isolate the cost of the language or boundary. Keep production on Rust.

## Layout graph second pass

[observed] [Astra](reviews/0035-graph.astra.md), [Fable](reviews/0035-graph.fable.md) and [Neon](reviews/0035-graph.neon.md) received the same research and proposals. The script assembling the first packet failed at the binding regression heading. That packet contained no implementation appendix. Treat those reviews as design feedback. They identified growth at a full queue, the ownership gap between a marker and its payload, weak causal performance claims, and the risk of explicit tag numbers. All retained Rust. Fable wanted evidence of useful internal runs before committing to prefix processing. I collected that evidence on the second prototype before the comparative timing run.

[observed] The revised design credits a queued parent with its own cell. Until all extra capacity is available it stays at the head. Direct release receives no credit. Drain has a maximum prefix of 256. It returns progress before the next host task or any need to grow after earlier progress. Rust counts exactly the completed steps and calls again if budget remains. The next call sees the same head and can refuse. An actual failed reservation never retries inside the adapter. A callback runs only after dropping the arena borrow. A guard around host payload publication and the entire drain invalidates graph access on unwind, including through aliases. It does not close all other Rust storage operations, break reference cycles in arbitrary callbacks or guarantee safe reentry during destructor unwinding.

[observed] The revised K and matched Rust builds passed 262 identical tests with 21 ignored. The extra test injects panics at six marker and payload boundaries as well as during a callback after a recursive drain. After catch, another handle rejects pending, drain, break read and intern operations. Each counted payload dropped exactly once. The 100,000-step test applies the entire batch to its independent model before comparing because the public API returns only at that boundary. Separate tests compare individual steps. The sanitized collision probe now requested 147,392 backing bytes, retained through drain, in 14 allocation calls. Crediting one cell keeps the peak at 2,048 queue cells instead of 2,049 and avoids one capacity doubling. The revised K build approved 125 of 231 portable sites, emitted 106 checks and elided 61.

[observed] The untimed K trace in `revised/reconciliation.txt` counts calls returning internal work, dispatched host jobs and empty probes, excluding direct releases. The scalar column reconstructs one call per job plus each empty probe from that same trace. The 64-key job took 1,536 drain calls for 12,288 jobs. Mixed used 5,608 calls instead of 25,409. Burst used 123,120 instead of 184,320. All three layout jobs had internal runs of length one. Prefix processing cannot reduce their number of crossings under this division of labor.

[inferred] Keep the named owner result and storage layout proposals deferred. The private step protocol uses a distinct high tag for an internal count, with the receiving adapter checking its range. The protocol still has no automatic consistency check across K and Rust. A future interface should test a stale host against a reordered tag and handle a mixed return safely before replacing the private experiment. The larger remaining obstacle is preserving the original queue's bound on movement and recovery of memory, independently of throughput.

[observed] The second set of 21 paired rounds retained all 18 original executables byte for byte. Against original Rust, revised K took 28.3% less time on edges [−34.9, −20.8], 8.3% more on mixed [−3.3, +18.3] and 31.2% more on burst [+18.8, +40.6]. Against the revised matched Rust it took 17.8%, 26.2% and 32.1% more respectively. Even when Rust backend methods could not inline, K took 14.2%, 25.5% and 16.9% more. The initial versus revised K interval excluded zero only on edges, at −10.5% [−18.8, −3.6]. All three integrated layout intervals included zero against both Rust baselines. Batching, parent credit and the transfer guard changed together. No one cause is isolated by these comparisons.

[observed] A second single-step replay on K and shipping Rust checked the same random decisions after every separate release and queue length inside callbacks. A full FIFO test keeps two one-child jobs ahead of a two-child job, observes two steps of progress with no allocator call, then forces refusal on the next call. An unrelated enqueue also refused. Retry delivered the same parent and ordered children. Changing only the internal completion tag from seven to six broke linkage with a stale generated binding. Rebuilding that binding restored linkage. A separate runtime protocol test caught the disagreement with the handwritten consumer. The [owner emitter](../crates/laser-emit-c/src/owner.rs) binds generated artifacts together. It cannot check a handwritten tag decoder.

[observed] Three waves of 16,385 host jobs, draining to one survivor in each wave, left 524,288 backing bytes even after emptying the FIFO. Refill took no more allocations. The largest growth had 16,384 live cells subject to a realloc. This exceeds the 4,096-record movement bound even though a particular allocator could extend in place. No memory remained after dropping the owner. See `revised/spike.log`.

## Host publication and destruction

[observed] I reproduced an unscheduled cache reference in `NodeCache::store_finished` by giving the queue exactly its 1,024-byte inline capacity and filling all 64 cells. The cache incremented the nonprovisional fragment before the frame's space release refused. No cache entry owned the second reference. Separately, dropping a finished iterator after reacquiring the arena borrow caused a nested enqueue in its destructor to panic. Both are outside the original graph transition.

[observed] The host follow-up splits the mutable borrow of storage, checks the prospective count, completes the graph release and then commits the count through the same fragment slot. A finished iterator drops while the arena is unborrowed. The focused test first required both bad outcomes, then required an unchanged hold count, successful retry, complete drain and successful destructor reentry. The matched control also returns prior progress at a stale child like K and reports invalid on the subsequent call. These host changes postdate the source packet. See `revised/faults.log`, `revised/host.patch` and the complete `host/k.patch` and `host/matched.patch`. Both final adapters passed the same 264 tests with 21 ignored.

## Final host measurements

[observed] In 21 fresh paired rounds the two host corrections and stale-ID control were retested with the same K binary library and rebuilt consumers. The table reports median time per job and paired percentage change with ranks 3 and 19. Negative means K took less time. Every interval comparing corrected K with the prior K consumer included zero. Repeats of the same Rust executable also crossed zero. See `host/timing/host-summary.csv` and `plan.md`.

| Workload | K time | vs original Rust | vs same design in Rust |
| --- | ---: | ---: | ---: |
| 64 keys, 32 waves | 0.499 ms | −23.96% [−26.97, −19.56] | +20.18% [+17.03, +21.86] |
| 2,048 keys with fragments | 0.876 ms | +6.47% [+3.61, +8.34] | +28.09% [+22.00, +45.98] |
| Retained layout | 3.187 ms | +4.68% [+1.32, +9.29] | +2.91% [+0.38, +4.83] |
| Large layout | 57.814 ms | +1.70% [−1.50, +7.11] | +2.94% [−4.43, +6.04] |
| Grid layout | 7.039 ms | +3.78% [+0.08, +6.30] | +2.95% [+0.67, +5.01] |
| Release burst | 4.112 ms | +26.27% [+22.10, +30.62] | +29.72% [+27.42, +31.82] |

[observed] The mixed job peaked at 1,623,360 requested bytes for K, 2,499,800 for shipping Rust and 1,597,728 for matched Rust. Burst peaked at 4,847,776, 4,939,364 and 4,839,232 respectively. Median process footprints for burst across seven trials were 12.01 MB, 9.47 MB and 10.57 MB. These measure different costs. The instrumented allocator counted both native and Rust requests, including the K session, and observed zero remaining after each workload. The probe excludes allocator metadata.

[inferred] Keep the corrected graph for experiments. Retain Rust in production. The same design in Rust beat K on the 64-key job, mixed work, burst, retained and grid in this screen. Large layout remains unresolved. The small-table gain over shipping Rust cannot be attributed to the language. Short batches and noisy differences also preclude adoption.

## Source review and decision

[observed] [Astra](reviews/0035-graph2.astra.md), [Fable](reviews/0035-graph2.fable.md) and [Neon](reviews/0035-graph2.neon.md) independently reviewed the same second packet containing the revised sources, drivers, results and proposals. All three kept Rust in production. Astra supported continued experiments under a terminal failure policy. Fable asked for another host revision and proposed submitting dependent jobs with the next drain. Neon prioritized compiler and interface costs. The fixes to cache publication, iterator destruction and the stale-child control followed that review. The reviewers did not see the final host changes.

[observed] In `host/discard.log`, replaying 1,537 queued parents with reentrant callbacks yielded identical queue lengths and dependency visibility for budgets 1, 2, 3, 37, 255, 256, 257 and the maximum machine word. A separate test caught a callback panic, then caught a second panic when a cache dropped the last fragment reference. An untimed variant (`host/discard.patch` over `host/k.patch`) suppresses this second release if the host transfer was interrupted and the flag can be read. Graph access still fails and the weak storage handle expires when the entire arena is discarded. Both tests ran with and without that change. The two panics were isolated. This does not establish safe cleanup during unwinding, with an outstanding borrow or through a callback cycle.

[inferred] Keep the graph experimental. Next compare a queue with bounded, reclaimable blocks and a checked operation to enqueue a fragment's follow-on jobs together. Preserve callback order, retry semantics and ownership on refusal. Measure queue movement, peak and idle storage, tail latency and crossings on both implementations. A separate Rust library with the same C interface would help distinguish call overhead from code generation. The existing comparisons cannot do that. No compiler, syntax or shared binding change is justified by this run alone.

## Block storage trial

[observed] The combined graph's FIFO retained 512 KiB when idle. A spike could relocate 16,384 live cells. The original limits a growth to a chunk of 4,096 releases. [The private row proposal](0034.005-layout-and-storage.rfc.md#one-private-row-in-blocks) addresses this without moving the queue back into Rust. The other storage, counters, normalization and host callback ordering are unchanged for this comparison.

[inferred] Keep live cells in a dense prefix. A doubly linked queue permits filling a hole with the last live record, repairing its neighbors and returning unused tail capacity. Reserve both children before changing a hold. A queued parent still credits one cell even when its removal would cross a block boundary. Defer the pop until its replacement work is published. A failed reservation may retain unused capacity. Do not consume the parent, publish one child or spend any budget on failure. Compare this approach with keeping one contiguous arena or packing runs, and check for repeated allocation when oscillating at a boundary. A new storage policy must justify its cost independently of any future reduction in host calls.

## Packed release ring

[observed] [Astra](reviews/0035-blocks.astra.md), [Fable](reviews/0035-blocks.fable.md) and [Neon](reviews/0035-blocks.neon.md) challenged the proposed type selector and radix directory. The source packet included Rust's original `Pending` and the adapter operations. The field declaration in the prior adapter makes `payloads` a second `Pending`, so opaque Rust payloads already spill in chunks of 4,096. A plain unbounded payload deque would not meet that contract. The extra `prev` in the dense control fits in existing padding, but rewrites neighbors on individual removals. Moving the last live record to the head's former slot on every consume exercised the dense design in isolation. It also reduces the available prefix when consecutive parents each require another release. Keep it as a control only.

[observed] Instead [LayoutGraph](../examples/layout_graph.lsrk) uses existing K calls, ordinary integer records and one optional [paged owner](0034.005-layout-and-storage.rfc.md#paged-numeric-rows). A run comprises 32 eight-byte rows. Its first word links the neighboring runs. The other 31 contain jobs. The next append position can equal the next removal position on a full or empty ring. Count distinguishes them. Adding one run copies the wrapped prefix of at most 30 jobs. The only requests are for one appended job or at most two dependent jobs. Only zero or one spare slot can trigger growth. All push failures pop the tentative suffix before returning. Removing a parent can supply one of the required cells. After each removal, 62 spare positions guarantee that the run immediately before the reader is empty, even when the read position is inside a run. Removing it can move the last physical run, at most 31 jobs, into the hole. At least 31 positions remain free. This gap prevents repeating a free and allocation on alternating removal and insertion. Opaque markers own no Rust memory.

[observed] The experiment in `Laser-Blocks.qIlPzO` compares both algorithms with ordinary storage and the existing all-paged allocator. The latter also changes every lookup table, forces all checks and supports some shared projections. The only compiler changes are to admission on closed paged owners. The old standalone page loan remains restricted. Both packed builds approved 151 of 282 portable sites. The ordinary backend emitted 131 checks and elided 69. The paged backend emitted 200 and elided none. No result isolates the cost of the checks, queue layout or foreign calls individually.

[observed] Six new adapters, including safe Rust with the same packed logic and safe Rust with separate 256-job deques, passed 264 tests each with 21 ignored. All six reproduced the same 39,365,906 canonical bytes across three layouts. On the paged ring, sanitizer probes checked the five initial allocation failure points, 248 wrapped cases, 32 refusal points under collision, retry and cancellation, link integrity and three injected traps. On 16,385 scalar host jobs the queue peaked at 139,328 requested bytes, retained 2,096 after drain versus 524,288 previously, and released all storage on destruction. The million-job probe peaked at 8,325,264 and returned to 2,096. The largest directory copy there was 16,384 bytes. Fourteen separate million-cycle sawtooth traces made zero to two additional allocations each. These are queue-only figures. Whole-program memory includes the separately bounded Rust payload queue, other arenas and their high-water storage.

[observed] The timing plan and results are in `plan.md` and `timing/blocks-summary.csv`. In 21 fresh shuffled pairs on M5 Ultra, the ordinary ring took 23.0% less time than shipping Rust on repeated edges [−31.6, −15.5] and 18.8% more on burst [+7.2, +31.5]. The other four crossed zero. The paged ring was 10.9% slower on mixed [+1.5, +17.6] and 26.4% slower on burst [+11.1, +45.9]. Its other four crossed zero. Original repeats crossed zero on all six. Both rings lost to the same algorithm in contiguous Rust on edges, mixed and burst. On mixed the requested peaks were 1,270,640 paged K, 1,492,288 ordinary K, 1,466,656 matched Rust, 1,454,400 chunked Rust and 2,499,800 original Rust. The ordinary ring still retains peak storage after drain.

[observed] A direct scalar test uses 98,865 appends and removals per repetition. The original Rust `Pending` extracted with a u64 in place of its heterogeneous 32-byte payload is a scalar algorithm control. Its per-job calls can inline. The paged and ordinary K graph bindings each call across the native boundary once per operation. The paged ring took 1.071 ms versus 0.873 ms for the ordinary ring and 0.413 ms for the same algorithm in contiguous Rust. The paged ring was 22.8% slower than the old graph [+7.9, +28.3] on this narrower job. The median paired difference of ordinary K versus old K crossed zero. Per-operation clock samples often rounded to zero. Treat tails as diagnostic. No direct result isolates the interface cost.

[inferred] The packed ring preserves the public operation vocabulary but asks the author to reason about hidden link words, a split at a wrapped reader, partial growth and two cursors that can coincide. A checked library deque with head retirement would be simpler. Keep the ring as a memory experiment. Retain shipping Rust and defer new syntax, a third allocator, mandatory batching and replacement of the application backend. Consider the opt-in admission change on its independent merit for ordinary private numeric tables and byte codecs. A paired timing screen alone cannot establish acceptable latency.

## Packed ring review and limits

[observed] [Astra](reviews/0035-blocks2.astra.md), [Fable](reviews/0035-blocks2.fable.md) and [Neon](reviews/0035-blocks2.neon.md) independently reviewed the revised experiment and its measurements before the following corrections. All three kept shipping Rust. Their performance objections include the fully paged tables, extra bounds checks and unequal call boundaries. The in-process contiguous Rust ring matches the algorithm of ordinary K. Neither Rust control duplicates the paged allocator or K's binding. No causal attribution or adoption follows from those comparisons.

[observed] After review, the paged emitter rejects a write redirected to a read-only slice, a malformed little-endian read and a mismatched helper argument. The [source tests](../crates/laser-emit-c/src/owner_tests.rs) check rejection reasons for a view field, view return, local alias, derived argument, wrong mode, unsupported helper element and nested direct state. A direct input read retains a shared Rust receiver. A two-run collapse with 31 host jobs followed by one two-edge parent completes with allocation forbidden and separate checks on both children. The sanitizer harness injects two additional traps inside growth and trimming. These checks supplement the earlier three trap sites.

[observed] In `Laser-Blocks.qIlPzO/evict.log`, refusing the next allocation after 248 jobs left the timed host adapter without the cache entry whose last release failed. An untimed correction in `evict.patch` keeps the slot until release succeeds. The focused test checked both behaviors. The corrected adapter passed the original 257 tests with 21 ignored. The separate `discard.patch` experiment still covers only the caught callback and cache-drop case. Neither is included in the performance numbers. Recovery from arbitrary interrupted transfers remains open.

[observed] In `payload.log`, three waves of 16,385 host lists produced 163,850 steps each. The paged build peaked at 2,042,068 requested bytes and retained 135,056 after drain, versus 1,904,120 and 134,340 in shipping Rust. The 2,096-byte idle result applies only to the queue backing. In `spike-large.log`, 16,777,216 jobs returned to that same size but copied up to 524,288 bytes of directory pointers in one growth. Oscillating from 8,126,433 to 8,126,465 jobs and back for 128 cycles caused 256 allocations with a 262,144-byte directory copy each cycle. A bound on moved jobs does not bound metadata movement or latency.

[inferred] Keep the opt-in compiler experiment and defer replacement. To test call overhead, give optimized Rust the same out-of-line boundary and storage policy. Try submitting dependent releases together in both languages without moving a callback or spending a budget on refusal. Compare the integrated cost, peak and idle memory and large growth events. Keep all safety checks until a proof covers their elimination. A checked queue abstraction and exhaustive small-state comparison remain open.

## Fragment reference owner

[observed] The previous graph ordered releases, but the count still lived beside each Rust fragment. The original Exact3 at `b08a67701b` in `layout/api/src/fragment.rs` assigns monotonic IDs in three insertion paths, increments in child lookup and cache insertion, and spends a reference through direct release, queued release or direct chunk processing. A last release stays counted until serviced. The four inline child references in `layout/api/src/child_list.rs` become independent jobs. Shared chunks instead keep their own release cursor. Receipt traversal reads the fragment through the first tuple field.

[inferred] Replace the second tuple field with an opaque slot. K allocates both a monotonic ID and a reusable slot, keeps the count and a bit for a deferred final release, and rejects stale ID and slot pairs. No parallel Rust count. Reacquiring before drain increases the count without cancelling the deferred job. A direct edge cannot spend that job's reserved reference. Keep fragment payloads, chunk cursors, callbacks and their destructors in Rust. Store free links only in zero-count slots. Measure the extra table including storage after drain.

[inferred] Distinguish a deferred final release, an inline child and the child of a chunk. For queued work, return the ID without consuming the head. The host reads its payload and calls finish with an ordered description of the successors. Check origin and queue head again. Reserve enough space for the entire sequence before changing a count or consuming a queued item. A last release schedules the space, explicit exclusion and token, lines, then at most four inline children or a marker for the chunk cursor. Queue order and drain budgets remain observable through reentrant callbacks. The surrounding host transfer must terminate on interruption between the native transition and payload publication. Check a refused final enqueue through cache eviction. Failed multi-step insertion and unwinding through arbitrary destructors remain separate concerns.

[inferred] Compare shipping Rust, the previous graph, safe Rust with the same slot and queue checks, and ordinary and paged K. Include isolated reference transitions and the six integrated jobs, memory and retirement, stale IDs, overflow, multiple queued mentions of the same child and refusals near physical growth. Do not infer parity from a noisy tie. Revisit the [owner result proposal](0035.001-owner-value-results.rfc.md) with the source in hand.

## Fragment tickets and publication

[observed] [Astra](reviews/0035-holds.astra.md) and [Neon](reviews/0035-holds.neon.md) challenged the chunk cursor, credit and cache publication. [Fable](reviews/0035-holds.fable.md) identified a duplicate release that a deferred bit could miss. In `Laser-Holds.JrEYz4/first/refusal.rs`, a parent transferred its only child's last reference to the queue, then a direct release was accepted again. Queue length grew from two to three. The first build passed its positive workloads despite this error.

[observed] The revised [K owner](../examples/layout_graph.lsrk) uses a ticket count per slot. A ticket is a reference already assigned to one queued release. Direct release requires more live references than tickets. Completion spends one of each. When a release enqueues children, K validates both ID and slot and counts duplicate uses against the same available balance before any write. For a chunk, the next cursor also needs a ticket and precedes the current child's successors. A continuation and four inline children may even name the same target. A step can publish up to nine jobs using one head credit and at most one additional run. A returned fragment ID is a peek under the host's existing exclusive storage borrow. The host cannot run a callback between the peek and the finish. The internal interface trusts its caller to supply the right successor description once. Consecutive identical jobs have no unique serial. It does not distinguish an arbitrary replay outside this discipline.

[observed] The Rust adapter stores only a slot with each fragment. It asks K for the ID, count, retain, direct release and finalization. It preserves the payload cursor until K commits, publishes that continuation before any new chunk marker, then removes the fragment only on the last reference. It reserves up to three jobs before replacing a cache entry to cover the two frame edges and a displaced fragment. If a panic interrupts an insertion or drain, the transfer guard prevents subsequent graph calls. A refused K operation which could be retried in isolation may still end the host session. Rust owns unscheduled child references and shared chunk storage. No guarantee covers a caller discarding an arbitrary live reference it does not own, all other host requeues, callback cycles or destructor panics during unwinding.

[observed] At Exact3 `b08a67701b`, ordinary K, paged K and contiguous Rust with the same ticket and slot rules each passed 269 tests with 21 ignored. All three reproduced the shipping one-step reference trace across lists of 1 to 1,025 children and 39,365,906 canonical bytes from three layouts. This trace includes repeated IDs, reacquisition and a nested callback drain. New tests cover four interruptions between native and host publication. A separate allocation failure test left the old cache entry and both counts intact with two free cells when three were needed. Retry succeeded. The [binding tests](../crates/laser-emit-c/src/owner_tests.rs) reject overcommitted and stale keys in both storage modes. The paged sanitizer harness tested 19,840 rotated cursor cases, including 8,928 forced refusals with retry and exact queue comparison. It also checked ID exhaustion and count overflow. These are finite tests.

[observed] In `payload.log`, after three waves of 16,385 fragments and 32,770 jobs each, the third peak and idle requests were 4,610,256 and 207,040 bytes in paged K, 4,801,752 and 535,768 in ordinary K, 4,924,248 and 658,264 in matched Rust, and 4,926,052 and 135,588 in shipping Rust. All had zero residual requested bytes after destruction. K reuses free slots but retains the high-water storage of the reference table. The earlier reduction for an empty queue cannot be extended to the entire graph.

[inferred] A different design could move the last live claim into a retired slot and send a relocation back to the host for one mapping update. That would add a lookup, stale-slot risks and a second publication step. Compare with keeping the count directly in the host page or explicitly retiring an entirely idle table. Avoid an unbounded sweep on a single release. Keep Rust until interrupted ownership transfers, memory growth and performance have been addressed.

## Cost of owning the counts

[observed] In `Laser-Holds.JrEYz4/timing/holds-summary.csv`, 21 paired rounds with shuffled invocation order and a discarded warmup on M5 Ultra give the following median elapsed time differences. The intervals use ranks 3 and 19 and leave parity unresolved if they include zero. All six repeats of the shipping control crossed zero. Ordinary K took 23.0% less time on edges, 3.6% more on mixed, 7.6% more on retained, 4.8% more on grid and 35.8% more on burst. Large crossed zero. Paged K took 11.1% less time on edges and 5.3% to 49.0% more on each other workload. Both were slower than equivalent contiguous Rust on all six. That Rust control itself spent 8.6% more time than shipping Rust on burst [+1.9, +14.6]. Relative to the preceding graph, burst took 10.9% longer in ordinary K [+8.7, +13.9] and 13.4% longer in paged K [+8.8, +20.8]. These differences include host corrections and new checks. The repeated-edge job creates no fragments.

[observed] The isolated test in `timing/direct-summary.csv` created and removed 65,536 claims in four waves with 147,456 jobs. Median elapsed times were 1.295 ms in contiguous Rust, 1.368 ms in separate non-inlined Rust C-callable functions, 2.372 ms ordinary K and 2.685 ms paged K. Against the separate functions, ordinary K took 72.5% longer [+55.3, +93.0] and paged K 90.7% longer [+67.3, +129.4]. This control excludes the payload pages. It preserves more than just individual thin transition functions behind its boundary. Neither the number of arguments, the session protocol nor the allocator is held identical to K. The results do not isolate one cause.

[inferred] Retain the ownership regression tests. Keep shipping Rust. Before adding a new allocator or widening the language, inspect the compiled path for avoidable work on each reference call. Try eliminating redundant state arguments, lookups and round trips while preserving terminal failure behavior and one-step ordering.

## Fragment review and follow-up

[observed] In the second independent review, [Astra](reviews/0035-holds2.astra.md), [Fable](reviews/0035-holds2.fable.md) and [Neon](reviews/0035-holds2.neon.md) all opposed adoption. The revised packet included the ticket correction, the research, both proposals and the original comparison. The following experiments came after that packet.

[observed] In `Laser-Holds.JrEYz4/coincident.log` the sanitizer harness now also covers the continuation and four inline edges all naming one fragment. All 2,480 combinations of head and spare capacity refused with four holds, accepted with five after any necessary retry, and rejected an extra direct release. In `oracle.log` each of the two K backings and matched Rust agreed with a model of distinct outside and queued holders. It tried all seven-action sequences of retain, direct release, chunk transfer, finish and finish with a same-target continuation, starting with one external or one inherited inline hold. The 156,250 histories per build include invalid requests and end with a drain. This checks one fragment after setup and does not verify the adapter's choice of owners.

[observed] In `interrupt.log`, removal of the sole column owner, bulk eviction and cache destruction could lose the only owner on allocation refusal. A refused iterator's destructor also ran while unwinding under the mutable borrow. The control probed that conflict without causing a second panic. In `interrupt.patch` the host closes the graph on interrupted publication, and releases a rejected iterator outside the borrow before raising the error. The test now actually reenters from that destructor. Cache eviction with a live owner can still retry.

[observed] `conflict.patch` adds a handle to the existing failure flag on the shared storage, outside the borrow. Dropping a cache with potential owners under a conflicting borrow closes the graph. The standard-library build also closes it during unwinding. The guard deliberately sacrifices further use of the graph even if that panic was unrelated. In `conflict.log` 271 tests passed, 21 ignored, including two added tests of occupied and empty caches, aliases and interruption during unwind. These follow-ups were tested on the paged adapter separately from timing. They do not establish recovery, arbitrary destructor safety, or behavior in a `no_std` build.

[observed] The [inlining trial](0035.002-native-boundary.rfc.md#generated-owner-methods) helped the ordinary isolated job but left all twelve integrated comparisons unresolved. Of the isolated job's 147,456 steps, 65,536 were space releases. In `guarded.log` the pinned arm64 Rust build used 248 bytes for `Fragment` and 256 bytes for the actual optional page slot with any of a u32, a claim index or two u32 counts. Storing both counts beside the payload need not enlarge the slot on this build. Matched Rust took 8.9% longer on burst than the preceding Rust graph [+4.5, +14.4]. Both experiments include adapter changes. Neither isolates the cost of indirection.

[inferred] Keep the checked table as a reference for the next comparison. Cross page-local and separate counts with K and Rust, holding host guards, ticket checks, one-visit completion, queue ordering and the calling convention fixed. Distinguish K computing transitions over host storage from K owning the memory. Use both a fragment-only workload and real burst, then rerun all integrated jobs. Independently test fusing creation with acquiring the space, reserving before either mutation. Avoid attributing the remaining difference to a single compiler feature. Keep the [typed interface and failure distinctions](0035.001-owner-value-results.rfc.md#fragment-release-decisions) open before expanding this protocol.

## Counts in the fragment page

[observed] At Exact3 `b08a67701b`, the next experiment crossed a 256-byte page slot carrying both reference counts with the same slot carrying a checked table index. A second axis selected the [K decisions](../examples/fragment_counts.lsrk) or equivalent Rust. K still issued monotonic fragment IDs, managed the spaces and release ring, and ordered the successors in its graph variants. The storage of counts, either a page or a reusable table, was in Rust for all variants. The same host checked lookups, maintained the three publication guards and performed synchronous payload transfers. This measures where to put the counts while retaining K policy. It does not establish native K ownership of the page allocator or callbacks.

[observed] In `Laser-Counts.rPuGc8/src/owner.rs` one directory visit locates a retiring parent. The saved location is checked against the page number and occupancy at commit. A location never survives a structural change. Only the last reference requires looking up inline children. A continuation targeting the current fragment spends a remaining unticketed hold. Up to five writes are staged by fragment identity, combining repetitions in a private array. No updates are visible until the graph accepts the description at its head and reserves the entire queue expansion. Store output is still trusted. There is no general transaction or protection against a replaying host. The release profile aborts on panic. Interruption probes use Rust's unwinding test harness.

[observed] In `Laser-Counts.rPuGc8` the three letters of a build name identify the count transitions (k or r), the graph (k or r), and page or table storage (p or t). The full K and Rust builds each ran in both layouts. Two page builds crossed the transition and graph languages. All six passed 271 tests, 21 ignored, including the reference trace and interrupted transfers. The two K layouts also passed 65 instrumented library tests each. The five-reference probe challenged an incorrect origin, insufficient holds and a refused allocation before retry. The four decisions agreed with an independent model over 262,144 inputs including malformed states and values near the u32 limit.

[observed] The first comparison used locals and the prior compiler to keep the storage trial independent of the new [field guard experiment](0034.007-agent-authoring.rfc.md#paired-field-guards). The latter removes six locals. Generated record bindings already carry the proposed next counts, validity, enqueue and retirement by name. The queue's nine positional parameters still carry several flags and IDs. An extra host lookup is no longer necessary to retrieve a child slot for a surviving hold. The [owner boundary](0035.001-owner-value-results.rfc.md#fragment-release-decisions) remains a source of coordination errors.

[observed] The third wave of 16,385 fragments finished with 273,584 requested bytes live for K in the page versus 666,832 for K using the table. Matched Rust held 265,032 versus 658,280. Both saved 393,248 bytes and returned all measured allocations on drop. Shipping Rust retained 135,588. The table uses a growable Rust vector in this experiment, so comparisons to the previous K table do not isolate layout. See the per-build `*-payload.log` files and `plan.md`.

## Placement timings and attribution

[observed] In `Laser-Counts.rPuGc8/timing/summary.csv` the 31 measured rounds on M5 Ultra used a shuffled order after a warmup. The numbers below are median paired changes in elapsed time, with empirical ranks 5 and 27 as bounds. Each repeated baseline covered zero. The isolated workload used Exact3 pages and fragments with a simple private work vector. It performed 65,536 creations, 21,848 extra retain/release pairs and 81,920 completions. It omitted space, parent-child, callback and native queue work.

[observed] Putting counts beside the payload saved 21.8% [20.1, 24.2] on that workload in K and 23.9% [21.3, 26.2] in equivalent Rust. On burst, the savings were 5.3% [2.8, 7.7] and 7.2% [5.4, 9.4]. All other integrated placement comparisons included zero. The K page build still took 15.0% longer than Rust on the isolated workload and 30.2% longer [28.3, 34.4] on burst. Against shipping Rust it was faster on edges that create no fragments (−20.5%), slower on mixed (+4.4%), retained (+6.8%), grid (+5.8%) and burst (+38.9%), and unresolved on large (+5.2%, [−0.4, +9.2]).

[observed] On burst with page storage, switching only the count transitions from Rust to K added 4.5% [2.7, 7.8] with the Rust graph and 5.1% [1.6, 7.1] with the K graph. Switching only the graph from Rust to K added 24.3% with either transition language. This includes storage for the queue and spaces, different code generation, the session checks and the call boundary. It does not isolate foreign call time. The actual Rust page variant with this protocol took 5.8% longer than shipping Rust.

[inferred] Keep the page placement for further experiments, the standalone table as a reference, and Rust in production. Try the [combined insertion](0035.002-native-boundary.rfc.md#combining-operations) in both languages before considering a specialized compiler optimization. Keep invalid states, queue order, callback boundaries, and budget accounting visible.

## Counts review and repairs

[observed] [Astra 6.3](reviews/0035-counts.astra.md), [Fable on the Anthropic plan](reviews/0035-counts.fable.md) and [Neon via OpenRouter](reviews/0035-counts.neon.md) independently read the same pre-repair packet. All favored the page placement for experiments. Fable and Neon asked for an equivalent Rust graph behind the same session boundary. Astra prioritized the [combined insertion trial](0035.002-native-boundary.rfc.md#combining-operations), already underway. The reviews cover the proposal, implementation and initial results. They precede the new tests, the repairs and the combined insertion results.

[observed] Both of Astra's host cases reproduced in `Laser-Counts.rPuGc8/control`. When a callback filled the ring and requested another turn, refusal dropped the iterator during unwinding with storage still borrowed. The destructor probe recorded this state without inducing a second panic. The revised adapter resubmits through the same path as the first submission. The destructor successfully queued more work outside the borrow, before unwinding. The enclosing drain closed the owner and all aliases. The iterator was destroyed once.

[observed] The second probe forced a terminal native error immediately after a successful enqueue, setting the real session failure bit. In the control a Rust alias still accepted a local retain. The revised adapter guards the native call with the shared failure flag. A normal return ends the guard before the adapter interprets capacity refusal. In the test harness an interrupted publication closed the aliases. A refused reservation preserved the final reference and a retry released it once. Both control and revision ran 68 library tests with different expectations for the two defects. This distinguishes interruptions under test unwinding. The release build still aborts on panic.

[inferred] Treat the page-local counts as certified arithmetic decisions applied by a trusted host. Rust still combines repeated targets, stages the writes, stores fragments and runs destructors. Keep the published [owner result proposal](0035.001-owner-value-results.rfc.md#fragment-release-decisions) in Draft. A complete independently usable K subsystem still needs a checked way to express that commit and the nine-argument completion description.

## Requeuing after a callback

[observed] The repair reused the checked path for initial submission. The resulting build (`revised`) made 492,485 graph method calls on burst. The pre-review build had made 443,333. All 49,152 additional calls reserved a queue position before requeuing a live iterator. The repaired K build took 29.2% longer than equivalent Rust and 42.5% longer than shipping Rust on this run. Several comparisons on other jobs had broad intervals. See `Laser-Counts.rPuGc8/revised/timing/summary.csv`.

[observed] The second repair (`marker`) used the existing fallible append. The caller keeps the iterator until the append reports success. A refused append drops the borrow before calling the destructor, with a transfer guard still active. A successful append stores the payload before disarming the guard. The same transformation in Rust uses the checked ring reservation directly inside its append operation. The K build made 439,237 graph method calls on burst including 53,248 marker appends, with zero separate reservations. Both repairs made 174,768 count calls. Instrumented builds counted method entries outside the timings. There was no change in the measured idle bytes.

[observed] Both final adapters passed 271 tests each including all 257 passing tests from the unmodified Exact3 run. The existing 21 ignored tests stayed ignored. The single-append K build passed all 68 tests in the instrumented library run. Retained, grid and large matched the 39,365,906 canonical output bytes in total. The four remaining jobs matched the expected vectors. The replay used an archived copy of Exact3. The repository's checked-table [example](../examples/layout_graph.lsrk) remains the reference for its owner regression tests. The paired K source and integration patch for this experiment are `revised/generated/layout_graph.lsrk` and `marker/kkq.patch` in the evidence bundle.

[observed] In `marker/timing/summary.csv`, comparing the single enqueue with the first repair on burst gave K −1.88% [−3.64, +0.024] and Rust −3.11% [−8.29, −2.09]. All other single-enqueue comparisons against the first repair included zero. The 31 paired rounds used the same two reserved builds and the same original executable as the `revised` trial. All repeat controls covered zero. The ranges are pointwise ranks 5 and 27.

| Workload | Single enqueue K vs equivalent Rust | Single enqueue K vs shipping |
|---|---:|---:|
| Burst | +30.3% [27.7, 31.8] | +39.2% [37.7, 40.7] |
| Mixed | +29.8% [27.6, 33.5] | +5.2% [2.3, 8.8] |
| Retained | +3.4% [2.2, 5.6] | +6.6% [4.9, 10.2] |
| Grid | +3.8% [0.9, 6.0] | +5.4% [3.2, 7.9] |
| Large | +1.4% [−1.3, 4.8] | +3.9% [1.1, 6.4] |
| Edges | +20.7% [17.4, 23.2] | −18.9% [−21.8, −16.4] |
| Insert (diagnostic) | +30.6% [22.9, 50.1] | +43.8% [41.4, 64.5] |

[inferred] Keep the single enqueue as the experimental baseline. It expresses acceptance in one call and preserves the ownership tests. A K speedup remains unresolved. Keep Rust in production. The edges result illustrates why both controls matter. Equivalent Rust wins there even though K beats the shipping version. Test [Rust through the same boundary](0035.002-native-boundary.rfc.md#combining-operations) before optimizing the compiler around the number of calls. The next ownership question is whether K can stage a bounded set of repeated child updates and commit them with the queue, leaving callbacks and storage under explicit host control.

## Bounded fragment completion

[observed] The next port replaces Rust's staging of child assignments in `Writes::stage`. A continuation can target the same ID again. Up to four inline children can also name it. The [K helper](../examples/fragment_batch.lsrk) sees the head and up to five more occurrences, each with an ID, reference count and assigned ticket count. It calculates the final ticket values in six local words. The assignment uses one live unticketed reference per occurrence. Consuming the head reduces both counts by one, preserving availability even if the next target is the head. Each duplicate must carry the same initial snapshot. Every duplicate receives the same final values.

[observed] In `Laser-Batch.0rF8KE/src/complete.lsrk` the K queue checks the front ID, origin and shape, and derives retirement from the supplied counts. It reserves capacity for all successors before consuming anything. Rejection, insufficient holds and capacity refusal leave both rows and queue unchanged. Once accepted, K emits the continuation first, then the space, optional edges and inline children in FIFO order, and writes the planned rows back to caller scratch. Rust still predicts which edges to gather, supplies the original counts, holds exclusive access, commits the page writes and removes a retired parent. A trap during publication still closes the session. Neither a lying caller nor arbitrary replay of valid-looking rows is supported. The standalone `settle` entry omits the queue and requires its caller to own capacity.

[observed] The standalone module built with `certify no_alloc`. Lean approved 21 of 39 sites, with 18 runtime checks emitted. The complete graph produced 187 approvals out of 349, with 162 checks emitted. A first spelling with `rows.len/3` in a counted bound failed the cutpoint check. Naming that bound worked. A [slice conversion](0035.001-owner-value-results.rfc.md#borrowed-rows) then exposed a separate error in the C emitter. The public example uses a normal synchronous edit borrow, local fixed storage and existing K syntax.

[observed] `model.log` covers 95,576 input cases against an independent map of counts, including inconsistent snapshots, head reuse, underfunded duplicates and integer limits. It also exercises a live generated session against the same model, conditional on graph shape, and 130 origin and flag cases. Both native K and the [Rust boundary control](0035.002-native-boundary.rfc.md#same-session-control) passed. These tests did not prove the transactional protocol. For example, the session tests check successor count and first continuation. The original Exact3 trace and interruption tests remain necessary.

## Bounded completion results

[observed] The paired run on the M5 Ultra used one warmup and 31 shuffled rounds per workload. The table reports the median paired change in elapsed time and ranks 5 and 27, in percent. Negative values favor K. These are pointwise intervals assuming independent rounds. See `Laser-Batch.0rF8KE/timing/paired.csv` and `timing/summary.csv`. Every shipping repeat interval included zero. No production change was made.

| Workload | K vs equivalent Rust | K vs shipping Rust |
|---|---:|---:|
| Edges | +19.0 [14.9, 22.5] | −20.7 [−25.5, −18.1] |
| Mixed | +30.5 [26.3, 33.1] | +6.4 [3.8, 10.7] |
| Burst | +29.2 [26.4, 32.8] | +46.1 [42.9, 49.2] |
| Retained | +6.6 [4.1, 10.7] | +9.9 [7.3, 15.1] |
| Grid | +3.3 [0.7, 5.7] | +5.9 [1.4, 8.8] |
| Large | +1.7 [0.1, 5.2] | +5.1 [−2.0, 11.0] |

[observed] In isolation, 32,768 settlements took 469 µs in K and 279 µs in direct Rust. The paired penalty was 65.1% [59.7, 76.3]. Neither made a measured heap request. This comparison includes a standalone external call for K and allows Rust inlining. The artificial mix includes a quarter refusals. Insertion alone cost 28.2% more than equivalent Rust and 42.9% more than shipping. Neither insertion nor edges called completion.

[observed] Each of five experimental builds passed 271 release tests, sharing all 257 pristine passes and 21 ignored tests. Shipping with harness checks passed 262. Each matched all seven outputs and 39,365,906 bytes across three retained dumps. Burst peaked at 4,585,648 requested bytes in K, 4,577,096 in equivalent Rust and 4,939,364 in shipping Rust. The third payload cycle held 273,584 bytes idle in K, 265,032 in equivalent Rust and 135,588 in shipping Rust. The probes returned to baseline after destruction. They exclude stack space and allocator overhead.

[observed] Compared with the previous single enqueue build, graph call counts stayed fixed. Separate count calls fell from 174,768 to 109,232 on burst and from 266,525 to 161,489 on large. Burst took 5.2% more time [2.1, 7.3] with K staging and 4.6% more [0.6, 7.4] with the corresponding Rust change. Retained took 2.4% more [0.6, 8.2] with K. No primary workload showed a clear K improvement against its prior version.

[inferred] Keep the earlier single enqueue for performance comparisons and this version for ownership experiments. The new boundary moves more responsibility into K. It still requires Rust to gather and publish values under exclusive access. It has not earned adoption. The data do not distinguish gathering cost from extra passes over the rows, status checks or different optimization opportunities.

## Bounded completion review

[observed] [Astra 6.3](reviews/0035-batch.astra.md), [Fable](reviews/0035-batch.fable.md) and [Neon](reviews/0035-batch.neon.md) independently reviewed the same proposal, sources and timings. Astra and Fable supported further ownership experiments. Neon opposed advancing the new interface. All three questioned interruption coverage and the Rust comparison. The packet omitted the enclosing drain guard. The review took place before the following follow-ups.

[observed] In `Laser-Batch.0rF8KE/kkq.patch`, `drain` opens a transfer before taking work and finishes it after `release_one` returns. It spans the queue commit, the page writes and retirement. The new `src/scatter.rs` probe stops execution after each of four writes. In all cases aliases rejected further work and the store was released. All 69 fault-build tests passed. The profile before this added test already ran the Exact3 trace and interruption tests. A direct call to the private helper outside the drain needs equivalent protection.

[observed] The sanitized `src/wrap.c` probe checked every cell in a wrapped FIFO. An origin-10 job produced nine successors, including five claims on one ID and distinct auxiliary IDs. Eight free cells sufficed without allocation. With seven free cells an injected growth refusal preserved the queue and rows, and retry succeeded. An injected trap just after consumption poisoned the native session in both configurations. The expanded model also completed a real origin-9 child and consumed its deferred list marker. `src/abi.py` now checks the five Rust adapter edits and three reserve conversions. Regeneration reproduced the measured adapter byte for byte.

[inferred] No claim of trap-free commit follows from these tests. K checks the supplied state. Rust still vouches for the initial counts and must respect exclusive publication. Invalid input carrying several errors may return either the malformed or insufficient-hold status, whichever check rejects first. Both preserve the inputs. One exhausted target suffices for the latter. The experimental host panic text “duplicate target” is too specific. Use “target lacks a hold” in any successor. Keep the [typed row proposal](0035.001-owner-value-results.rfc.md#borrowed-rows) in Draft. Positional triples, adjacent numeric arguments, ignored boolean results and flag arithmetic all cost readability.

[observed] Untimed counters in `kkq-widths.csv` showed that burst and mixed passed one row on every completion. The retained, large and grid workloads passed either one or two. No integrated driver exercised three through six rows. The [follow-up control](0035.002-native-boundary.rfc.md#standalone-control) therefore separates a synthetic stress case from the observed widths. Neither implementation establishes performance parity. Keep the cross-language inlining and proof-cost questions open.

## Checked stride experiment

[observed] `Laser-Settle.6hqxyU` keeps the plan, traces, both generations of source, commands, review packet and paired measurements on the same Exact3 revision. Instrumenting the previous K graph twice produced 140,097 identical ordered completion records per pass. Every two-row event had distinct IDs. The previous synthetic pair repeated the head. The new [planner and publisher](../examples/fragment_batch.lsrk) handle the common widths directly. A repeated head still takes the full planning path. The equivalent Rust control received the same specialization. Rust holds the pages, supplies the snapshots and still publishes them. Duplicate IDs receive identical counts, potentially through repeated stores. The experiment does not demonstrate unique physical writes per ID.

[observed] On the final standalone source the old checker accepted 46 of 49 sites. With the [stride rule](0035.002-native-boundary.rfc.md#checked-strides), all 49 passed with zero emitted checks. The earlier standalone implementation had 21 of 39. The source rewrite and proof change are separate. The integrated owner retains 142 runtime checks with 217 of 359 sites approved. Neither result proves application semantics or the native compiler. See [the changed result experiment](0034.010-rust-authoring.research.md#a-one-line-change).

[observed] [Astra 6.3](reviews/0035-stride.astra.md), [Fable](reviews/0035-stride.fable.md) and [Neon](reviews/0035-stride.neon.md) independently reviewed the same pre-timing draft. We specialized publication, checked its boolean and the graph queue operations, compared precise errors against the previous algorithm, and expanded the model to independently varying snapshots. The two graph implementations each passed 143,529 cases plus 130 flag cases. Six sanitized wrapped-queue tests covered allocation refusal, full FIFO order, a trap after consumption and injected false publication. An unexpected internal refusal after queue mutation reports fatal status 5. The surrounding Rust transfer guard abandons the store on panic. Raw callers must discard it themselves on that status. An actual native trap poisons the session directly. The fault suite passed 69 tests.

[observed] The checker rebuild passed its proof and file-size tests after moving [site lemmas](../lean/LaserCheck/LaserCheck/ExprSites.lean) out of the expression proof. `proof/Counter.lean` checks 15 direct examples, including omitted, swapped and malformed certificates. `proof/native.py` exercised both checkers under one compiler on the same cache, changed a private body while preserving the approval count and compared clean and warm builds. The [post-verification hash](../crates/laser-sunfish/src/ir_hash.rs) already records the checked disposition of each binary operation. The toolchain and compiler sources enter the cache version. We retained that design. [Checked hits](../crates/laser-sunfish/src/lib.rs) now validate object bytes and reject malformed metadata. The existing cache trust model still assumes a local, trusted trace producer. No new guarantee covers malicious replacement of a trace and its object together.

[observed] Optimized objects and sanitized C passed narrow, signed, unsigned, endpoint and nested overflow cases. Across 30 previous example files, 28 yielded masks. The same two script entries were outside the standalone command in both runs. Four modules gained seven approvals in total, with no lost approvals in the reported site lists. The separate Ibex migration test passed. The C backend, host and generated binding remain outside the Lean theorem.

## Checked stride timings

[observed] Apple M5 Ultra, one warmup and 31 shuffled paired rounds. Percentages are elapsed time changes, lower is better. Ranks 5 and 27 give pointwise intervals subject to independent rounds. The stress mix improved 27.0% [22.2, 32.6] over the prior K binary and still took 31.8% longer [21.9, 39.6] than direct optimized Rust. On actual row replays K improved 36–40% over prior K on large, grid and retained, but regressed 10.3% [5.6, 13.7] on burst. None of the integrated changes against prior K excluded zero. All repeat controls included zero.

[observed] K took 29.8% longer [28.3, 31.7] on burst and 30.2% longer [27.5, 33.1] on mixed than equivalent Rust. Against shipping Rust those changes were +46.6% and +5.8%. Edges had no settlements and still took 18.6% longer than equivalent Rust. On burst K requested 4,585,648 peak bytes against 4,577,096 for equivalent Rust and 4,939,364 for shipping. Both isolated section meters recorded zero requests. `timing/summary.csv` gives all comparisons including checked and opaque Rust replay controls.

[inferred] Keep production Rust. Retain the proof improvement and the benchmark as research. The measured workload does not justify adopting this fast path. The same host still gathers and scatters counts. Profile the integrated operation and measure how much work can remain on one side of the boundary before adding more fast paths. Preserve the regression on all-singleton burst as a separate test.

## Repeated space releases

[observed] On the pinned layout port at Exact3 `b08a67701b`, 456 of 3,002 top-of-stack samples on burst were in the native `advance` entry point. Ticket planning accounted for 55. The release path saved and restored unchanged parts of a 96-byte `Entry` across queue operations. In `Laser-Completion.OMc6oW/asm/advance-old.s` the frame is 256 bytes. Expressing retain and release as [indexed field writes](0034.010.001-indexed-field-writes.rfc.md) dropped it to 160 bytes. These calls are outside the earlier stable counted-loop optimization. The portable report moved from 217/359 to 219/361 approvals. Both emitted 142 checks.

[observed] A second variant groups consecutive queued releases with the same complete work word, no dependent space edges and at least one reference left after the group. The bound is the minimum of pending work, remaining caller budget, references minus one, payload words through the current run's end, and distance to the next trim. The first job is already checked. When 61 or more cells are free, only one job advances. The last job uses normal `consume`. Direct releases, last references, other IDs and markers keep their original semantics. The grouped variant approved 226/379 sites and emitted 153 checks. Rust got the same grouping rule as a separate control.

[observed] [Contiguous and paged tests](../crates/laser-emit-c/src/owner_tests/release.rs) exercise budgets from one to 256, an intervening callback and a stale job. The independent queue model in `Laser-Completion.OMc6oW/src/check.c` checked all four live reference counts and every pending job on 10,144 calls. Original, field-only and grouped builds produced identical cursor, occupancy, capacity and arena-length sequences, also under ASan/UBSan. The model consumed 497,618 jobs including 1,280 markers. The extra graph tests cover refusal, publication faults, child cases and nested callbacks.

[observed] Each experimental adapter passed 271 release tests with 21 ignored, including the release trace. Each candidate K adapter passed 69 fault tests. Every arm reproduced the same 39,365,906 bytes across three layouts. In separate allocation probes both K variants matched the previous K request count and peak on all seven jobs. Peak requested bytes for burst were 4,585,648 for K, 4,577,096 for equivalent Rust and 4,939,364 for shipping. All reported zero residual bytes. This measurement excludes stack and allocator overhead.

[observed] The [example](../examples/layout_graph.lsrk) and the integrated adapter share the space lifetime code. The adapter keeps fragment counts in host pages and uses the earlier bounded completion implementation. The example holds its fragment slots in K. Only the adapter was timed. The measurements use an archived Exact3 snapshot, with matching optimized release profiles and symbols retained. They do not measure the user's active checkout.

[observed] Two shuffled 31-round samples with one warmup each used the same 42 binaries on an Apple M5 Ultra. In screening, field writes cut burst time by 5.02%. Grouping improved on field writes by 4.13% [−0.29, 6.89]. In confirmation field writes saved 4.26% [2.69, 6.32] on burst and grouping saved an additional 4.21% [2.62, 5.98]. Equivalent Rust also improved by 4.55% [2.51, 6.66] when grouping. See `Laser-Completion.OMc6oW/{timing,confirm}/summary.csv`. The table reports confirmation median paired changes in elapsed time. Negative values favor the grouped K implementation. Brackets are paired order statistics 5 and 27, subject to independence and multiple comparisons.

| Workload | vs prior K | vs grouped Rust | vs shipping Rust |
| --- | ---: | ---: | ---: |
| Burst | −8.64% [−10.38, −5.76] | +23.75% | +33.91% |
| Mixed | −3.94% [−8.10, −3.10] | +24.16% | +1.65% |
| Edges | −3.62% [−7.40, −0.16] | +17.38% | −21.67% |
| Retained | +0.70% [−2.82, +9.65] | +5.14% | +7.81% |
| Grid | −0.49% [−2.27, +2.19] | +4.52% | +6.82% |
| Large | +1.59% [−2.96, +4.14] | +3.26% | +5.30% |

[inferred] Keep both changes in the experiment. Retained, grid and large remain unresolved against previous K. Keep production Rust. The first profile suggests testing the common host finish path and the cost of blob insertion separately. Compare with equally specialized Rust, and preserve the checked refusal and interrupt paths.

## One-row completion

[observed] The [previous profile](#repeated-space-releases) pointed to `finish_fragment`. In the archived burst trace all 65,536 completions were single retirements. Large, grid and retained mostly involved two distinct rows. See `Laser-Single.mPre4K/trace/index.csv`. This follow-up used the same Exact3 archive, earlier grouped queue and seven workloads. The Rust adapter still owns the pages and the transfer guard. The K method checks queue identity and validates the snapshot before consuming it. A retirement with just one space reuses the capacity freed by the head. Trimming requires at least 62 vacant cells and removes only 31. Keep the general path for flags and additional targets. After an interrupted commit the caller must abandon the graph.

[observed] In the first shuffled sample the host shortcut alone changed burst time by −4.13% [−9.86, +1.94] against previous K. The owner shortcut alone changed it by −2.17% [−6.47, +1.09]. Together they saved 5.96% [3.17, 12.20]. The table gives paired changes in time for the combined version in a second shuffled sample. Each ran a warmup then 31 rounds on an M5 Ultra. Intervals use ranks 5 and 27. The bounds are marginal and assume independent rounds. Every repeated-baseline interval included zero. See `timing` and `confirm` in the evidence bundle.

| Workload | vs prior K | vs equally specialized Rust | vs shipping Rust |
| --- | ---: | ---: | ---: |
| Burst | −6.28% [−10.67, −2.13] | +22.28% | +25.51% |
| Mixed | +0.50% [−7.03, +5.41] | +23.85% | +1.75% |
| Edges | −0.84% [−5.70, +1.44] | +19.11% | −20.88% |
| Retained | +1.05% [−7.77, +10.49] | +3.05% | +6.84% |
| Grid | −0.26% [−8.74, +6.79] | +5.06% | +4.94% |
| Large | +0.26% [−7.62, +5.32] | +2.38% | +3.02% |

[observed] Matched Rust also saved 5.40% on burst. The two K changes together help this workload. The data leave their individual contributions uncertain. The integrated version in `asm/both/layout_graph.lsrk` retained 153 dynamic checks. All nine builds reproduced the same workload counters and 39,365,906 bytes of layout dumps. The full-queue, trim and interrupted-publication probes ran under ASan and UBSan. The map model and old planner checked agreement on 143,529 cases including refusal ordering. Numeric results remain the control for the [closed outcome trial](0034.010.000-closed-outcomes.rfc.md#measured-result).

[observed] The standalone [planner](../examples/fragment_batch.lsrk) has a separate entry. In its first trial bypassing scratch for one row saved 20.57% on burst but cost 3.76% to 4.98% on the three traces dominated by pairs. The follow-up handles exactly one distinct successor directly. It computes both decisions before publishing either change. Repeated identifiers still require the full consistency check. A combined `rows.len==6 and rows[0]!=rows[3]` guard left 11 unresolved sites in `settle`. Nesting the conditions discharged all 69 sites in the module. [Negative controls](../crates/laser-cli/tests/effects.rs) weaken each length check separately. The [behavioral cases](../crates/laser-emit-c/src/storage_tests.rs) compare the entire slice after success and refusal.

[observed] On two independent shuffle orders against the original standalone K planner, the revised version took 21–28% less time on the five nonempty traces. The second set of 31 rounds gave burst −21.16% [−22.76, −20.10], mixed −20.91% [−21.82, −19.45], large −26.67% [−28.61, −25.77], retained −28.37% [−29.60, −26.53] and grid −27.75% [−29.39, −26.62]. The synthetic stress mix was unresolved at +0.70% [−4.74, +7.08]. The 140,097 replay events contain no self-transfers. Direct optimized Rust with the same shortcuts still led on every trace. K via the generated binding took 28–48% longer. The controls include the Rust compiler's ability to inline its planner. See `pair-confirm/summary.csv`. The separate one-row integration measurements above use the earlier child code. Folding the new helper into the graph changed its instructions. That additional build passed the model and queue probes but has no integrated timing here.

[observed] Each experimental integration passed 271 release tests with 21 ignored. The shipping control passed 262 with 21 ignored. The combined variant passed 70 fault tests after the new test was corrected to queue a release before retaining. Every K integration matched previous K on request count and peak requested bytes. On burst those peaks were 4,585,648 for K, 4,577,096 for matched Rust and 4,939,364 for shipping. Standalone stress probes saw no allocation requests.

[inferred] Keep the one-row changes in the experimental adapter and both short paths in the standalone example. Keep production Rust. Faster handling of short inputs applies to Rust as well. The remaining gap warrants measuring one boundary crossing for multiple completions, with each intermediate callback and interruption point preserved. The conjunction example is a separate verifier usability problem. Keep the nested guard until equivalent proof coverage is demonstrated.

[observed] The follow-up on [short-circuit guards](0034.007-agent-authoring.rfc.md#short-circuit-guards) replaced the two nested tests in the standalone planner with a single conjunction. The same 69 sites passed, and the generated C, Rust binding and static library matched the previous nested version. Both partial-row controls still failed verification. The timings above continue to describe the same standalone machine code. The experimental host adapter and production Exact3 were unchanged in this follow-up.

## Consecutive retirements

[observed] In the [one-row experiment](#one-row-completion) each retirement crossed the owner boundary separately. The next trial offered up to 16 consecutive leaf fragments within one page and the remaining work budget. The Exact3 adapter holds the directory exclusively. It excludes children, extra edges, scroll data and out-of-flow payloads. Each offer gives a count, ticket count and space ID per row. The [K owner](../crates/laser-emit-c/src/owner_tests/page_queue.lsrk.in) requires a matching head, tag 8 and exactly one live hold and ticket for each row. It consumes one cell and appends its space at the tail. The first mismatch stays visible. Rust removes only the accepted prefix. A failed transfer abandons the graph. This interface is private to the adapter that owns the counts. The standalone graph with its own claim table cannot safely use it.

[observed] The evidence bundle `Laser-Prefix.1LtPRM` compares the previous single-row version, an equivalent Rust change and shipping Rust at Exact3 `b08a67701b07`. The same five implementations ran seven workloads on an Apple M5 Ultra. In each sample a duplicate invocation of the previous K binary estimated noise. One warmup round preceded 31 shuffled pairs. Intervals are order statistics 5 and 27, marginal and conditional on independent rounds. All duplicate intervals included zero. Burst fell 26.90% [22.44, 30.28] in the first sample. The table shows paired changes in elapsed time in confirmation and a separate drain-only measurement. Negative favors the new K implementation. Insert was diagnostic.

| Workload | vs previous K | vs equivalent Rust | vs shipping Rust |
| --- | ---: | ---: | ---: |
| Burst, drain only | −43.00% [−44.73, −41.19] | +14.88% [+11.02, +20.02] | −38.73% [−40.93, −36.81] |
| Burst, integrated | −26.63% [−28.90, −13.75] | +26.27% [+15.79, +32.71] | −6.78% [−11.33, +6.74] |
| Edges | +0.60% [−5.26, +5.72] | +19.97% | −20.97% |
| Mixed | +1.02% [−3.36, +10.72] | +23.72% | +5.01% |
| Retained | −0.71% [−8.44, +3.20] | +5.40% | +6.23% |
| Large | +1.57% [−8.11, +18.12] | +3.10% | +4.43% |
| Grid | −0.35% [−11.56, +10.23] | +4.56% | +5.08% |
| Insert | −2.25% [−10.32, +14.92] | +24.54% | +33.60% |

[observed] Both optimized variants passed 273 release tests with 21 ignored, including comparison with single-step draining, a reentrant callback and reacquisition. The first test counter used thread-local state and failed Exact3's session isolation check. The corrected test keeps its counter on each arena. All 73 K integration fault-suite tests passed, including interruptions after queue commit and after 1, 8 and 16 slot removals. All five implementations agreed on the workload counters and 39,365,906 layout bytes per implementation. The two changed implementations each matched their predecessor on allocation requests and peak requested bytes on all workloads. Burst peaks were 4,585,648 bytes for K, 4,577,096 for matched Rust and 4,939,364 for shipping. The [binding test](../crates/laser-emit-c/src/owner_tests/release.rs) exercises both storage backends for the isolated queue methods. The integrated build uses regular storage. The experimental paged emitter rejected the full `plan_tickets` helper.

[observed] The natural loop `for i in 0..<n` uses `n=rows.len/3`. Lean approved 239 of 400 sites in the combined graph. The generated C still checked the multiplication and each row access. In `guard/`, using a fixed upper bound of 16, computing `last=rows.len-3` after a length check and stopping at `at>last` yielded 245 of 401. Emitted checks fell from 161 to 156. Both forms passed 5,070 ASan and UBSan queue cases with no allocation requests during the operation. Only the first form has integrated timings. See `trial/src/retire.lsrk`, `trial/src/retire.rs` and `src/guard.sh`.

[inferred] Retain this optimization in the experimental adapter. Matched Rust saved 28.34% on integrated burst with the same change. A substantial gain in the drain still leaves the integrated comparison with shipping Rust unresolved. Keep Rust in production. Measure construction and queueing independently before attributing the remaining difference to foreign calls. The [row controls](0034.003-shapes-and-splits.rfc.md#row-controls) should include the division loop. A compiler that recognizes complete rows could remove manual bounds bookkeeping while preserving the malformed-length refusal.

## Complete row measurements

[observed] `Laser-Rows.1caMrz` rebuilt the same release graph with [complete row proofs](0035.002-native-boundary.rfc.md#complete-rows). Approval rose from 239 to 246 of 400 sites. Emitted checks fell from 161 to 154. The compiled `retire_prefix` body shrank from 269 to 242 arm64 instructions. The new build passed 273 release tests (21 ignored), 73 fault tests and 5,070 sanitized prefix cases. Burst used 8,521 host allocation requests and 4,585,648 peak host bytes in both K builds.

[observed] On the M5 Ultra, one warmup preceded 31 shuffled paired rounds. Brackets give paired percentage changes at ranks 5 and 27. Integrated burst changed by −1.46% [−5.76, +6.94] against prior K and drain alone by −2.74% [−5.69, +3.62]. Integrated burst took 25.19% longer [+19.76, +34.52] than matched Rust and 7.00% less time [−10.39, −1.21] than shipping Rust in this run. Earlier runs against shipping Rust were inconclusive.

[observed] Separately, replacing three fixed loops with quotient loops in `fragment_batch` kept 69/69 approvals and passed 143,529 model cases. Both versions used the new compiler. Median time fell on five recorded traces in two runs, with the repeat intervals including zero. The stress case took 9.74% longer [−1.85, +17.90] and 14.43% longer [+1.98, +26.29] on repeat. All three standalone stress implementations recorded zero allocation requests. Direct Rust remained faster.

[inferred] Keep the proof improvement and the current fixed-loop planner. The graph comparison measures the compiler change alone. No evidence of integrated parity with optimized Rust. Retain Rust in production.

## Where the burst gap occurs

[observed] `Laser-Phases.xX9jfj` crosses the count implementation and graph implementation independently at tree `8625f9e4`. The original interleaved burst took 23.40% longer [19.46, 26.85] than matched Rust and 8.45% less time [−10.41, −4.89] than shipping Rust. A repeat of the same K executable differed by +0.25% [−1.21, +1.82]. Same machine, one warmup and 31 shuffled rounds, paired changes at ranks 5 and 27. Keeping K counts and switching from the Rust graph to the K graph cost 19.84% [15.48, 22.25]. Holding the K graph fixed and switching counts from Rust to K cost 3.67% [1.50, 6.06]. These ratios have different denominators.

[observed] A second driver kept the operation order, checked ID sums and timed the work before each drain separately. K took a paired median of 422 µs longer than matched Rust in setup and 150 µs longer in draining. For diagnosis only, inserting groups of 128 before queueing the same releases gave gaps of 189 µs for insertion, 175 µs for queueing and 156 µs for draining. Grouping a full wave of 16,384 gave 184, 153 and 146 µs. Both regroupings change locality and store IDs. Neither replaces the interleaved measurement.

[inferred] Investigate the graph during insertion first. The generated retain method calls both edge helpers even for a constraint space with no exclusion or break token. Test an early path in both languages after the ID and count checks. Preserve both edge reservations, saturation failure, retry and publication behavior. Recheck the entire graph before keeping any speedup. Production Rust remains in place.

## Retaining a space without edges

[observed] In `Laser-Empty.qSpCd6` the [K owner](../examples/layout_graph.lsrk) still looks up the space and refuses a saturated reference count. If neither low flag bit is set, the only write increments that count. Otherwise both dependencies must pass their checks before any write. The K host patches are identical. Matched Rust received the same shortcut. The combined K graph went from 246 of 400 sites approved by Lean to 247 of 402, with 155 dynamic checks, up from 154. The indexed assignment still needs a named right-hand side. Computing `refs` before the branch kept one addition and separate writes.

[observed] The [binding test](../crates/laser-emit-c/src/owner_tests/release.rs) checks all four link combinations with unrelated flags set, drains both holds and rejects a stale ID. A separate model checked 4,096 calls per build under ASan and UBSan, including failed second acquisitions and saturated counters. Each accepted 300 and refused 3,796. The changed K and matched Rust integrations each passed 273 tests with 21 ignored. The K fault suite passed 73. The sanitized queue probes passed 5,070 prefix and 36 single-row cases plus interruption checks. All five builds reproduced the seven sets of counters and 39,365,906 layout bytes. Requests and peak bytes were unchanged per language on every workload. Burst used 4,585,648 peak requested bytes in K, 4,577,096 in matched Rust and 4,939,364 in the original.

[observed] On the M5 Ultra two shuffled 31-round runs left the change against prior K unresolved on all seven workloads. Insertion alone changed by −17.06% [−30.50, +10.95] and −13.12% [−24.03, +4.86]. Two fresh 101-round experiments focused on insertion and burst. The first overlapped Laser workspace tests and measured −9.76% and −4.09% respectively. The second ran after those tests stopped. All runs used one warmup. Intervals use paired elapsed time changes at ranks 5 and 27 or 33 and 69 respectively. These are marginal bounds conditional on independent rounds. The repeated K control intervals included zero.

| Second focused run | vs prior K | vs matched Rust | vs original Rust |
| --- | ---: | ---: | ---: |
| Insert 16,384 fragments | −13.05% [−19.06, −9.93] | +19.97% [+14.06, +26.78] | +20.27% [+11.39, +30.81] |
| Burst including cleanup | −5.67% [−9.37, −0.13] | +20.87% [+14.44, +28.61] | −9.37% [−12.52, −4.62] |

[inferred] Keep the shortcut in the experimental graph. Insertion is a diagnostic. Isolated gains cannot establish a complete layout win. Keep production Rust. A useful next boundary is `ConstraintSpace::normalize_for` and hashing, still invoked in Rust before K sees a key. Test equivalent and deliberately colliding keys through the final release before claiming ownership of that path.

## Constraint space keys

[observed] In `Laser-Keys.jE9fcM` the [new K code](../examples/space_key.lsrk) decides which constraints can affect a layout query, discards irrelevant fields and hashes the result. We changed both insertion paths, the normal job cache, cold lookup and two interning paths in an archive of Exact3 `b08a67701b07`. Normalization alone has a separate entry. Rust still constructs values, converts the nine words, implements general hashing, owns fragment payloads, commits page writes and runs callbacks. The graph acquires dependencies at interning. A packed ID by itself confers no hold.

[observed] The first 262,144 cases compared normalized values, all nine words, idempotence and hashes with Rust. Correlation between test flags left a gap. A further 92,160 cases independently varied available sizes, hints, writing modes, directions and optional zero values. Five Rust vectors also ran under Pilot and both native test modes. The hash intentionally preserves Exact3’s overlap between writing mode 4 and the right-to-left bit. The interner compared full keys and kept colliding values distinct through duplicate interning, deferred release and storage reuse. A test with both dependencies also exercised a missing second child, a subsequent valid insertion and final cleanup.

[observed] All four builds matched 39,365,906 bytes across three layouts and all seven sets of counters. K passed 275 release tests, including the initial two key tests. Matched Rust passed 273. Both skipped 21. The K fault configuration passed 75 tests. The expanded key suite ran separately. Lean approved 19 of 19 sites for the key module with zero checks emitted. The integrated graph separately retained 155 runtime checks. These results do not prove Exact3 equivalence. The key archive had no undefined imports. Using named masks and documenting the distinct storage and hash tags preserved the native library. A [literal inference bug](0034.007-agent-authoring.rfc.md#mixed-integer-widths) exposed by this port is fixed in the shared compiler.

[observed] The M5 Ultra ran one warmup and 31 shuffled paired rounds. Values show median percentage change in elapsed time. Negative means faster. Previous K used Rust for key preparation. Matched Rust uses the redesigned graph and native Rust keys. Original Rust is the shipping implementation at the pinned revision with benchmark drivers. Each interval uses paired ranks 5 and 27, about 99.997% marginal coverage under independent identically distributed rounds. This is conditional on the sampling assumptions. The repeat of previous K included zero throughout. Insertion had long times across implementations in the last three rounds. We retained all samples.

| Workload | K vs previous K | K vs matched Rust | K vs original Rust | Matched vs original Rust |
|---|---:|---:|---:|---:|
| Retained | +3.52 [+1.98, +6.74] | +6.95 [+4.81, +12.24] | +10.95 [+9.07, +14.71] | +3.62 [+1.16, +6.57] |
| Large | −0.74 [−4.17, +3.52] | +2.19 [−0.42, +6.46] | +4.00 [+0.96, +7.96] | +2.51 [−1.30, +5.05] |
| Grid | +1.48 [−1.63, +4.02] | +5.50 [+3.43, +10.32] | +8.07 [+5.33, +11.40] | +2.28 [−0.85, +5.79] |
| Insert | −0.08 [−12.52, +8.52] | +14.20 [+11.49, +21.19] | +19.84 [+17.67, +31.33] | +5.54 [+3.96, +9.05] |
| Edges | +7.34 [+4.94, +10.14] | +28.16 [+21.98, +30.97] | −14.24 [−17.48, −12.52] | −33.07 [−35.61, −30.90] |
| Mixed | +4.85 [+2.43, +12.30] | +27.83 [+24.26, +36.21] | +7.00 [+4.14, +11.25] | −16.44 [−18.85, −13.48] |
| Burst | −0.61 [−3.04, +2.49] | +21.92 [+19.87, +25.39] | −12.07 [−13.36, −10.30] | −27.59 [−29.32, −26.06] |
| Common | +109.89 [+105.08, +118.97] | +108.72 [+103.53, +115.12] | +109.01 [+105.34, +115.13] | +0.28 [−2.39, +2.04] |
| Rare | +79.11 [+74.96, +83.16] | +79.59 [+76.18, +82.79] | +78.70 [+74.76, +81.81] | −0.91 [−3.83, +1.24] |

[observed] Retained, large and grid are integrated layout workloads. The other four host workloads stress specific operations. Common and rare process 1,024 typed inputs per iteration, including all conversion in the timed loop. K took 13.37 and 19.24 µs against 6.42 and 10.72 in matched Rust. Insertion, burst, grid and large were unresolved against previous K. The two improvements over original Rust were larger in the Rust implementation of the same graph algorithms. The new K host matched previous K on allocation requests and peak requested bytes on every workload. Retained used 22,611 requests and 1,004,115 peak bytes against 22,616 and 996,203 for matched Rust and 22,623 and 1,014,731 for original Rust. These measurements cover host allocations and instrumented graph requests, excluding allocator overhead and stack.

[observed] [Astra](reviews/0035-keys.astra.md), [Fable](reviews/0035-keys.fable.md) and [Neon](reviews/0035-keys.neon.md) reviewed the same draft independently. Follow-up work separated the graph comparison from the key change, added the independent axes and dependency tests, tested the compiler change against existing sources, and measured [conversion, packed records and deferred decoding](0035.002-native-boundary.rfc.md#constraint-key-conversion).

[inferred] Retain Rust in production. The checked record result was sufficient to express this port. Maintaining two copies of the bit layout is still error-prone. Use the vectors as a compatibility check and revisit generating both sides when the format next changes. Defer any new syntax and infallible ABI. The next useful comparison is to combine preparation and lookup so the common hit can stay in K, with Rust doing the same work in the control. Keep explicit ownership and retry behavior. A timing interval containing zero is insufficient to adopt.

## Preparing and looking up a constraint together

[observed] In `Laser-Probe.eUc4Wf` the experimental Exact3 adapter at `b08a67701b07` asks K to normalize a constraint, hash it and look up its ID in one call. A constraint hit does not imply a node cache hit. A valid miss still returns the prepared value for interning. The host keeps dependencies live and decides when to take a hold. The operation never acquires one. A hash match still requires all nine fields to match. See `contract/kkw.patch` and the [binding regression](../crates/laser-emit-c/src/owner_tests/release.rs).

[observed] The [Astra](reviews/0035-probe.astra.md), [Fable](reviews/0035-probe.fable.md) and [Neon](reviews/0035-probe.neon.md) reviews identified a flaw in the initial private interface. Invalid input returned the same code as a valid miss but left the outputs untouched. The revised [test method](../crates/laser-emit-c/src/owner_tests/space_probe.lsrk.in) rejects bad lengths and oversized hints with 2^32. Rust checks status and conversion to u32 before using either output. Only a valid miss returns u32::MAX. The first version read back through a mutable output slice and failed paged emission. The [graph](../examples/layout_graph.lsrk) now compares a typed `Space` directly. Both storage backends pass the collision, lifetime, rejection and zero-allocation tests. The standalone graph does not expose the experimental method.

[observed] In the combined graph the checked nine-word precondition on `unpack_space` raised Lean approvals from 271 to 280 of 436 and reduced emitted checks from 165 to 156. The linked probe driver had the same instruction bytes. These checks do not prove normalization or hash correctness. The final K integration passed 279 release tests and matched Rust passed 273, with 21 ignored in each. Six differential and lifecycle tests cover 354,304 key cases plus collision, rejection, growth and reuse. A separate fault configuration passed 79 tests. Three layouts matched Rust on 39,365,906 bytes and all seven workloads matched counters. No probe requested memory on the seven targeted inputs. For retained, large and grid the K host recorded 22,611 / 734,029 / 39,864 requests and peaks of 1,004,115 / 15,477,210 / 1,180,859 requested bytes. Matched Rust peaks were 996,203 / 15,469,554 / 1,167,571 and shipping Rust peaks 1,014,731 / 15,471,378 / 1,206,283. Residual requested bytes were zero. This measures host allocator traffic, excluding stack space.

[observed] Untimed counters in `counts/kkw-profile.log` found 6,799 ordinary probes, 6,718 constraint hits and 6,303 node hits on retained layout. Large had 45,092 / 45,076 / 36,852 and grid had 13,816 / 13,665 / 12,606 plus 63 cold probes with no constraint hits. The insertion, edges, mixed release and burst controls made zero probes. Returning only an ID and recomputing on demand saved 13.25% [−17.51, −4.74] on the original 16-entry hit workload but cost 32.59% [+28.59, +41.87] on misses and 12.94% [+5.70, +19.24] on mixed queries in `revised/`. Neither variant established an integrated advantage.

[observed] Final `isolation/` run on M5 Ultra, optimized builds, one warmup and 31 shuffled paired rounds. Entries are median percent change in elapsed time for the combined typed K version. Brackets give paired ranks 5 and 27. Each targeted iteration consumes 1,024 results. The split build also differs in graph code generation. Matched Rust implements the same graph and operation in Rust. Original Rust uses the pinned shipping implementation with the same drivers. All duplicate-binary intervals included zero.

| Workload | vs two K calls | vs matched Rust | vs original Rust |
| --- | ---: | ---: | ---: |
| 16 hot keys | −6.91 [−9.67, −0.29] | +20.56 [+16.16, +24.81] | +15.66 [+0.38, +20.94] |
| Mixed queries | −3.86 [−7.56, −0.71] | +11.71 [−5.84, +17.13] | +30.65 [+18.38, +38.24] |
| Misses | −2.83 [−5.98, +1.84] | +18.75 [+12.48, +22.68] | +62.91 [+56.62, +85.04] |
| Retained | −0.55 [−7.95, +2.14] | +5.60 [+0.96, +11.32] | +9.12 [−2.81, +14.23] |
| Large | +1.20 [−6.32, +7.85] | +4.42 [−3.89, +9.15] | +4.23 [−3.61, +8.70] |
| Grid | −2.00 [−5.76, +2.23] | +3.30 [−0.11, +6.38] | +6.58 [−5.91, +10.68] |

[observed] Two of the three additional sets of 16 hot keys favored the combined method over split. The third and the 1,024-key set were unresolved. On misses matched Rust itself took 37.16% longer [+30.20, +64.50] than original Rust. On the four controls above, K took 12.78%, 16.75%, 21.80% and 21.15% longer than matched Rust. Against original Rust the changes were +19.05%, −19.60%, +4.54% and −12.15% respectively, with mixed release unresolved. See [generated code](0035.002-native-boundary.rfc.md#cost-of-returning-a-constraint-record) for the effect of adding another caller.

[inferred] Keep production Rust. Keep the typed comparison for compatibility with both storage backends. Defer the ID-only entry and public interface. Four borrowed slices, a one-word hash destination and manual field order are awkward to author and maintain. Test generated fixed-size inputs and a typed result under [LLP 0035.001](0035.001-owner-value-results.rfc.md) if this pattern recurs. Keep exclusive access while failures can change session state. Investigate the cost of materializing a typed result on misses in the matched graph and profile insertion and release separately. None of the timings isolate the price of a language crossing.

## Looking up live constraint IDs

[observed] `Laser-Direct.lLEe6f` tried a guarded first lookup in `locate` for both the typed K experiment and matched Rust, using Exact3 `b08a67701b07`. A retired row can keep its ID. An allocated ID may point at a different row after the first slot reuse. A direct hit requires an in-bounds row with matching ID and nonzero holds. All other cases still search the chain. The host patch for K is byte identical. The experiment is separate from the earlier trial that combined ID issuance with acquisition. It changes the algorithm on either side of the native boundary.

[observed] In untimed builds direct hits covered all 16,384 ID lookups during insertion, all 73,657 in burst, 1,316 of 2,225 in retained, 28,773 of 45,241 in large, 2,862 of 4,663 in grid, 5 of 8,320 in edges and all 12,416 in mixed. Lean approved 281 of 437 sites, one extra approved bound. Runtime checks stayed at 156. Before and after, generated C with ASan/UBSan passed a model with 9,900 IDs, 101,466 state checks, 19,266 stale operations refused and zero live entries after cleanup. The separate saturation and child dependency trial accepted 300 of 4,096 calls. The [displacement regression](../crates/laser-emit-c/src/owner_tests/release.rs) passed on both backings. K passed 279 release and 79 fault tests. Matched Rust passed 273, with 21 ignored in each release run. The change used existing syntax. An ID check alone would be too weak. Both the stale-ID check and the search fallback are necessary under reuse.

[observed] On M5 Ultra we compared both versions of K and Rust, original Rust and a second invocation of the new K binary. Each timed section iteration retains 1,024 IDs then releases the same holds and checks a sum. Outside timing we check that each original key remains present until final release. The four measured loops recorded zero allocations. All seven host workloads retained their original request counts and peak requested bytes in each language. Three complete layouts matched across 39,365,906 bytes. One warmup then 31 shuffled paired rounds gave no clear change to K on any of seven host workloads. A further 101 paired rounds gave the following K changes, using ranks 33 and 69. Each interval for repeated K included zero.

| Workload | Change in elapsed time |
| --- | ---: |
| One stable ID | −5.31% [−6.42, −3.74] |
| Dense IDs | −6.25% [−7.23, −4.36] |
| Reuse of 1,024 slots | +2.50% [+0.77, +4.02] |
| Reuse one slot then grow | +10.49% [+8.83, +11.66] |
| Insert 16,384 fragments | −0.43% [−2.46, +2.05] |
| Burst with cleanup | −0.64% [−2.69, +0.93] |

[observed] In the 101-round run the new K insertion time was +15.47% [+13.02, +20.96] against the equally modified Rust graph and +20.66% [+18.35, +23.11] against original Rust. Burst was +20.31% [+17.84, +22.82] and −10.61% [−12.34, −9.37] respectively. The extra condition slowed matched Rust in all four hold sections. Rust took 39.73% longer [+36.98, +42.11] on the shifted case. The compiler can optimize that loop across calls in Rust. It is a comparison of implementations, with the native boundary still present for K.

[inferred] Reject the direct lookup for now. It makes a common displacement case worse while leaving total insertion and burst unresolved. Retain the displaced-ID test. Compare the [generated calling convention](0035.002-native-boundary.rfc.md#small-results-from-exclusive-owner-calls) separately using the unmodified lookup.

## Returning the fragment ID in a register

[observed] We changed only the [private return convention](0035.002-native-boundary.rfc.md#small-results-from-exclusive-owner-calls) on the original K graph. The C wrapper puts the operation status and a small result in one 64-bit word. The public Rust calls, verified K source and Rust adapter are the same. We kept all session checks, the 280 of 436 sites approved by Lean and 156 emitted checks. The three layouts again matched all 39,365,906 bytes. Each K workload had identical request counts and peak requested bytes before and after, with zero residual bytes. These counts exclude stack storage.

[observed] In `Laser-Direct.lLEe6f/abi-confirm` the median elapsed time for 1,024 calls issuing a fragment ID fell from 1.771 to 0.970 µs. The paired change was −45.54% [−50.96, −44.74]. In the four retain and release loops reductions ranged from 1.67% to 2.56%. Issuing IDs is a fraction of layout. In 101 paired rounds, insertion improved by 4.89% and burst by 4.60%. Grid improved by 1.83%. The ranges for retained and large included zero.

[observed] For an independent replication we rebuilt both application variants in fresh directories, checked generated sources and kept both Rust comparisons. The host was the same M5 Ultra. The K input and Rust adapter remained identical. We pinned Exact3 to `b08a67701b07` for all runs. The adapter patch also applies to `c412b1a326ed`, which has not been timed. The [compiler decision](0035.002-native-boundary.rfc.md#small-results-from-exclusive-owner-calls) used the geometric mean of the three layout ratios per round, with equal weight for each layout. Insertion and burst are separate stress cases.

[observed] The tables show paired elapsed time changes in percent. Lower is better. Matched Rust implements the experimental graph directly. Original Rust uses the pinned implementation with the same drivers. We shuffled each round after one warmup. `abi-confirm/summary.csv` uses ranks 33 and 69 of 101. `replication/summary.csv` uses ranks 56 and 96 of 151 across 24 prespecified comparisons. The latter intervals use a Bonferroni correction assuming independent rounds within this run. Neither set covers selection across experiments or variation across machines.

### Confirmation with 101 rounds

| Workload | vs previous K | vs matched Rust | vs original Rust |
| --- | ---: | ---: | ---: |
| Retained | −1.50 [−4.33, +1.06] | +3.65 [+0.88, +6.06] | +7.41 [+5.30, +9.12] |
| Large | −2.06 [−4.88, +0.83] | +1.36 [−2.12, +4.34] | +2.42 [+0.49, +4.21] |
| Grid | −1.83 [−4.07, −0.86] | +1.49 [−0.17, +3.25] | +4.21 [+1.61, +7.04] |
| Insertion | −4.89 [−6.75, −3.28] | +8.09 [+6.65, +9.69] | +14.07 [+12.50, +17.01] |
| Burst with cleanup | −4.60 [−6.96, −2.41] | +17.12 [+15.55, +19.50] | −14.46 [−15.52, −12.81] |

### Independent rebuild with 151 rounds

| Workload | vs previous K | vs matched Rust | vs original Rust |
| --- | ---: | ---: | ---: |
| Retained | −0.84 [−2.30, +0.17] | +3.25 [+1.91, +4.78] | +6.93 [+5.39, +8.47] |
| Large | −1.20 [−2.41, −0.52] | +0.15 [−1.23, +1.72] | +2.85 [+1.74, +4.30] |
| Grid | −1.86 [−3.27, −0.44] | +1.40 [−0.02, +2.49] | +3.94 [+2.30, +5.21] |
| Three layouts | −1.66 [−2.47, −0.67] | +1.64 [+0.64, +2.55] | +4.68 [+3.61, +5.58] |
| Insertion | −4.71 [−6.32, −3.73] | +8.28 [+6.89, +9.67] | +14.12 [+12.86, +16.49] |
| Burst with cleanup | −5.05 [−6.18, −4.02] | +16.03 [+15.16, +17.07] | −15.12 [−15.93, −14.19] |

[observed] The aggregate change against previous K was −2.28% in the first 75 rounds and −1.31% in the last 75. A second execution of the packed binary gave +0.32 [−0.46, +1.08] percent against itself. Each comparison uses the median paired change.

[inferred] Keep the packed result in the experimental K compiler. This was a smaller gain on whole layouts than on insertion. The retained layout change remains unresolved. Keep the Rust implementation in Exact3. All three layouts took longer than the pinned original Rust and retained was also clearly behind matched Rust. A win against original Rust on burst alone does not establish parity. Profile the callers on retained layout before selecting a larger unit of work to place in K.

## Calls in complete layouts

[observed] The untimed trace in `Laser-Calls.OaERLs/trace` marks entry to the 24 graph methods and six pure operations, callback boundaries and publication transfers. Each process created one graph. We exclude setup and teardown. A chain is a run of fragments completed inside one drain, with a non-direct advance and no other traced event between successive completions. Host page work still occurs. The last column counts those intervening advances. It gives an upper bound on how many calls a next-fragment hint could replace in this trace.

| Workload | Calls | Count transitions | Queue length | Space retains | Completions | Intervening advances |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Retained | 58,906 | 21,746 | 8,177 | 1,013 | 7,255 | 6,655 |
| Large | 506,749 | 161,489 | 76,125 | 20,562 | 57,405 | 51,290 |
| Grid | 103,481 | 36,210 | 25,471 | 2,255 | 7,853 | 7,120 |

[observed] No two space retains were adjacent in any complete layout. Fragment count acquisitions ran at most twice in a row. We observed 1,033, 2,810 and 1,033 entries to item callbacks on retained, large and grid. All three traced layouts also passed the separate output checks.

[inferred] The dense hold loop is a useful diagnostic but a poor model for batching in these layouts. The Rust host must see the front job to gather the page rows. Completing that job can schedule others and change counts before the next lookup. There is no safe general permission here to move work across a callback or pre-consume a second job.

## Whole graph link results

[observed] The [linker experiment](0035.002-native-boundary.rfc.md#cross-language-linking-for-the-whole-graph) uses the previous packed K implementation with different build settings. Each K and Rust variant matched the seven workload answers and 39,365,906 bytes of layout output. Each implementation kept the same request counts, peak requested bytes and zero residual requested bytes across builds. K recorded 22,611 / 734,029 / 39,864 requests and peaks of 1,004,115 / 15,477,210 / 1,180,859 bytes on the three layouts. Matched Rust peaks were 996,203 / 15,469,554 / 1,167,571 and original Rust 1,014,731 / 15,471,378 / 1,206,283.

[observed] After a 41-round screen the independent shuffle in `Laser-Calls.OaERLs/confirm/summary.csv` used the same executables. One warmup preceded 101 paired rounds with ranks 34 and 68 for 42 contrasts. We use Bonferroni intervals assuming independent rounds. Each value is the median paired percent change in elapsed time for K exposed to the optimizer. Negative favors this build. Opaque uses the same linker but machine code for K. Ordinary K uses the regular release recipe. Both Rust columns use the same plugin as the candidate. The aggregate weights the three layouts equally by taking the geometric mean of the time ratios in each round.

| Workload | vs opaque K | vs ordinary K | vs matched Rust | vs pinned original Rust |
| --- | ---: | ---: | ---: | ---: |
| Retained | +0.13 [−1.65, +1.88] | +0.88 [−0.47, +1.94] | +2.72 [+1.00, +4.55] | +7.63 [+5.61, +10.34] |
| Large | +0.38 [−1.17, +1.17] | +0.35 [−0.82, +1.51] | +0.97 [−0.20, +2.55] | +3.05 [+1.76, +4.62] |
| Grid | −0.41 [−1.62, +1.43] | +0.16 [−0.82, +1.65] | +1.52 [+0.51, +3.36] | +5.75 [+4.23, +7.40] |
| Three layouts | +0.13 [−0.88, +0.93] | +0.34 [−0.33, +1.58] | +2.45 [+1.46, +3.02] | +5.73 [+4.59, +6.53] |
| Insertion | −1.20 [−3.31, +0.60] | −1.09 [−2.53, +0.20] | +8.72 [+7.57, +10.17] | +12.24 [+10.55, +14.16] |
| Burst with cleanup | −3.87 [−5.61, −3.04] | −3.51 [−4.69, −1.41] | +12.50 [+10.90, +13.72] | −18.19 [−19.88, −16.76] |

[observed] Against ordinary K the three-layout estimate was +1.08% in the first half and +0.09% in the second. The aggregate repeat gave −0.09 [−1.07, +1.71] percent. Against the ordinary Rust builds the aggregate changes were +2.97 [+1.98, +3.72] percent for matched and +5.64 [+4.41, +6.95] percent for original. The two series ran on the same shared machine. They cannot establish portability.

[inferred] The optimizer removed direct calls to the elementary count operations, ID issuance and queue length on retained layout. It left calls for the space hold and queue work. Keep the ordinary build. The change helped burst in this comparison but missed both primary aggregate criteria. Burst also shows why the two Rust columns matter. The original uses different storage and release behavior, while matched Rust runs the port's algorithm. A win over the former can coexist with a substantial gap against the latter.

## Measuring one-use fragment observations

[observed] The [private protocol](0035.002-native-boundary.rfc.md#a-one-use-observation-of-the-next-fragment) let Rust use the next fragment reported by K instead of asking for it again. We tested the corresponding change in matched Rust too. The seven workload answers and 39,365,906 bytes of layout output matched the originals. The K and matched Rust variants kept their respective ordinary allocation counts, peak requested bytes and zero residual requested bytes. This probe excludes stack use.

[observed] Each cell gives the median paired percentage change in elapsed time for K using the observation. Negative favors this candidate. Old K uses the packed result without the observation. Ignore computes the new result but discards the extra information. Matched Rust uses the same shortcut. The pinned original uses the original algorithm. `Laser-Calls.OaERLs/observation/summary.csv` records one excluded warmup and 51 shuffled paired rounds on the same M5 Ultra. The bounds use ranks 13 and 39 for 64 contrasts with the same method as the linker study.

| Workload | vs old K | vs ignore | vs matched Rust | vs pinned original Rust |
| --- | ---: | ---: | ---: | ---: |
| Retained | +1.03 [−1.48, +3.02] | −0.02 [−1.97, +2.46] | +3.41 [+0.99, +5.40] | +7.08 [+3.78, +9.00] |
| Large | −0.33 [−1.51, +2.15] | −0.35 [−1.59, +1.38] | +1.23 [−0.83, +3.52] | +2.27 [+0.83, +4.11] |
| Grid | +0.64 [−0.91, +2.59] | +0.21 [−1.41, +2.18] | +2.74 [+1.02, +4.18] | +6.20 [+4.75, +7.49] |
| Three layouts | +0.63 [−0.95, +2.67] | +0.34 [−1.27, +1.51] | +2.34 [+1.24, +4.10] | +5.43 [+3.69, +6.64] |
| Insertion | +0.01 [−2.29, +4.01] | +0.45 [−1.62, +1.73] | +7.98 [+6.64, +11.72] | +14.05 [+11.62, +16.79] |
| Burst with cleanup | −0.70 [−2.04, +0.78] | −0.95 [−2.63, +0.36] | +14.33 [+13.02, +16.51] | −15.93 [−17.23, −14.35] |

[observed] On the three layouts, computing and ignoring the observation changed time by +0.64 [−1.25, +2.49] percent against old K. The matched Rust change was −0.25 [−1.70, +1.14] percent against its prior version. K using the observation took +2.07 [+1.03, +3.65] percent against that prior Rust version. The K repeat was −0.51 [−1.97, +1.10] percent against itself. The +0.63% result against old K was +1.42% in the first half and +0.27% in the second. None of the seven individual comparisons against old K excluded zero.

[inferred] Stop this experiment here. Skipping 65,065 calls across the three layouts falls short of the preselected 1% gain and the interval includes a regression. Neither a repeat nor an unresolved comparison establishes parity. Keep the existing packed K implementation and production Rust. Next, measure CPU time on retained layout with matched Rust as the control. Separate work in the caller, directory lookups and checks in the owner before choosing another optimization. Require proof for any check removal.

## Profiles of space retention

[observed] A space hold keeps a layout constraint alive while a fragment uses it. If the space refers to an exclusion or a break token, `retain` must also validate and acquire those dependencies. We measured how often the two paths run before [trying to separate them](0035.002-native-boundary.rfc.md#outlining-dependency-handling). The experiment in `Laser-Hot.oNVwfW` uses ordinary packed K with Exact3 `b08a67701b07` on the shared Apple M5 Ultra.

[observed] We sampled seven ordinary binaries from `Laser-Calls.OaERLs`, matching their hashes to the previous build records. Each ran separately under macOS `sample` for seven seconds at a nominal 1 ms interval. In `samples/leaves.csv` the K retain entry accounts for 936 of 5,432 top frames on insertion (17.23%), 256 of 5,339 on a burst with cleanup (4.79%) and 7 of 5,379 on retained layout (0.13%). Direct Rust inlines the corresponding code. Sample counts group instruction addresses, so they cannot tell us how long one check takes.

[observed] On retained layout the Rust host's `LinesHash::add_glyphs` accounted for 364 of 5,379 samples with K, 376 of 5,382 with the same graph in Rust and 369 of 5,387 with original Rust. With K, `Store::finish_fragment` had 91, `ReleaseQueue::drain` 73, and the K completion, advance and probe entries had 58, 54 and 53. During burst, Rust insertion, drain and release accounted for 802, 722 and 445 samples. K advance, prefix retirement, consume, schedule and append together accounted for 1,614 of 5,339 (30.23%).

[observed] In separate instrumented builds the sequences of ID, lookup depth and two dependency bits matched between K and Rust and repeated exactly across two passes. All observed lookups succeeded within two probes. `trace/summary.csv` gives these counts per pass.

| Workload | Holds | Distinct IDs | Second probe | Both dependencies |
| --- | ---: | ---: | ---: | ---: |
| Retained | 1,013 | 67 | 7 | 0 |
| Large | 20,562 | 15 | 0 | 0 |
| Grid | 2,255 | 137 | 46 | 0 |
| Insertion | 16,384 | 1 | 0 | 0 |
| Burst with cleanup | 65,536 | 1 | 0 | 0 |
| Edges | 2,048 | 2,048 | 0 | 2,048 |
| Mixed | 4,096 | 2,048 | 0 | 4,096 |

[observed] Every hold outside the last two rows had neither dependency. The [owner regression](../crates/laser-emit-c/src/owner_tests/release.rs) sets up the same ID and row in two slots with different dependencies, checks allocation refusal, closes one slot and drains the other. It passes on ordinary and paged storage.

[inferred] Insertion repeats a particularly simple hold. A speedup there has limited predictive value for a full layout. A cache keyed only by space ID could apply the wrong dependency changes. An address inside an owner that moves can also go stale. Keep the slot and lifetime checks.

### Measuring the short path

[observed] `plan.md` and its pre-timing amendment `amendment.md` define the screen. With one warmup excluded, we shuffled workload order and variant order in 41 paired rounds. The intervals below use ranks 9 and 33 for 204 comparisons. On insertion, moving initialization into the slow branch changed elapsed time by −1.14% [−2.92, +1.47], factoring the K function by −2.52% [−5.02, +0.38] and the frameless C diagnostic by −4.40% [−7.34, −1.79]. The latter saved 5.53–6.77% on the four hold loops, with each interval below zero. Burst changed by −1.89% [−6.71, +1.63] and the three layouts by +0.17% [−2.31, +2.38]. Only the frameless diagnostic qualified for confirmation.

[observed] We rebuilt the compiler, native code and Rust executables in a fresh directory from pinned inputs. The generated graph sources matched the first build for each variant. In `fresh/confirm/summary.csv` the estimates are median paired percentage changes in elapsed time after a separate warmup and 101 shuffled rounds. The aggregate uses the geometric mean of retained, large and grid time ratios within each round. Negative means faster. We used simultaneous sign intervals with Bonferroni correction, ranks 33 and 69 for 96 contrasts, assuming independent rounds. Host load and code placement can still affect the comparisons. The final column comes from a separate exploratory comparison in `rust.csv` using those ranks on the same rounds.

[observed] The first three columns measure the frameless diagnostic against ordinary packed K, Rust implementing the port's algorithm, and the pinned original Rust respectively. The last compares the two Rust versions directly. Neither Rust version pays all the checks of the native K session.

| Workload | vs packed K | vs matched Rust | vs original Rust | Matched Rust vs original |
| --- | ---: | ---: | ---: | ---: |
| Retained | −0.12 [−1.52, +1.99] | +2.10 [+1.03, +3.77] | +6.79 [+5.76, +8.21] | +4.67 [+3.50, +5.95] |
| Large | −0.67 [−2.31, +0.66] | +1.09 [+0.26, +3.06] | +3.90 [+2.29, +5.57] | +2.25 [+1.01, +4.23] |
| Grid | +0.44 [−1.17, +2.53] | +1.40 [−0.15, +3.71] | +5.49 [+4.05, +7.56] | +3.73 [+2.38, +5.41] |
| Three layouts | +0.05 [−1.25, +1.28] | +1.94 [+1.07, +3.23] | +5.50 [+4.62, +7.33] | +3.42 [+2.38, +4.45] |
| Insertion | −5.39 [−7.09, −4.08] | +2.05 [+1.13, +3.70] | +8.11 [+6.80, +9.61] | +5.88 [+4.29, +7.40] |
| Burst with cleanup | −1.60 [−3.60, −0.20] | +14.45 [+11.79, +15.54] | −16.83 [−18.27, −15.70] | −27.45 [−28.29, −25.62] |
| Edges | −2.12 [−3.77, −0.83] | +9.57 [+7.18, +11.37] | −22.17 [−23.40, −21.14] | −28.86 [−30.51, −27.56] |
| Mixed | +2.56 [+0.49, +4.07] | +19.68 [+17.03, +22.04] | +1.35 [−0.19, +3.11] | −15.19 [−16.69, −13.26] |
| One ID | −5.43 [−7.65, −3.38] | +106.84 [+93.56, +115.13] | +50.74 [+48.02, +54.40] | −28.00 [−29.58, −24.28] |
| Dense | −6.19 [−7.43, −4.62] | +112.22 [+108.88, +114.46] | +43.18 [+41.32, +45.47] | −32.49 [−33.29, −31.42] |
| Reused | −5.42 [−7.57, −3.84] | +111.98 [+109.17, +115.15] | +43.20 [+41.48, +44.91] | −32.47 [−33.20, −31.66] |
| Shifted | −5.03 [−7.03, −3.89] | +112.38 [+107.89, +115.78] | +42.06 [+40.08, +45.02] | −32.87 [−33.44, −32.42] |

[observed] All repeat intervals included zero. The three-layout repeat was −0.08% [−1.31, +1.01]. Against packed K the diagnostic gave −0.002% and +0.072% on the two halves of the layout aggregate, and +2.49% and +2.57% on mixed. The K source refactor alone also regressed mixed by +2.49% [+0.31, +4.72]. The difference between the diagnostic and that refactor on mixed was −0.03% [−1.64, +2.19].

[observed] Current packed K took 1.73% longer [+0.46, +2.77] across the layouts than matched Rust. A separate descriptive comparison against original Rust after confirmation gave +5.33% [+4.20, +6.69] using the same ranks in `baseline.csv`. These are direct paired estimates. Medians of ratios need not compose. In the dense 1,024-pair loop the medians were 6.30 µs for packed K, 5.94 µs for the diagnostic, 2.80 µs for matched Rust and 4.14 µs for original Rust.

[observed] All seven answers and 39,365,906 bytes of layout dumps matched. Per implementation, allocation requests and peak requested bytes were invariant across the changes. The K peaks were 1,004,115 / 15,477,210 / 1,180,859 bytes on retained, large and grid, 4,208,048 on insertion and 4,585,648 on burst. Residual requested bytes were zero, with no allocation during the four hold loops. The probe excludes stack use. See each variant's `*-profile.log` and `*-cost.log`.

[inferred] Keep the current K code for experiments and retain production Rust. The diagnostic saves time on insertion and burst, but mixed regresses and neither the aggregate nor any full layout establishes an improvement. The mixed and grid upper bounds exceed the +2% screening limit. The two dependency-heavy workloads move in opposite directions. Their different mixes of work matter.

[inferred] The pure Rust comparison shows that we need to understand the port's storage and release behavior even with no language crossing. Compare retained layout work per fragment and page in the two Rust implementations. In parallel, burst is a good place to isolate K-specific overhead. Measure release, drain and destruction with session and error checks matched on both sides before deciding whether to move a whole loop into K. Glyph hashing is a shared opportunity for throughput and gives little evidence about the difference between implementations.

## Continuing a child list

[observed] `Laser-Drain.tOXsOH` compares the packed experimental graph with the same design in Rust and the original at Exact3 `b08a67701b07` on an M5 Ultra. The subsequent `e5faed75dac4` still requeues a chunk before releasing the current child in `layout/api/src/fragment.rs`. Its sources have changed. All timings here use the earlier pin.

[observed] In `pages/`, both ports and the original agree on fragment insertions, removals, page growth and shrinkage, drain limits and the ordered sequence of completed IDs and prior counts after expanding grouped jobs. Each trace repeated exactly. The two ports also agree on the remaining events apart from host liveness calls. A `write` event counts a mutable lookup, not a machine store. `locate` and `apply` count separate directory operations. `check` counts source calls to check liveness. Repeated checks may disappear under optimization.

[observed] A chunk continuation spends one queued claim on the current child and adds one for the successor behind the other jobs. In 6,408 of 7,255 retained completions, 43,650 of 57,405 large and 6,408 of 7,853 grid the current child survives and the successor differs. Of those, 3,478, 43,445 and 3,337 pairs share a page. None qualify on the other four existing workloads. A narrows staging in the host to six words and two explicit, revalidated updates. B handles this case directly in the owner. Each has a Rust counterpart. Neither changes the number of calls. Repeated IDs, possible final releases and malformed shapes retain the general path.

[observed] [Astra](reviews/0035-cursor.astra.md) wanted separate comparisons of A and B. [Fable](reviews/0035-cursor.fable.md) favored measuring A first and questioned liveness and storage costs. [Neon](reviews/0035-cursor.neon.md) challenged the frequency argument and highlighted repeated directory lookups. We ran the four combinations in one randomized screen, with [separate Rust controls](0035.002-native-boundary.rfc.md#passing-rust-through-the-same-interface), repeated children, heap profiles, disassembly and an identical binary repeat. See `plan.md` and `amendment.md`. Reusing workloads does not supply independent evidence.

[observed] All answers and 39,365,906 bytes across three layouts agreed. For each combination the release suites passed 279 tests in K and 273 in matched Rust. The original passed 262. Each ignored 21. Separate overlapping K fault suites passed 79 or 80, including interruption between updates in A. ASan and UBSan runs checked the starting and combined owners against 12,321 snapshots each plus two injected failures each. [Regression tests](../crates/laser-emit-c/src/owner_tests/release.rs) exercise the general planner on both backings. Invalid or exhausted claims leave the head and rows unchanged. A repeated child gets consistent counts. A full ring can consume then enqueue without allocating. The new job stays behind intervening markers.

[observed] `study/summary.csv` uses 41 paired rounds after warmup, shuffled by workload and implementation. Values are median percentage changes in time with simultaneous sign intervals using ranks 9 and 33 for 264 comparisons. Negative is faster. Each aggregate takes the geometric mean of the three layout ratios within a round. Section timers cover draining a parent with 1,024 children, excluding setup, subsequent child releases and destruction. Measurements share a busy machine.

| Workload | A vs starting K | B vs starting K | Both vs starting K | Both vs matched Rust with both changes | Both vs original Rust |
| --- | ---: | ---: | ---: | ---: | ---: |
| Ordered children | −16.46 | −10.41 | −22.85 [−25.47, −15.74] | +11.80 [+6.43, +17.43] | +102.21 [+95.37, +110.72] |
| Across pages | −16.63 | −8.85 | −22.58 [−24.20, −16.93] | +12.13 [+4.68, +16.22] | +101.21 [+93.64, +115.83] |
| Repeated children | −7.55 | −1.26 | −8.09 [−11.33, −3.12] | +7.46 [+3.46, +14.46] | +177.17 [+154.92, +237.82] |
| Three layouts | −0.22 | −1.07 | −1.65 [−7.04, +1.24] | +1.76 [−1.25, +5.08] | +4.75 [+0.19, +6.89] |

[observed] Both together changed retained by −3.08% [−9.80, +1.56], large by −0.24% [−4.13, +5.78] and grid by −1.40% [−9.46, +2.96]. The identical repeat gave −0.81% [−4.42, +1.18] across layouts and −1.35% [−18.34, +3.03] on grid. Original Rust has no ticket ledger. Even the specialized Rust port took 80.17% longer [+73.86, +92.70] on ordered children than original Rust. For that drain the K medians were 27.95 µs before and 21.37 µs after, versus 19.01 µs for specialized Rust and 10.59 µs for original Rust.

[observed] Per workload, request counts and peak requested bytes did not change within either port across A and B. The ordered case including setup peaked at 357,292 bytes in K, 348,996 in matched Rust and 350,496 in original Rust. All returned to zero. The retained executable gained 1,280 bytes of text. The host completion routine grew from 994 to 1,250 static instructions and from 816 to 832 bytes of stack frame. The K entry grew from 326 to 396 instructions with a 176-byte frame. Lean approved 295 of 452 portable sites instead of 280 of 436. Runtime checks increased from 156 to 157.

[inferred] Keep A and B as reproductions only. Neither alone nor together qualified for confirmation. The duplicated validation and flag literals are extra work for authors. Keep one general planner and use the new [temporary array support](0034.005-layout-and-storage.rfc.md#temporary-arrays-in-paged-owners). Measure how much is saved by resolving both entries on one page under one exclusive borrow, still revalidating before mutation. Preserve the FIFO, budget, retirement, poison and reentry behavior. Keep Rust in production.

### Paged graph baseline

[observed] With the compiler change the same K source passed 279 release tests with 21 ignored, 79 overlapping fault tests and the two-slot check on paged storage. `page-times/summary.csv` uses 31 fresh paired rounds after warmup and ranks 7 and 25 for 44 comparisons. Across layouts paged K took +0.90% [−1.11, +2.26] versus ordinary K, +1.78% [−1.56, +2.82] versus matched Rust and +5.55% [+2.89, +7.05] versus original Rust. Relative to ordinary K, burst cost +4.18% [+2.04, +7.10], mixed +7.24% [+4.46, +11.09] and edges +9.91% [+6.61, +12.65]. Changing storage also forces every check.

[observed] On retained, large and grid the respective peaks fell from 1,004,115 / 15,477,210 / 1,180,859 bytes to 996,507 / 15,469,858 / 1,167,875. Requests rose by 16 / 16 / 18. On mixed the peak fell from 1,492,304 to 1,270,648 while requests rose from 8,784 to 8,955. These are requested heap bytes across the measured process, excluding the stack and allocator overhead. All residuals were zero.

[inferred] Keep paged storage opt-in. This establishes an additional correct implementation on these cases. It does not establish parity, prove the host code or isolate the cost of page lookup.

## Interleaved chunk heads

[observed] In the traces from [the one-pair experiment](#continuing-a-child-list), only 60 / 10 / 60 chunk steps on retained / large / grid immediately followed a chunk step in the same drain naming that child as the next one. This tests ID equality, not cursor identity. The chunks interleave. A legal prefix can therefore process the current head of several chunks in order, provided none of the accepted pairs overlap. `Laser-Heads.IHbXdn/eligibility.csv` replays this schedule at Exact3 `b08a67701b07`.

[observed] [Astra](reviews/0035-heads.astra.md) recommended a width-four experiment plus eight on large. [Neon](reviews/0035-heads.neon.md) and [Fable](reviews/0035-heads.fable.md) questioned keeping two queues, staging counts and adding a positional interface. All three flagged spill order. The host uses only the first deque with an empty spill chain. An exclusive transfer guard covers queue, count and cursor changes. The host uses one directory lookup for two IDs on the same page. It can see a later payload beyond an intervening scalar job. Speculative lookups are optional and produce no mutation.

[observed] The [K regression](../crates/laser-emit-c/src/owner_tests/page_queue.lsrk.in) limits work to the number of original jobs, the offered rows and eight pairs. The caller limits the offer to the remaining budget. Each six-word pair describes the current and following child. K checks the actual tag and ID, a valid surviving hold, available successor capacity and disjointness from both sides of every accepted pair. It consumes and then appends one continuation, including normal ring trimming. Only the successful prefix changes. A fatal result after publication invalidates the host store. An ordinary stop with no progress takes the general path. The host revalidates locations before writing, increments exactly the accepted cursors and rotates those payloads behind existing work. It keeps no pointer beyond the call.

[observed] The [generated binding test](../crates/laser-emit-c/src/owner_tests/release.rs) covers an overlap, an intervening marker, unchanged trailing rows, FIFO order and allocation refusal on both backings. The integrated tests compare every count, ticket, pending count and callback observation with a scalar-only drain over 14 starting budgets including 0, 1, 256 and 257. A callback recursively drains one job. A separate case spills a marker past 4,096 payloads. Faults after the native return, either count write, the cursor update or the rotation closed every alias. The sanitizer model checked 3,583 cases including all accepted lengths, malformed rows, barriers, a full ring, wrap and trim, plus 16 injected failures. Each K width passed 281 release tests and 82 overlapping fault tests. Each Rust trial passed 275 release tests. Release runs ignored 21 each. The original and starting ports reuse the previous pinned builds.

[observed] K and matched Rust produced identical offer and acceptance traces. At width four the owner accepted 6,408 / 43,650 / 6,408 pairs in 2,174 / 11,599 / 2,228 calls. At width eight only large changed, to 6,131 calls with 37 unused pairs read. With repeated children, 800 of 1,024 steps took the fallback and the other 224 never grouped. See `turns.csv`. The K and Rust controls retain their original request counts and peak requested heap bytes for all ten jobs, with zero residuals. All layout dumps matched across 39,365,906 bytes.

### Processing live counts in Rust

[observed] `src/direct-store.rs` implements the same ticket and queue rules in Rust with access to live slots on each iteration. It inspects up to eight pairs, updates them immediately and can read a just-updated value on a later pair. This removes the second array representation and cross-pair conflict scan together. Self-edges, retirement, callbacks and spill still use the scalar path. The original Rust has no ticket ledger. All three Rust comparisons matter.

[observed] `study/summary.csv` gives 41 paired rounds on an M5 Ultra after warmup, randomized by job and implementation, with sign intervals using ranks 9 and 33 for 264 contrasts. Values are median changes in time relative to the starting implementation of the same language. The layout aggregate is the geometric mean of three ratios within each round. Negative is faster.

| Job | K one pair | K up to four | K up to eight | Direct Rust vs matched starting Rust |
| --- | ---: | ---: | ---: | ---: |
| Ordered | −31.93% | −41.19% [−43.25, −39.39] | −41.04% [−42.09, −39.06] | −55.45% [−57.57, −52.13] |
| Across pages | −30.16% | −40.50% [−42.69, −37.74] | −39.13% [−40.63, −36.18] | −54.20% [−55.73, −50.94] |
| Repeated | −7.87% | +8.60% [+4.77, +12.29] | +14.59% [+11.54, +17.14] | −5.99% [−8.57, −2.19] |
| Three layouts | +0.11% | −0.32% [−2.10, +2.45] | −1.22% [−3.54, +1.61] | −1.54% [−4.29, +2.17] |

[observed] On ordered children, four-pair K took 16.32 µs versus 27.79 µs for the starting K, 14.23 µs for matching Rust, 11.69 µs for direct Rust and 10.65 µs for original Rust. Four-pair K was 15.55% slower [+11.47, +19.83] than matching Rust and 54.65% slower [+49.03, +62.15] than original. Direct Rust was 9.93% slower [+2.14, +15.65] than original on ordered children and 160.16% slower [+154.38, +163.40] on repeated children. Removing staged copies alone cannot explain the latter.

[observed] The layout aggregate at width four was +1.95% [+0.17, +5.07] against matching Rust and +4.47% [+2.19, +7.72] against original Rust. The unchanged binary repeat measured +0.06% [−1.59, +2.94]. On retained the linked host drain grew from 1,136 to 1,893 static instructions with a frame of 768 bytes instead of 672. Its executable gained 3,712 bytes of text. The new method had 178 instructions and a 128-byte frame. These counts measure linked code size, not executed instructions.

[inferred] No width qualified for confirmation under `amendment.md`. Keep the regression and [verification findings](0035.002-native-boundary.rfc.md#checking-rows-of-interleaved-work) and leave the new entry out of production. The host has to mirror positional fields and coordinate three updates. Try keeping live counts and the chunk cursor together in K behind one exclusive borrow. The previous [separate count table](#cost-of-owning-the-counts) still crossed on each release. Test cursor progress against the direct Rust control and include self-edges, a child that dies, mixed scalar work and callbacks. Preserve the release budget, no early retirement, refusal, stale rejection, poison and FIFO order as observable guarantees.

## Live child cursors

[observed] In [the previous trial](#interleaved-chunk-heads), repeating the same ID forced 800 of 1,024 steps back through the scalar path. `Laser-Live.gGQt6L` tests the same release operation against live values. All comparisons use Exact3 `b08a67701b07` on an Apple M5 Ultra for continuity. This is a port experiment. Original Rust remains in place.

[observed] Rust now lends two flat tables for one exclusive call. A claim row holds a never-reused fragment ID, a count and a ticket balance. A cursor row holds a position, length and up to 32 ID and slot pairs gathered at publication. Its one-based index lives above the low four bits of the queue tag. Rust holds the original shared list until the final step. Empty claim rows and cursor rows use separate free lists. A reused claim must still match its ID. The descriptor number has no generation. Its lifetime depends on one outstanding queue entry and one corresponding Rust payload. The host never exposes the number or recycles it before consuming that entry.

[observed] The [K helper](../crates/laser-emit-c/src/owner_tests/live_step.lsrk.in) spends one ticket before deciding whether the next child can take a ticket. If both IDs match, the next reservation uses the post-spend count and balance, including the free-hold check. Later steps see all earlier writes. The [loop](../crates/laser-emit-c/src/owner_tests/page_queue.lsrk.in) stops at the original job count, the remaining budget, a barrier, retirement or the end of a list. Rust rotates the accepted payloads once. Spill disables rotation. Rust handles final steps and ownership transfer under the existing interruption guard. A fatal result, even after a valid prefix, closes all aliases. Cursor allocation refusal can use the ordinary scalar job. Claim storage still requires memory proportional to the peak number of live claims. There is no claim that the whole drain is allocation-free.

[observed] The comparison against the scalar path covers recursive callback entry, spill, same-ID continuations, actual retirement, 14 starting budgets, 124 overlapping lists, reuse after page retirement and 32 lists full of one ID. Both K and matched Rust completed 992 of 1,024 steps directly on all three isolated orders. Only the 32 endings fell back. On retained, large and grid they completed 6,408 / 43,650 / 6,408 of 6,837 / 49,178 / 6,837 steps. Every measured sequence of visits and progress agreed in separate instrumented builds. The binding tests cover ordinary and paged backings, an intervening marker, refusal and a stale ID after partial progress. The sanitizer model checked 3,495 valid cases through width 256, 23 fatal input rejections, three ordinary stops and 64 interrupted operations. See `turns.csv`, `live/model.log` and `src/live-tests.rs`.

[observed] The timing plan is in `plan.md` and `study/summary.csv` records 41 paired rounds after warmup. The table gives median percentage changes in time with sign intervals using ranks 9 and 33 across 176 contrasts. Negative is better. The layout summary uses the geometric mean of time ratios within each round. The repeat of the identical binary gave −0.46% [−2.46, +1.92] there. The section timer includes descriptor setup and drain. It excludes initial fragment construction and final external release. The layout jobs measure the surrounding workload as well.

| Live K | vs starting K | vs equivalent Rust | vs original Rust |
| --- | ---: | ---: | ---: |
| Ordered | −53.22% [−56.04, −48.97] | +25.23% [+16.35, +36.91] | +20.14% [+13.84, +28.95] |
| Across pages | −53.66% [−55.83, −51.13] | +24.72% [+18.95, +32.56] | +22.06% [+11.36, +28.77] |
| Repeated | −57.98% [−60.07, −55.39] | +27.42% [+18.95, +33.59] | +29.54% [+21.14, +38.53] |
| Three layouts | +0.32% [−2.83, +3.81] | +2.73% [−1.00, +7.51] | +3.40% [+1.26, +8.54] |

[observed] Repeated children took 30.17 µs in starting K, 33.18 in four-pair K, 37.29 with the new storage but scalar execution, 13.04 with live K, 9.85 in equivalent Rust and 9.92 in original Rust. The earlier direct Rust control took 25.92. It still excluded same-ID pairs. The new equivalent Rust changed repeated time by −1.13% [−4.52, +10.30] against original Rust, which leaves parity unresolved.

[observed] K insertion regressed 7.95% [+2.92, +13.91] and burst regressed 6.97% [+2.92, +9.72] against starting K. The control with the same storage and scalar execution regressed 8.82% and 6.97%. Its Rust counterpart regressed 9.17% and 7.81% against starting matched Rust. Repeated children cost 14 more allocation requests and 24,632 extra bytes at peak versus starting K. Retained, large and grid added 7,256 / 205,112 / 13,400 bytes. All ten jobs had zero residual measured heap bytes. Layout output matched across 39,365,906 bytes. The measurements cover requested bytes and exclude allocator overhead.

[inferred] Moving the cursor and live updates together solved most of the repeated-ID penalty. The new storage costs time even where it cannot accelerate the work. The [code generation diagnostic](0035.002-native-boundary.rfc.md#bounds-in-the-live-cursor-loop) examines the remaining K cost separately. Keep both live tables experimental and production Rust unchanged.

### Review and page control

[observed] [Astra](reviews/0035-live.astra.md) and [Neon](reviews/0035-live.neon.md) recommended moving beyond the global tables. Astra suggested a bounded set of distinct claims for a future integrated profile. Neon called out insertion and the remaining cost in retained and grid. [Fable](reviews/0035-live.fable.md) requested one Rust page control first. All three opposed adopting the tables. The comparison matches release semantics and representation. Rust can iterate typed rows, hoist a minimum and inline the ticket and queue operations. The K method uses positional indexing and an external call with a fatal result. Original Rust does not track tickets. None of these contrasts measures call overhead in isolation.

[observed] Astra's same-head reuse case now frees the first descriptor with another still queued and binds a different list to the freed number. It checks cursor identity and payload order through each partial drain. Injecting a stale successor after one successful step closes the store in both languages. All 23 fragment tests in `live/{kkw,rrq}-reuse.log` and `tuned/kkw-reuse.log` passed. This tests the host protocol and cannot make a generationless descriptor safe to expose. Fable's vacant-slot case places free-list link 2 where ID 2 is expected, once as a head and once as a successor. All eight sanitizer builds rejected both without mutation, bringing the fatal input count to 25. The [binding regression](../crates/laser-emit-c/src/owner_tests/release.rs) also tries a matching free-list link after a committed step.

[observed] The identical-executable section repeats were omitted from the packet excerpt. In `study/summary.csv` they were +0.07% [−6.96, +5.42] ordered, −0.32% [−5.20, +7.86] across pages and −1.17% [−9.39, +7.81] repeated. In `diagnostic/summary.csv` all three also included zero.

[observed] In `src/same-store.rs` the direct Rust path also spends first when both IDs match. It verifies a spare hold and writes the net balance once. The earlier direct path fell back. This control kept the eight-step cap and page layout and passed 276 release tests, 21 ignored. All ten heap profiles matched the earlier direct implementation. `page-control/summary.csv` has 31 new paired rounds, ranks 6 and 26 over 55 contrasts. Repeated-child time fell from 26.65 µs to 11.49 µs, −57.13% [−59.68, −53.26]. Its repeat was −2.60% [−8.70, +3.26]. Against live Rust it was 10.15% slower on repeats [+1.67, +16.44], 9.14% faster on insertion [4.45, 16.14] and 6.83% faster on burst [0.57, 12.93]. The layout change was −0.28% [−7.03, +4.43]. Against the K helper its repeated time changed by −5.46% [−13.22, +4.03], an unresolved comparison. The broader intervals make this run a poor basis for ranking small differences.

[inferred] The major repeated-ID gain is possible on the original pages. It does not require the global tables. Keep the checked post-spend rule and the two-table example as regressions. Defer a permanent interface. The next integrated question is the cost of creating and publishing a fragment into the original pages, including its space hold, ID and queue obligations. Profile that path on retained and grid before pursuing another release-only change.

## Reserving fragment IDs

[observed] `Laser-Place.dah8JK/routes.csv` replays all three creation sites on the original pages of Exact3 `b08a67701b07`. Every insert in the three layout jobs used an existing space. On retained, large and grid, 534 of 598, 12,326 of 12,338 and 1,068 of 1,196 inserts also retained a line list. That retain falls between the space hold and the ID request. The earlier [combined operation](0035.002-native-boundary.rfc.md#combining-operations) skipped those cases. The other two sites accept new constraint data and had no traffic on these layouts.

[observed] The new [owner method](../crates/laser-emit-c/src/owner_tests/page_queue.lsrk.in) authorizes the half-open range from the current ID to a strictly greater limit. It rejects overlap, replay, gaps and empty or reversed ranges. The adapter requests 256 IDs, saturating at the reserved sentinel. Its exclusive counter advances once per issued ID. A reservation allocates no pages, creates no reference and promises no release work. Each publication still takes all the original holds and commits a single page entry under the interruption guard. The graph, Rust cursor and directory live and die together. Aliases share one store. No other operation can issue IDs. K checks the reservation boundaries. The host must enforce exclusive use of the range.

[observed] In separate trace builds the paired K and Rust implementations issued the same sequence of IDs for the same space, child-list emptiness and optional holds as the two starting implementations. The new graph authorized IDs in 3 / 49 / 5 calls on retained, large and grid. On the empty insert workload the count fell from 16,384 to 64. These counts omit all other calls. The [binding test](../crates/laser-emit-c/src/owner_tests/release.rs) checks two independent owner slots and both backings with allocation refused. The reservation method has no outstanding check sites. The verifier does not prove correct publication by Rust.

[observed] On the range path the integrated release suite passed 282 tests in K and 276 in matched Rust, with 21 ignored in each. Original Rust passed 262, with the same 21 ignored. The separate K fault configuration passed 83, including a failure after native reservation and before the host received the result. Cuts before issuance, between issuance and publication and after publication closed both handles. The short final range ended at the sentinel without wrapping. A separate test mixed all three creation APIs for 1,025 fragments, interleaved releases and single-step drains, and checked the next ID after the last page was freed. All nine builds agreed and matched 39,365,906 layout bytes. See `src/{end-tests,place-tests,cut-id,paths}.rs` in the bundle.

[observed] Relative to their starting implementations, K and matched Rust both added eight bytes of peak requested heap on all 13 workloads. Using a local Rust counter instead reduced the K graph configuration by eight bytes and left matched Rust unchanged. Request counts were stable within each language. The 117 profiles include host and native requests and all ended with zero residual measured bytes. They exclude allocator overhead. Insertion peaked at 4,208,056 bytes in range K and 4,199,504 in range Rust.

[observed] The K author writes a range check with named fields and a Boolean result. The host still has to model the range in two plain integers, keep it private and remember which graph authorized it. Neither syntax nor the generated binding prevents copying those integers into another store. Keeping the [publication protocol](0035.002-native-boundary.rfc.md#authorizing-a-range-before-publication) entirely inside one owning type matters more here than the spelling of the call.

### Publication timings

[observed] `Laser-Place.dah8JK/plan.md` and `study/summary.csv` cover 41 paired rounds after a warmup on an Apple M5 Ultra. Workload and implementation order were shuffled. The table gives median percent changes in elapsed time against the starting K port, except the repeat column which compares the same unhinted range binary with itself. Negative is faster. Sign intervals use ranks 9 and 33 for 238 contrasts. The layout summary is the geometric mean of three ratios per round. The section loops time 16,384 IDs with setup and teardown under one borrow. Insert includes full page publication, lined adds one hold of the same empty line list per fragment and burst includes cleanup.


| Workload | K range vs initial K | K range with inline hint vs initial K | Host counter vs initial K | Identical binary |
| --- | ---: | ---: | ---: | ---: |
| Issue IDs | +5.14% [+2.68, +8.24] | −53.84% [−55.49, −53.20] | −58.56% [−59.16, −57.64] | +0.41% [−2.56, +2.17] |
| Hold and issue | −12.02% [−14.28, −9.86] | −26.05% [−28.22, −23.84] | −30.02% [−30.93, −28.82] | −0.51% [−3.40, +1.59] |
| Insert | +10.52% [+6.57, +13.93] | −1.31% [−4.02, +1.56] | −1.49% [−5.25, +1.59] | −0.13% [−2.73, +4.57] |
| Insert with lines | +8.75% [+1.26, +13.15] | −1.75% [−7.13, +1.92] | −3.10% [−7.85, +0.33] | −1.14% [−4.50, +3.43] |
| Burst | +4.15% [+2.25, +8.09] | −0.75% [−2.27, +3.23] | +0.05% [−2.85, +2.82] | +0.14% [−2.78, +2.59] |
| Retained | +1.20% [−1.48, +5.13] | +0.16% [−3.47, +4.15] | +1.15% [−2.03, +4.40] | +0.15% [−4.81, +2.89] |
| Large | +1.78% [−2.75, +4.51] | −0.17% [−4.20, +3.68] | −0.27% [−4.23, +3.09] | −0.01% [−2.92, +5.15] |
| Grid | −0.53% [−3.84, +3.47] | +0.09% [−2.41, +3.47] | −0.08% [−2.83, +3.18] | −0.27% [−3.74, +2.44] |
| Three layouts | +0.44% [−1.33, +2.57] | +0.20% [−1.58, +2.10] | +0.33% [−1.29, +2.47] | −0.01% [−2.53, +1.94] |

[observed] The [inline hint](0035.002-native-boundary.rfc.md#authorizing-a-range-before-publication) recovered 9.76% [6.16, 13.40] of unhinted insertion time. Against its own matched Rust, the hinted K took 7.51% longer on insertion [5.08, 11.40], 6.88% longer with lines [4.75, 9.13] and 16.20% longer on burst [12.93, 18.39]. The three-layout change was +2.57% [−0.46, +4.59]. Against original Rust the changes were +13.01% [10.12, 17.06] insertion, +11.32% [8.89, 14.56] lined, −15.60% [−17.32, −10.62] burst and +4.07% [0.87, 7.03] across the layouts. Starting K already beat original Rust by 15.63% on burst. Starting matched Rust beat original Rust by 26.82% on the same job.

[inferred] Keep the original ID protocol. None of the alternatives warrants confirmation under the plan. One inlining decision can erase the benefit of reducing crossings. Moving issuance fully to the host still left a 12.41% insertion gap [6.78, 14.97] against original Rust. The results do not justify splitting responsibility for the counter or introducing a new language feature.

### Reservation review and follow-up

[observed] [Astra](reviews/0035-place.astra.md), [Fable](reviews/0035-place.fable.md) and [Neon](reviews/0035-place.neon.md) reviewed the same experiment and declined confirmation. Astra proposed a negative control on the private cursor. In `src/counter.rs` the test rewinds the host cursor to zero after issuing zero, then observes a duplicate without calling the owner. Both owners still refused an overlapping native reservation. The test never publishes the duplicate. It requires deliberately violating internal state. The range check cannot prove issuance uniqueness on its own.

[observed] Fable questioned setup costs. In `slopes/summary.csv`, 41 more rounds compare 16,384 and 65,536 operations with a dynamic bound. The per-round change in time divided by the additional 49,152 IDs gives median slopes of 1.438 ns in initial K and 0.687 ns with the hint, −52.46% [−53.68, −51.21] paired. Hinted K still took 10.38% longer [6.95, 13.55] than hinted Rust. Original and local Rust had slopes of 0.971 and 0.458 ns, outside the predicted 10% agreement. Both linked loops load and store the counter every iteration at different offsets. Local Rust also tests the interruption flag. Setup cost alone does not explain the difference. The slope includes the loop, checksum and compiler barrier. These are not costs of one instruction.

[observed] All three asked about space retention. `hold/summary.csv` replays the insertion sequences under one mutable borrow, with one synthetic key for each numeric ID and no intervening work. The actual layouts used 67, 15 and 137 distinct space IDs. None used space zero. Empty insertion and burst used only zero. The timed loop retained each ID, with no allocation requests. Outside the timer the driver released the extra holds and checked each nonzero key before and after final release. In 41 shuffled rounds, ranks 11 and 31 over 16 comparisons, K took 76.66% [48.73, 91.93] longer than matched Rust on retained, 61.27% [45.49, 75.11] longer on large and 83.21% [60.33, 94.76] longer on grid. Against original Rust the increases were 25.95%, 30.91% and 27.37%. With only ID zero the gap against matched Rust was 131.25%. The linked K loop still calls the checked native retain. The identical binary intervals all include zero.

[inferred] The large replay took 35.73 µs in K versus 20.60 in matched Rust. The full large layout took 58.47 ms in starting K. These separate measurements cannot be subtracted to apportion total time. Replay preserves ID order but changes keys, live state and interference. Even though the relative penalty is clear, the absolute difference is small at this frequency. Previous [whole-graph linking](#whole-graph-link-results) retained the native call. Treat targeted inlining as a compiler diagnostic. Prioritize the cost of an entire operation in the integrated subsystem before changing the retention protocol. Keep original Rust in production.

## Incremental line hashing

[observed] In the [retention profile](#profiles-of-space-retention), the existing Rust glyph loop accounted for 364 samples out of 5,379. The experiment in `Laser-Glyph.hEDwQp` pins Exact3 b08a67701b07. [Line hash](../examples/line_hash.lsrk) computes the budget window, every hash update and finalization. Rust retains the cursor state, traverses the slices, projects fields to records, chooses the part and compares candidates for equality. One 48-byte glyph value crosses by reference per glyph. No Rust data layout, owner, mutable alias or buffer pointer is shared with K. This is a partial port of the line interner. Production is unchanged.

[observed] The first trace differed after the first completed line. Rust prefixes the two-element inline extent with its length. Both the initial K and manually matched Rust omitted that length. The reference trace and an independent [byte stream regression](../crates/laser-emit-c/src/storage_tests/line_hash.rs) protect the two length prefixes. The final four traces agree on every exposed budget, partial digest and completion step across all three layouts. These layouts had no text ranges or atomics. An additional 4,096-record test exercises both, selection extensions, signed zero, NaN payloads, large indices, incomplete lines, appending and resumption. A further 1,000 budget triples include unsigned limits. The host interchange is specific to this 64-bit little-endian revision. It must be rechecked when Rust or the input schema changes.

[observed] The nine builds each passed 257 release tests of `exact-layout` and `exact-layout-block` with 21 ignored. The six new hash variants also passed the two extra tests. Every build reproduced 39,365,906 layout bytes. The K kernels with and without zero shortcuts respectively replayed 55/55 and 56/56 Lean sites. This verifies the checked operations in K. Hash agreement and Rust field projection are tested empirically. The separate allocation runs saw no heap requests inside the three standalone hash workloads. Against their respective graph baselines, hashing did not change request counts, peak requested bytes or residuals. These probes exclude stack and allocator overhead.

[inferred] Destructuring the Rust record helps expose missing fields. Manually repeating types, option tags and hashing order is still more error-prone than Rust's derived implementations. Constants for zero runs can be expressed as powers in Rust. The K version writes out the results. One kernel is insufficient reason to introduce a hash intrinsic or syntax. [Bounded cursor addition](0035.003-bounded-cursor-addition.rfc.md) addresses a separate, reproducible obstacle to writing ordinary checked arithmetic.

### Hash timings

[observed] On the shared Apple M5 Ultra, 41 randomized paired rounds with one discarded warmup gave the following changes in elapsed time in percent. Negative is faster. The rank 10 and 32 intervals use a Bonferroni bound across 105 contrasts assuming independent rounds. The median layout aggregate uses the geometric mean of the three ratios in each round. The identical binary control there was +2.21 [−8.65, +7.85]. Retain the wide intervals. See `study/paired.csv` and `study/summary.csv`.

[observed] Ship is the original. K and Rust implement the same zero shortcuts. Wire is optimized Rust behind the generated interface. Byte is K with literal byte mixing. Short and long have zero offsets and narrow indices. Rich includes wide indices, ranges, atomics and unusual float bits. Old and matched use the experimental K and equivalent Rust graph with the original Rust hash. Plus and both add the optimized hash in the respective language.

| Workload | k / ship | k / rust | wire / rust | k / wire | k / byte |
| --- | ---: | ---: | ---: | ---: | ---: |
| Short | -10.17 [-16.45, -4.51] | +15.48 [+6.94, +22.87] | +9.50 [+2.29, +14.18] | +6.20 [-2.32, +15.05] | -13.03 [-18.71, -6.09] |
| Long | -10.02 [-17.14, -3.67] | +13.18 [+5.39, +22.41] | +1.67 [-6.26, +6.54] | +12.98 [+2.71, +21.27] | -12.57 [-20.50, -6.01] |
| Rich | +3.97 [+0.85, +6.89] | +5.80 [+4.16, +9.60] | +3.65 [+0.36, +6.82] | +3.06 [-0.12, +5.85] | +0.71 [-3.02, +3.85] |
| Retained | -5.52 [-12.11, +14.15] | -3.65 [-14.05, +7.90] | -0.45 [-8.39, +11.57] | -1.23 [-15.54, +8.56] | -2.89 [-14.50, +6.40] |
| Large | -0.86 [-5.82, +4.39] | +2.10 [-6.46, +12.33] | +1.54 [-7.94, +13.27] | +2.36 [-4.62, +9.51] | -0.98 [-5.85, +4.07] |
| Grid | -3.21 [-14.80, +14.18] | +0.68 [-12.67, +15.25] | +3.66 [-6.74, +21.03] | -3.15 [-18.82, +8.97] | -3.56 [-16.08, +8.41] |
| Layouts | -2.20 [-8.15, +5.81] | -0.35 [-7.84, +4.90] | +0.84 [-5.02, +9.12] | -2.44 [-8.15, +2.92] | -2.53 [-9.02, +4.58] |

| Workload | plus / old | plus / both | plus / ship | both / matched | rust / ship |
| --- | ---: | ---: | ---: | ---: | ---: |
| Retained | -1.75 [-14.13, +11.70] | +3.41 [-10.67, +12.10] | +3.38 [-4.65, +19.20] | -0.13 [-4.98, +12.34] | +1.76 [-7.27, +13.07] |
| Large | -2.11 [-10.52, +4.70] | +2.58 [-4.28, +7.77] | +0.95 [-3.75, +4.89] | -2.50 [-7.46, +4.28] | -3.62 [-10.29, +6.09] |
| Grid | +1.39 [-4.79, +12.08] | +9.36 [-6.00, +20.80] | +8.64 [-0.60, +19.29] | -2.43 [-12.70, +5.25] | +0.04 [-15.19, +8.19] |
| Layouts | -1.74 [-5.89, +4.80] | +2.34 [-4.24, +11.15] | +4.25 [-0.39, +10.57] | -1.99 [-4.71, +3.25] | -0.35 [-7.97, +2.98] |

[inferred] Keep Rust. The savings against the shipping hash on short and long inputs do not survive the same optimization in Rust. On rich data K loses even to the shipping hash. The layouts are too noisy to establish parity. Isolate [the call and projection costs](0035.002-native-boundary.rfc.md#crossing-once-per-glyph) before considering adoption.

### Reviewing the hash and replaying glyph runs

[observed] [Astra](reviews/0035-glyph.astra.md), [Neon](reviews/0035-glyph.neon.md) and [Fable](reviews/0035-glyph.fable.md) all recommended keeping Rust. The revised oracle varies position and source fields independently, includes each offset zero by itself, and exercises both sides of the narrow integer tests. A separate test changes one bit in each of 43 projected fields. Each change altered the result. The Rust binding initializes outputs before calling the separate Rust object. At this pin `layout/api/src/lib.rs` returns the raw state from `DefaultHasher::finish`. A replacement hasher need not do so. The evidence script checks the embedded prime powers. A claim about the Rust format beyond this pin would require a separate contract.

[observed] The [second experiment](0035.002-native-boundary.rfc.md#separating-the-serial-computation-from-call-frequency) retained the combined branch and rejected batching and narrow ID specializations. The [verifier change](0035.003-bounded-cursor-addition.rfc.md#revised-scope-and-replay) then allowed the natural checked sum. Final K passed all 259 release tests (21 ignored), including the two additional oracle tests. All 44,184 logged steps still matched the reference. The host retained the same requested heap peaks in bytes on retained, large and grid at 1,014,731 / 15,471,378 / 1,206,283 for the original graph with either hash, 1,004,115 / 15,477,210 / 1,180,859 for the K graph and 996,203 / 15,469,554 / 1,167,571 for the checked Rust graph. All residuals were zero.

[observed] The new replay uses actual glyph values from all 14,528 nonempty runs in the three layouts, in order. It starts a fresh hasher per run, offers the observed budget of 256, adds glyphs and consumes the partial digest and remaining budget. Every pair matched Rust before timing. This deliberately omits interner lookup, empty calls and metadata. All 112,377 glyphs qualified for the fast path. Rich inputs remain essential. Layout timings still govern adoption.

[observed] In `confirm/summary.csv` the final K source is `final`. Initial K with separate zero shortcuts is `k`. Optimized Rust with the same combined branch is `jump_r` inlineable and `jump_w` behind the identical ABI. The graph versions with final K and optimized Rust hashes are `finalplus` and `finalboth`. As before `old` uses the K graph with original Rust hashing. The identical executable control repeats final. These are percent changes in elapsed time over 41 new randomized pairs, ranks 9 and 33 across 96 contrasts.

| Workload | final / ship | final / k | final / jump_r | final / jump_w |
| --- | ---: | ---: | ---: | ---: |
| Short | -25.61 [-26.60, -24.08] | -25.25 [-27.97, -17.68] | +10.73 [+7.90, +12.54] | -1.43 [-3.81, +1.09] |
| Long | -31.26 [-32.69, -29.02] | -28.75 [-33.10, -21.69] | +2.48 [+1.26, +3.84] | -0.75 [-3.14, +0.14] |
| Rich | -1.05 [-3.13, +0.01] | -4.91 [-6.65, -2.49] | +7.50 [+4.12, +8.71] | +2.29 [+0.91, +5.09] |
| Replay | -22.88 [-25.47, -21.12] | -26.34 [-31.92, -22.30] | +27.07 [+23.43, +29.37] | -2.18 [-3.12, +0.88] |
| Retained | -4.22 [-7.01, +0.38] | -0.87 [-3.63, +3.88] | +1.10 [-5.74, +6.70] | +0.22 [-3.83, +3.03] |
| Large | -1.01 [-3.42, +2.48] | +0.90 [-2.46, +10.60] | +1.69 [-1.75, +7.07] | +0.42 [-3.01, +5.15] |
| Grid | -3.58 [-6.80, +1.22] | -0.53 [-3.95, +5.60] | +1.13 [-1.78, +5.32] | +0.23 [-1.67, +5.27] |
| Layouts | -2.60 [-4.37, +0.85] | +0.05 [-2.87, +3.51] | +0.52 [-1.82, +4.25] | -0.58 [-3.17, +2.81] |

| Workload | finalplus / old | finalplus / ship | finalplus / finalboth | repeat / final |
| --- | ---: | ---: | ---: | ---: |
| Retained | -0.83 [-4.28, +1.68] | +5.52 [+3.25, +10.47] | +5.60 [+1.47, +10.81] | +0.04 [-3.33, +3.42] |
| Large | -2.38 [-6.67, -0.23] | +1.97 [-0.56, +9.06] | +2.61 [-2.12, +13.63] | -1.47 [-5.66, +2.69] |
| Grid | -0.82 [-4.37, +4.63] | +2.06 [-1.32, +7.58] | +3.24 [+0.62, +11.05] | +0.37 [-4.16, +4.03] |
| Layouts | -1.56 [-4.21, +0.92] | +3.62 [+1.78, +9.28] | +4.18 [+1.56, +9.44] | -0.31 [-1.90, +3.72] |

[observed] On replay the median per executable was 4.716 ms for shipping, 4.994 for initial K, 3.644 for final K, 3.706 for equivalent Rust behind the ABI and 2.858 for inlineable optimized Rust. Separate Rust versus inlineable Rust was +29.28% [24.89, 31.53]. Final K versus the same branch before simplifying the window was +0.07% [−1.84, +1.59]. Timing includes `finish` on each run. This is not an estimate of a pure function call cost.

[inferred] The measured benefit is from skipping serial work. The remaining cost is consistent with losing inlining and materializing records across the interface. On retained and grid, the combined port still regresses against its optimized equivalent. Keep Rust for the interner and lifetime graph. The recorded glyph inputs cover only the fast case. Neither this replay nor the isolated long line settles layout parity.

[observed] [Cross-language optimization](0035.002-native-boundary.rfc.md#looking-inside-a-glyph-run) brought the best replay experiment to +0.54% [−3.55, +2.14] against equivalent Rust built with the same linker. The same build still lost on short and rich inputs. No individual layout established parity and this configuration has not been tested with the larger K graph. The measured change against shipping Rust on replay must not be quoted as an Exact3 layout speedup.

### Testing compiler-built bitcode in the graph

[observed] The [reviewed archive experiment](0035.002-native-boundary.rfc.md#opt-in-bitcode-archives) now runs the ordinary K sources through `laser build --release --thin-lto`. No C edits or forced inlining. The consumer still submits Rust records and owns the graph lifetime. All 58 hash, 19 space key and 5 fragment count sites passed Lean. The K graph owner is still a regular native archive. The consumer, code generators and final native optimization remain trusted.

[observed] Exact3 `b08a6770` in disposable checkouts passed 259 release tests (21 ignored) for both the optimized K hash on the Rust graph and the combined K graph with all three stateless modules in bitcode. Each agreed with the Rust oracle on 44,184 intermediate states, 14,528 replay outputs and 39,365,906 layout bytes. All 43 single-field changes were detected. Metered requests and peaks were unchanged by the bitcode switch within each graph. The three section drivers allocated nothing during the measured step. All layout residuals were zero in separate instrumented runs.

[observed] `Laser-Thin.weDYGh/follow/summary.csv` uses the same 41 paired rounds and simultaneous intervals as the [hash comparison](0035.002-native-boundary.rfc.md#matched-target-results). The first column changes only the hash archive within the K graph. The next switches all three relative to the same native K graph. The last two compare that full experiment with its optimized Rust equivalent and with stock release Rust. Values are paired time changes in percent.

| Layout | Hash only vs native K | All three vs native K | All three vs optimized Rust | All three vs shipping Rust |
| --- | ---: | ---: | ---: | ---: |
| Retained | +0.22 [−1.83, +3.40] | −0.35 [−1.76, +2.46] | +2.19 [+0.27, +5.02] | +6.29 [+3.57, +8.92] |
| Large | −0.20 [−3.07, +2.68] | +0.40 [−1.71, +3.31] | +2.83 [−0.20, +6.09] | +1.93 [−0.21, +5.55] |
| Grid | +0.98 [−2.62, +4.45] | −0.48 [−2.75, +1.75] | +2.04 [−0.34, +4.28] | +1.60 [−1.49, +4.63] |
| Geometric mean | 0.00 [−1.28, +2.14] | −0.17 [−1.35, +1.52] | +2.52 [+0.85, +4.53] | +2.99 [+1.77, +4.90] |

[observed] With only the hash port on the Rust graph, the three-layout mean was +0.15% [−1.34, +1.71] against the native K control, +0.21% [−2.18, +1.94] against equivalent Rust and −2.50% [−3.75, −0.65] against shipping Rust. The repeated identical executable gave +0.49% [−1.74, +2.05]. On the full K graph, linked retained text fell from 1,049,612 to 1,046,412 bytes.

[inferred] Keep shipping Rust. Neither comparison resolves the remaining cost of retained layout. Profile the graph's actual retained operations separately from the line hash and isolate the cost of constructing and consuming the records in short lines. Keep these comparisons before any replacement.

## Retained layout and the hash boundary

[observed] `Laser-Fields.tggtZ8` revisits the same Exact3 pin `b08a67701b07` on an M5 Ultra. `profiles` samples four of the preceding release executables during 4,000 retained iterations each. Of 8,549 main-thread samples for the combined K graph, 309 ended in the glyph function, 101 in the header and 37 in the tail. Owner methods `advance`, `complete` and `probe` had 74, 77 and 82 respectively. Ticket planning and application had 63 and 25. The Rust host's `finish_fragment` and one nested closure had 141 and 71. See `counts.log` and `generated/native-graph/layout_graph.rs`. Inlined work can move under another name. Sampling identifies places to test and cannot quantify the cost of crossing by itself.

[observed] A separately instrumented release build matched all three layout dumps. The frequent two-row completion with a surviving child and distinct successor recurred 6,408 times out of 7,255 retained completions, 43,650 of 57,405 large and 6,408 of 7,853 grid. Those counts agree with [continuing a child list](#continuing-a-child-list). Repeating that specialization or the [cursor experiment](#live-child-cursors) needs new evidence.

[observed] All 14,528 records in these three deterministic layout runs fit the head and tail in the remaining budget without text ranges, atomics or a selection extension. All 112,377 glyphs had small IDs, clusters and source positions and positive zero offsets. Live finish counts were one or two lines. The replay times only the recorded glyphs, window and a finish with count zero. It leaves out the metadata and the enclosing graph. See `observe`, `src/replay.rs` and `src/counts.py`. Rich and mixed inputs cover distributions the traces missed.

[observed] [The boundary study](0035.002-native-boundary.rfc.md#separating-the-caller-from-the-kernel) reproduced most of the short-line penalty with out-of-line Rust and closed the point estimate by exposing all five K functions to the optimizer. Splitting or packing the arguments did not reliably help. Forcing inlining tripled the caller frame in one case. The checked register return did not show a reliable integrated gain. The grouped width check accelerated the glyph replay by 29.28% but regressed rich text. In `widths` the full K graph with this check changed by −1.24% [−5.33, +1.40] against its predecessor, +3.41% [+0.05, +5.26] against equivalently optimized Rust and +1.77% [−1.31, +4.85] against shipping Rust on the three-layout geometric mean. Retained alone took 5.54% more time [+1.47, +10.87] than shipping Rust.

[observed] Separate allocation runs had zero residual bytes. Each hash change kept the request counts and high-water marks of the enclosing graph. The six metered isolated hash workloads made no allocation requests within a step. These are requested heap bytes, excluding input setup, stack and allocator overhead.

| Layout | Stock graph, requests / peak bytes | Combined K graph | Equivalent Rust graph |
| --- | ---: | ---: | ---: |
| Retained | 22,623 / 1,014,731 | 22,611 / 1,004,115 | 22,616 / 996,203 |
| Large | 734,037 / 15,471,378 | 734,029 / 15,477,210 | 734,034 / 15,469,554 |
| Grid | 39,879 / 1,206,283 | 39,864 / 1,180,859 | 39,869 / 1,167,571 |

[observed] With independent width checks and all five local inlining attributes, the combined K graph took 2.98% longer [+0.74, +4.79] than shipping Rust and 3.68% longer [+1.38, +5.54] than Rust using the same checks. Retained by itself was +2.80% [+0.60, +5.44] against shipping. The isolated hash on the stock graph showed a different result, −2.51% [−4.29, −0.03] on the layout mean against shipping. See `independent/summary.csv`, `directg` and `direct`. Keep the stock graph and the larger experiment separate in comparisons.

[observed] The [final diagnostic link](0035.002-native-boundary.rfc.md#when-the-backend-evaluates-both-arms) preserved the branches. Both language variants use the same extra LLD setting. Shipping Rust retains its release build. Table entries are paired percentage time changes from `Laser-Fields.tggtZ8/ifcvt`. The first two columns use the Rust graph with only the hash experiment. The last two switch the whole experimental graph. Optimized Rust uses the same algorithm as K in each comparison.

| Layout | Hash vs shipping | Hash vs optimized Rust | Combined vs shipping | Combined vs optimized Rust |
| --- | ---: | ---: | ---: | ---: |
| Retained | −4.11 [−5.53, −1.73] | +0.34 [−2.31, +2.06] | +2.80 [+0.14, +7.24] | +2.92 [−1.31, +6.08] |
| Large | −4.15 [−8.92, −0.67] | −0.79 [−5.89, +2.32] | +1.33 [−0.85, +3.42] | +4.34 [+1.68, +6.78] |
| Grid | −4.88 [−7.87, −3.31] | +0.35 [−1.78, +2.86] | −0.51 [−3.12, +3.41] | +2.32 [−0.45, +5.44] |
| Geometric mean | −5.02 [−7.31, −2.90] | −0.33 [−2.64, +1.38] | +0.86 [−1.32, +5.05] | +2.52 [+0.59, +4.88] |

[observed] The geometric mean is calculated within each round before taking the median. The small hash-only changes in the link alone remained unresolved on all three layouts. All seven K builds of the two width experiments preserved 44,184 intermediate trace rows and 39,365,906 output bytes, and detected all 43 field changes. See `src/edge.rs` for the per-prefix checks covering wide values and float bits. The integration experiments ran in temporary copies of Exact3.

[inferred] The hash-only improvement over shipping includes the alternate arithmetic and a changed host link. It does not establish an independent K advantage. Keep Rust in place. With the hash held fixed, measure which owner or ticket operations still account for the large-layout gap. Keep the Rust graph, its host and the release link fixed when varying a single operation.

## Portable line hash

[observed] The [byte extraction experiment](0035.002-native-boundary.rfc.md#extracting-bytes-before-widening) updated the [K example](../examples/line_hash.lsrk). It keeps the 32-bit arithmetic until one byte has been selected. The ID pair and source pair have independent short paths. Nonzero offsets still contribute their original bits. In `Laser-Branches.rwaBiu`, `src/byte_oracle.c` compared 131,072 prefixes of a deterministic byte stream with ordinary native code and a prefixed ThinLTO build with all checks forced. The final example's native and ThinLTO archives each matched the corresponding measured archive byte for byte.

[observed] `timings/summary.csv` uses the same 41 paired rounds and simultaneous intervals as the isolated results. Values are percent time changes. The first three columns keep the shipping graph. The last two include the experimental lifetime graph, constraint keys and fragment counts. Matched Rust uses the independent checks and extracts bytes at the original field width.

| Layout | Hash vs previous K | Hash vs shipping | Hash vs matched Rust | Combined vs shipping | Combined vs matched Rust |
| --- | ---: | ---: | ---: | ---: | ---: |
| Retained | −1.00 [−4.14, +1.84] | −4.54 [−6.99, −2.88] | +0.21 [−3.14, +2.64] | +3.66 [+0.24, +6.73] | +3.97 [+0.51, +5.82] |
| Large | −1.50 [−3.72, +2.22] | −2.94 [−4.43, +0.45] | +2.48 [−2.06, +5.64] | +1.45 [−1.28, +3.42] | +3.88 [+0.17, +7.52] |
| Grid | −1.46 [−4.51, +1.07] | −3.76 [−6.84, −0.75] | +0.28 [−2.74, +2.74] | +1.13 [−1.72, +3.48] | +1.89 [−1.10, +4.62] |
| Geometric mean | −1.25 [−3.20, +0.66] | −3.76 [−5.55, −1.66] | +0.66 [−1.54, +2.40] | +2.18 [−0.58, +4.12] | +2.76 [+0.60, +5.14] |

[observed] All 17 builds matched 14,528 replay results and 39,365,906 layout bytes. Separate allocation runs repeated the [previous request and peak counts](#retained-layout-and-the-hash-boundary) on each corresponding graph. The six metered isolated workloads made no requests during a step. The three integrated steps returned to the initial live byte count.

[inferred] Keep Rust. Faster hashing in isolation did not establish a layout improvement over the preceding K version. Even with inlining, the whole graph's paired geometric mean against matched Rust was +1.93% [−1.22, +4.38]. Hold the exact hash object and caller fixed for the next comparison and isolate the graph from ticket and key operations.

[observed] `loop`, `loopg`, `newobj`, `hot` and `hotg` each passed 260 release tests with 21 ignored, rejected all 43 mutations in the sensitivity check and reproduced the 44,184 trace rows. The additional 131,072-prefix test uses an independent C byte calculation. Lean approved the checked K operations. Hash equivalence, C lowering and the consumer's link are outside that proof.

## Separating the graph from counts and keys

[observed] `Laser-Graph-Costs.9iQdAF` uses Exact3 `c412b1a326ed` on the shared M5 Ultra. The only change in the two layout packages since `b08a67701b07` was `layout/api/src/receipt.rs`. Shipping uses the original release build. Base uses the shipping graph with the portable K line hash and experimental ThinLTO link. Every experimental build holds that hash archive, adapter source and link options fixed. This controls the input to optimization. Final placement and inlining can still differ.

[observed] The experiment switches three parts of the port independently between K and Rust. The first owns storage, the release queue and ticket planning. The second computes individual count transitions in the host. The third prepares constraint keys. The eight combinations use separate preparation and lookup. Two additional cases fuse lookup with preparation in the K owner, varying count transitions. The full K port uses fusion and the extended graph from [the previous study](#portable-line-hash). The equivalent Rust port implements the new design with an inlinable owner. Its storage and failure paths differ. Both retain the Rust host.

[observed] After warmup, `timings/paired.csv` records 81 shuffled rounds including one repeat of the full K executable. Cells show median paired percentage changes in elapsed time, with sign intervals at ranks 25 and 57. The Bonferroni bound on family error across 112 contrasts is 3.56% assuming independent rounds. Layout summaries use equal geometric weights within each round. Repeat versus itself gave −0.21% [−1.82, +2.51] in aggregate.

| Layout | Base vs shipping | Rust port vs base | K port vs Rust port | K port vs base | K port vs shipping |
| --- | ---: | ---: | ---: | ---: | ---: |
| Retained | −3.42 [−6.16, −0.48] | +4.75 [−0.11, +8.18] | +2.67 [+0.72, +6.83] | +6.12 [+4.13, +11.05] | +3.95 [+0.64, +7.53] |
| Large | −2.43 [−5.48, +0.22] | +1.86 [−0.57, +5.25] | +1.19 [−1.00, +3.47] | +4.05 [+1.20, +5.87] | +0.74 [−2.33, +2.97] |
| Grid | −3.24 [−5.70, −1.63] | +3.17 [−0.11, +5.75] | +2.24 [+0.46, +3.80] | +5.13 [+2.21, +7.76] | +2.19 [−0.27, +3.93] |
| Three layouts | −3.46 [−5.50, −1.37] | +3.16 [+0.87, +5.26] | +2.26 [+0.17, +4.20] | +5.56 [+3.73, +6.93] | +1.64 [−0.22, +3.57] |

[observed] Within each round, average the four ratios that switch one part at fixed settings of the others, using a geometric mean. Across layouts the K owner cost +1.82% [+0.56, +2.54], individual count transitions −0.14% [−1.46, +0.93], keys +0.76% [−0.38, +1.75]. The two fusion contrasts averaged −0.40% [−1.27, +1.41]. The owner estimate was +1.48% in the first 40 rounds and +2.25% in the last 40. The Rust port versus base comparison was +3.71% then +2.26%.

[inferred] The owner difference includes the interface, validation, representation and optimizer visibility. These comparisons cannot price a call or be added together. Base combines a hash change and build changes. It is a useful integration control with Rust and K code. A faster hash can obscure costs elsewhere in the port. Keep both the original shipping comparison and the same-hash control.

## Work per fragment

[observed] Following [the independent reviews](0035.002-native-boundary.rfc.md#graph-cost-review), we instrumented isolated copies of base and both ports. `src/work.py` counts calls on pages storing fragments. Indexed operations are `get`, `get_mut`, `remove`, `insert_fresh_with`, `locate_fragment` and `consecutive`. The port also performs direct commits using a previously located page. These include applying one count update, taking a retired fragment or retiring a consecutive prefix. We count each prefix call once. Gather counts additional snapshots requested during completion. Two non-serializing passes matched exactly. Producing the dumps adds reads. These are source operations, with no claim about machine loads, cache misses or cycles.

| Input | Completed fragments | Callbacks | Indexed, base | Indexed, either port | Extra per completion | Direct commits | Gather | Bulk retirements |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Retained | 7,255 | 1,033 | 90,990 | 97,641 | +0.917 | 13,837 | 6,582 | 0 |
| Large | 57,405 | 2,810 | 651,929 | 696,743 | +0.781 | 105,036 | 47,631 | 0 |
| Grid | 7,853 | 1,033 | 114,311 | 120,951 | +0.846 | 14,499 | 6,646 | 0 |
| Burst | 65,536 | 53,248 | 305,840 | 179,344 | −1.930 | 4,576 | 0 | 65,520 |

[observed] All three hosts used 256-byte fragment slots. Callback counts, continuation counts, drain calls, completions, survivors and retirements agreed, counting bulk rows too. Both ports had identical host counts. Of the gathered snapshots, 6,582, 47,631 and 6,582 were continuations. The other 64 on grid were children. The burst entered the bulk path 4,560 times. The three layouts tested for a prefix 412, 7,974 and 935 times and retired zero fragments through it.

[inferred] The burst exercises a different algorithm. On real layouts the port reads a successor's fragment slot to authorize a future ticket and revisits the slot to commit it. The original queues a continuation without this accounting. The difference motivates isolating the extra directory work while preserving validation and publication order. A count of operations alone cannot establish its cost.

## Queue helper placement

[observed] In `Laser-Graph-Costs.9iQdAF` the owner rebuilt from generated C with unchanged flags matched the native archive byte for byte. `src/queue.py` changed only inlining requests on static C helpers. The portable K source, Rust host, bindings, status checks and object format stayed fixed. The owner retained 156 runtime checks and 280 of 436 portable sites approved by Lean. The manual requests and machine code lie outside that proof.

[observed] After a separate warmup we ran 61 shuffled paired rounds with ranks 17 and 45 across 75 contrasts, using the same method as [the graph comparison](#separating-the-graph-from-counts-and-keys). This is a separate family. The table compares each variant with the original K port. A repeat of the original gave +0.35% [−0.98, +1.71] across layouts. Burst is diagnostic.

| Layout | Keep trim separate | Also inline consume | Inline enqueue only | All three requests |
| --- | ---: | ---: | ---: | ---: |
| Retained | +0.09 [−2.94, +3.21] | +0.05 [−2.84, +2.18] | +0.99 [−1.57, +3.98] | −0.85 [−3.02, +3.06] |
| Large | −0.01 [−3.17, +1.62] | −0.82 [−3.24, +0.59] | −1.07 [−3.59, +1.75] | −1.35 [−3.63, +0.41] |
| Grid | +0.89 [−2.42, +4.01] | −0.96 [−3.95, +4.05] | −0.14 [−2.94, +3.59] | −1.05 [−2.63, +2.64] |
| Three layouts | −0.12 [−2.22, +2.58] | −0.83 [−2.52, +1.21] | +0.03 [−1.47, +2.59] | −0.97 [−1.94, +1.70] |
| Burst | −1.17 [−5.17, +1.78] | −3.37 [−5.90, +0.40] | −1.25 [−3.75, +1.79] | −2.64 [−6.60, +0.82] |

[observed] With all three requests, the separate consume and enqueue symbols disappeared. Completion grew from 326 to 545 instructions, advance from 387 to 585, and retained text by 1,152 bytes. Against the Rust implementation of the port, burst still took +9.01% [+4.32, +13.81] despite taking −18.98% [−21.69, −15.82] against shipping. On the three layouts the unmodified K port took +1.77% [+0.07, +3.19] against the Rust port and +5.32% [+2.72, +7.84] against base. The Rust port took +3.76% [+0.92, +5.75] against base. The repeated controls use the same executables. Their two runs cannot establish robustness to changes in code placement.

[observed] For each of 16 builds, all 39,365,906 serialized bytes matched and 257 release tests passed with 21 ignored. Each of the five queue variants passed a two-slot sanitizer test with 498,230 FIFO items, six forced bounds failures, 4,096 retention cases and an independent slot check. The [generated binding test](../crates/laser-emit-c/src/owner_tests/release.rs) now interleaves wrapped queues on two slots in both contiguous and paged storage. It checks distinct host payloads, zero budget, callback stops and no allocation attempts during draining.

[observed] Separate memory runs, as requests / peak live requested bytes. These count Rust and native arena requests, including reallocations. External owner storage and scratch are excluded. All runs returned to their starting byte counts. Neither inlining requests nor count or key selection changed these figures at fixed ownership.

| Input | Shipping or base | Rust owner in port | K owner in port |
| --- | ---: | ---: | ---: |
| Retained | 22,623 / 1,014,731 | 22,616 / 996,203 | 22,611 / 1,004,115 |
| Large | 734,037 / 15,471,378 | 734,034 / 15,469,554 | 734,029 / 15,477,210 |
| Grid | 39,879 / 1,206,283 | 39,869 / 1,167,571 | 39,864 / 1,180,859 |
| Burst | 8,583 / 4,939,364 | 8,525 / 4,577,096 | 8,521 / 4,585,648 |

[inferred] Defer all four variants. None met the preselected 1% layout improvement with an interval below zero and no resolved layout regression. Keep Rust in Exact3. Use the [work counters](#work-per-fragment) and [review findings](0035.002-native-boundary.rfc.md#graph-cost-review) to choose the next comparison.

## Looking up a successor on the same page

[observed] The follow-up to [the graph review](0035.002-native-boundary.rfc.md#graph-cost-review) counted how often the next fragment of a child list occupied the same 256-slot page as the current fragment. Both ports repeated the counts twice, with no identical current and successor IDs. In `Laser-Graph-Costs.9iQdAF/reuse` the same-page counts were 3,562 of 6,582 on retained, 47,393 of 47,631 on large and 3,413 of 6,582 on grid. Burst had no continuations.

[observed] `src/near.rs` changes the Rust adapter used by each port. During the existing directory borrow the adapter can read the successor from the head's page if both fragment IDs identify that page. It checks the page number and live slot. Other successors and all other children use the ordinary lookup. The adapter retains ticket validation and applies counts in the original order. No position is carried to the next call. The K source, generated objects, queue ownership and ABI are unchanged.

[observed] Each candidate matched all 39,365,906 layout bytes, request counts and peak requested bytes of its control and passed 257 release tests with 21 ignored. Four focused tests checked 100 pairs including equal IDs, page boundaries and high IDs, and rejected an empty slot, a missing page and a stale position after moving a different page into its place. The position test covers this particular displacement. It is no guarantee across arbitrary mutations.

[observed] The three fresh control builds matched the previous executables byte for byte on every layout. `near/summary.csv` uses one warmup and 61 new paired rounds, ranks 17 and 45 over 64 contrasts under the [same assumptions](#separating-the-graph-from-counts-and-keys). The original and rebuilt arms give extra observations of the same machine code.

[observed] The Rust port still cost +3.78% [+2.71, +5.58] against base in the fresh builds and +2.90% [+1.20, +4.63] in the original builds. The unmodified K port took +5.77% [+3.55, +6.94] against fresh base. Repeating the fresh K executable gave −0.07% [−1.31, +1.76]. Each cell below is the paired percentage change in elapsed time. The first two comparisons use fresh controls without the shortcut.

| Layout | K with vs without shortcut | Rust port with vs without shortcut | K vs Rust, both with shortcut | K with shortcut vs base | K with shortcut vs shipping |
| --- | ---: | ---: | ---: | ---: | ---: |
| Retained | +0.86 [−1.46, +2.97] | +0.21 [−1.73, +2.18] | +2.81 [+0.63, +5.22] | +8.62 [+6.76, +10.59] | +3.62 [+1.06, +6.21] |
| Large | +0.86 [−2.18, +2.73] | −0.49 [−3.16, +2.08] | +1.72 [−1.22, +3.67] | +3.71 [+1.36, +6.20] | +0.85 [−0.50, +2.91] |
| Grid | −0.81 [−2.34, +1.14] | −0.76 [−2.66, +0.48] | +2.69 [+0.59, +4.66] | +4.95 [+3.23, +7.04] | +2.62 [+0.95, +4.42] |
| Three layouts | +0.18 [−1.20, +1.79] | −0.73 [−2.10, +0.84] | +2.33 [+0.69, +3.26] | +5.96 [+4.65, +7.37] | +2.42 [+0.93, +3.34] |

[inferred] Stop the shortcut trial. Neither implementation met the preselected layout criterion. Even on large, where the page matched 99.5% of the time, we could not resolve a saving. Reusing the index still requires the snapshot, ticket validation and commit. Keep the ordinary lookup and shipping Rust. Before another graph optimization, isolate the cost of tracking the pending child hold itself. A change would need to preserve duplicate references, interrupted publication, progress budgets and reentrant callbacks. Do not infer a need for an ABI change.

## Reserving child references

[observed] `Laser-Child-Holds.AK7BxR` compares two ways to reduce the [extra work per fragment](#work-per-fragment) on Exact3 `c412b1a326ed`. Both leave one queue job per active traversal. A step still consumes one occurrence. The eager version reserves all references when a chunk loses its last owner. The late control waits until each step to assign that reference. Both remove the successor row from the K call. Each has a corresponding Rust port with the same policy. Base, shipping and the existing ports are the [graph comparison](#separating-the-graph-from-counts-and-keys) controls.

[observed] [Astra](reviews/0035-pledge.astra.md), [Neon](reviews/0035-pledge.neon.md) and [Fable](reviews/0035-pledge.fable.md) independently reviewed `panel/pledge.txt`. We tested capacity, rollback, interrupted publication, overlapping traversals and authority before timing. We ran the late control and eager prototype in the same randomized rounds. Fable suggested running the control first. Keeping the comparisons paired lets us measure the difference directly. The control still constructs a cursor, calls the owner and assigns a ticket at consumption. It estimates a particular alternative, with no general upper bound on faster code.

[observed] Each eager reservation uses the immutable Rust list with a private cursor tied to its graph. A fixed undo array stores up to 32 previous count pairs. Unlike the simultaneous [inline child snapshots](#bounded-fragment-completion), each duplicate sees the previous assignment. The previous pair lives entirely in the directory slot in both ports. There is no second table to restore in these builds. `src/private.rs` forces refusal after reserving A, B, A and checks both slots, a preexisting marker and a successful retry. An underfunded repeat, missing slot, sentinel, oversized list and empty list also fail. Actual scheduling treats refusal as fatal. The lower-level rollback makes retry possible only before the outer operation abandons the graph. An injected unwind after native publication also closes the store. These recovery probes use native links because of [the unwind result](0035.002-native-boundary.rfc.md#interrupting-a-completed-transfer).

[observed] An ordinary last release and a reserved child may both have one reference and one ticket. A prefix of two ordinary jobs stopped before five consecutive reserved IDs. During 12 repeated, mixed or distinct list trials, two traversals of the same chunk overlapped and a callback started a third and drained one job. The 705 observations matched shipping Rust, including before and after the nested drain. A separate one-step digest covered lists through 1,025 children. All five tested implementations matched. See `src/overlap.rs` and `src/trace.rs`.

[observed] The eager host rejected direct release of a fully reserved reference at positions 0, 3 and 4. The existing ports rejected the head only. The late control rejected none and excludes adjacent repeats. The eager host also rejected a foreign cursor, a mismatched head and a missing cursor. It derives the next ID internally. In `src/raw.rs` the old raw K owner rejected an already fully ticketed successor with status 4. The proposed owner accepted the same distinct ID and could even spend a future ticket belonging to a different traversal. Both checks of the current head and the immediate repeat are insufficient to establish provenance. This is an increase in trusted host behavior. Neither owner proves that a host supplied truthful counts.

[observed] With a full queue, a retiring head, one continuation and four inline children, the six new jobs replace one. `src/raw.rs` exercised queues through 372 entries, including exactly four spare cells. Injected native allocation failures at 124 and 248 full entries left the head, counts and queue intact. Retry delivered the original markers, continuation, space and children in order. The [regression](../crates/laser-emit-c/src/owner_tests/release.rs) exercises the existing protocol at both spacings through the generated Rust bindings for contiguous and paged storage.

[observed] All eight builds reproduced 39,365,906 serialized bytes. The six builds other than the late controls each passed 257 release tests with 21 ignored. Lean approved 285 of 439 portable sites in the eager and late owner against 280 of 436 in the existing owner. Runtime checks numbered 154 and 156 respectively. These counts say nothing about the missing distinct-successor check. It is absent from the new source. Neither the host's cursor discipline nor the generated machine code is proved by these results.

### Cost of reserving a list

[observed] `timing/paired.csv` contains one warm-up and 101 randomized paired rounds on the shared M5 Ultra. Values are median percentage changes in elapsed time. Equal-tailed sign intervals use ordered observations 33 and 69, with a Bonferroni family error bound of 4.74% over at most 160 comparisons assuming independent rounds. Three layouts uses a geometric mean within each round. A second run of the same K control in each round gave −0.41% [−4.01, +2.12] across layouts. Comparing each language with its own existing port keeps its graph representation and link settings. Matched Rust in this table implements eager reservation. Base uses the shipping graph, the same K line hash as the port and the experimental link.

| Input | Eager K vs existing K | Eager Rust vs existing Rust port | Eager K vs matched Rust | Eager K vs base | Eager K vs shipping |
| --- | ---: | ---: | ---: | ---: | ---: |
| Retained | −1.78 [−5.01, +2.42] | −2.37 [−6.10, +1.19] | +4.02 [+0.53, +6.98] | +6.07 [+2.34, +8.96] | +3.39 [−0.45, +5.61] |
| Large | −1.52 [−4.89, +0.79] | −1.88 [−3.87, +1.38] | +0.33 [−2.40, +3.31] | +1.07 [−3.27, +2.97] | −4.06 [−8.37, −1.03] |
| Grid | −0.94 [−3.98, +3.70] | −1.84 [−5.83, +1.04] | +2.58 [+0.39, +6.87] | +4.05 [+0.16, +7.30] | +1.32 [−3.17, +5.03] |
| Three layouts | −1.89 [−4.90, +0.90] | −1.87 [−3.94, +0.24] | +2.47 [−0.27, +4.92] | +3.67 [−0.16, +5.32] | −0.02 [−2.54, +2.06] |
| 32 distinct | −23.79 [−25.32, −22.10] | −24.11 [−28.17, −21.74] | +12.93 [+9.70, +15.29] | +69.74 [+66.62, +73.90] | +69.73 [+65.62, +75.00] |
| 32 repeated | −26.89 [−28.82, −24.21] | −26.29 [−29.30, −24.81] | +13.20 [+10.44, +14.69] | +68.48 [+65.43, +74.61] | +68.24 [+64.72, +79.09] |

[observed] `src/held.rs` times publication and 32 releases, with a live external reference to each distinct child. The median for 512 lists was 453.22 µs on the existing K port, 345.77 on eager K, 305.46 on eager Rust and 205.72 on shipping Rust. Timing just publication gave 15.93 µs on existing K and 35.41 on eager K for 512 lists, a paired increase of 124.50% [+117.68, +136.16]. The median of the per-process 95th percentiles went from 42 to 84 ns, close to the clock resolution. These include clock overhead and cannot bound worst-case latency. The linked `Storage::schedule` stack frame in the section executable grew from 96 to 496 bytes in K's Rust adapter, from 80 to 512 in the Rust port. See `frames.csv`. These are local frames, excluding callees. An inline undo buffer alone accounts for 256 source bytes.

[observed] Eager K versus existing K gave −2.01% in the first 50 rounds and −1.92% in the last 50 across layouts. Late K saved 28.90% [26.85, 30.34] on 32 distinct children, but across layouts changed by −0.37% [−2.92, +1.62]. The late Rust control changed by −1.05% [−3.44, +1.32] across layouts. In a separate 61-round control with no child lists, eager K took −0.67% [−7.79, +6.62] versus existing K on burst. See `burst/summary.csv` for ranks 17 and 45 across 20 comparisons. That wide interval leaves unrelated rebuild effects unresolved.

[observed] No policy changed request counts or peak live requested bytes at fixed ownership. The [layout and burst memory figures](#queue-helper-placement) repeated exactly. The 512-parent distinct section, including setup, used 1,335 requests and 135,476 peak bytes with shipping or base, 1,331 and 134,104 with the Rust port, 1,328 and 142,400 with K. Residual requested bytes were zero. The meter excludes the stack, owner outer allocation and small native scratch.

[inferred] Stop both variants. The control loses protection on direct releases. The eager design improves that check in the host but loses independent verification at the owner boundary. It also misses the 1% layout criterion with an interval below zero. The large-layout win against shipping vanishes against the same-hash base. Retained and grid lose to matched Rust. No parity claim and no Exact3 replacement.

[inferred] The manual undo, flag arithmetic and sentinels added work in both languages. Avoid a new K feature for this design. A new ticket table would repeat much of the [live cursor experiment](#live-child-cursors). Fable suggested processing retiring cursors in bulk. First count eligible runs within drain limits, preserving intervening callbacks and queue order. Most observed continuations leave the current fragment live. Expanding that path without evidence risks optimizing a case that rarely occurs.

### Can a run of children retire together?

[observed] `Laser-Child-Holds.AK7BxR/src/runs.py` instrumented the existing ports in separate builds after timing. It marks entry to and exit from each drain, each non-cursor result and each cursor head as surviving, retiring with other work or retiring with only its space. A callback and a budget boundary each end a run. Two passes on both ports produced identical category traces, with matching workload results. The probe never changes order or releases multiple children at once.

| Layout | Cursor steps | Surviving | Retiring with lines | Retiring with space only | Longest surviving run |
| --- | ---: | ---: | ---: | ---: | ---: |
| Retained | 6,837 | 6,657 | 180 | 0 | 106 |
| Large | 49,178 | 45,067 | 4,111 | 0 | 256 |
| Grid | 6,837 | 6,657 | 180 | 0 | 106 |

[observed] Every one of the 4,471 retiring cursor heads held lines. Even allowing those releases and ignoring all other restrictions, the observed runs could save at most two calls across the three layouts. As a positive control, a list of 32 unshared leaves at drain limits 256 and 1 produced 64 simple retirements across the two trials. Only one adjacent pair remained, with queued space releases separating the others. See `runs/eligibility.csv`.

[inferred] Drop the bulk retirement proposal for these workloads. The 58,381 surviving heads offer more opportunities, but consecutive heads can belong to different chunks and reuse the same IDs. [Interleaved heads](#interleaved-chunk-heads) and [live cursors](#live-child-cursors) already tested two ways to group them. Any further comparison should keep the current validation, avoid persistent mirror tables and distinguish the cost of the individual checked owner call from the directory work around it.

## Training the compiler on surviving children

[observed] [The owner profile comparison](0035.002-native-boundary.rfc.md#profile-feedback-for-the-checked-owner) includes the independent review dispositions and the results for both languages. In 101 paired rounds, training on synthetic cursor traffic preserved the existing checks and cut K time by 17.96% in the direct pair and 7.73% in the 32-distinct-child section. Across the three layouts the change was −0.12% [−1.16, +0.77]. The profiled K port took 1.87% longer [+0.43, +2.78] than shipping Rust. The direct Rust implementation of the same graph took 3.99% longer [+2.94, +5.21] than the shipping graph with the same K line hash and link settings.

[inferred] Keep the expanded [queue regression](../crates/laser-emit-c/src/owner_tests/release.rs) and the measurements. Defer a compiler profile option and leave the runtime boundary unchanged. The next port can proceed under the correctness and baseline rule. Adoption still requires evidence on each primary layout.
