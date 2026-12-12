# LLP 0034 — What would make K a better systems language?

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Verification, Sunfish, Pilot, Interop
**Author:** Codex, at Charlie Cheever’s request
**Date:** 2026-12-12
**Related:** LLP 0000, LLP 0011, LLP 0011.000, LLP 0014, LLP 0016, LLP 0029.000

## Recommendation

[confirmed] Charlie Cheever, 2026-12-12, requested this research and a set of proposals addressing native speed, Ibex3 integration, agent cost, authoring ergonomics, verification, compilation speed and systems workloads with explicit memory control. He asked for implementation follow-through by the main session. The designs and thresholds below are proposals.

[inferred] Begin with a guarantee a programmer can rely on after startup. A function processing an event should be able to use previously reserved memory, return an ordinary capacity error and show precisely why it cannot reach the heap or script runtime. Use the same checked facts to explain failed builds, authorize optimizations and define what a TypeScript caller may borrow. Continue measuring real Exact3 code while building a second, deterministic storage workload.

## Findings and confidence

[observed] This study uses the experimental K tree `7c4d640c677648359e21ef186c947fffd4eb8326` based on `c24467d2`. The later upstream study uses a different checkout. Paths below refer to the K snapshot. The companion research bundle preserves the allocation witness and excerpts of the named local experiments. The active foundation establishes [ownership](0011-laser-v2-ibex3-systems-partner.rfc.md), [TypedIR and verification](0011.000-laser-v2-core-spec.spec.md) and [resource cleanup](0014-laser-v2-phase-2-and-beyond.rfc.md). The new question is how the K frontend, typed interop and storage policies preserve those properties together.

### A concrete gap in an existing claim

[observed] In a fresh local test a function marked `certify: no_alloc` appended to a caller's growable arena and passed verification. The first 256 u32 values fit inline. The next append allocated 2,048 bytes. [Reproduction and proposed fix](0034.001-resource-effects.rfc.md). Confidence is high for this exact path. I rebuilt upstream revisions `2c41c448` and `dd2d3040` independently and reproduced the direct and wrapped failures there too. The experimental K snapshot also reports a successful verification for a failing control. The later upstream CLI already rejects that control. These are separate defects.

[inferred] Fix that gap before adding more promises. [TigerBeetle’s engineering guidance](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md) describes a startup allocation discipline. Use this as a design constraint for one demanding client. General K programs should still be able to choose growable storage.

### The boundary is a measurable part of performance

[observed] In the 2026-12-12 Laser Sessions experiment, the same TS caller measured UTF-16 length over valid UTF-8 bytes before and after replacing a loop with [K](../examples/utf16_len.lsrk). Values are ns per invocation on one ARM64 Mac. The default path forces native checks. The guarded path relies on a trusted optimization outside the Lean certificate. Both TS baselines are separate measurements. Each cell is a median of 15 rotated batch averages. TS includes a warm host call, borrow and detachment. Direct paths start from borrowed data. Startup and input allocation are excluded.

| Bytes | TS default run | TS → K default | K default | Rust matched | TS guarded run | TS → K guarded | K guarded | Rust matched |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 25 | 445.1 | 176.8 | 10.2 | 4.3 | 417.2 | 170.6 | 4.4 | 4.2 |
| 400 | 4,418.0 | 326.8 | 157.8 | 47.5 | 4,377.7 | 211.0 | 47.4 | 46.9 |
| 6,400 | 66,589.5 | 2,638.7 | 2,417.0 | 720.6 | 66,628.8 | 915.7 | 711.0 | 711.4 |
| 25,600 | 265,234.2 | 9,982.8 | 9,730.5 | 2,877.9 | 260,751.4 | 3,158.0 | 2,836.6 | 2,839.3 |

[observed] In Laser Checked Sums, the separate Exact3 style experiment on `d14e09a1` measured 4,095-byte full decoration resolution at 11.646 µs original, 5.718 µs guarded K and 5.670 µs tuned Rust. At 11 bytes guarded K took 0.193 µs against 0.163 µs original. The session stress case ran 100,000 buffer turns with 1,001 forced major collections and stable root counts.

[inferred] Treat these figures as specific to the tested loan path. The proposed copied profile needs separate measurements, and safe borrowing needs an independent runtime audit. Move work in batches. The large gain over interpreted TS and near parity with a tuned native loop answer different questions. Confidence is moderate about direction and low about transfer to another application. The session trial used a repeated phrase, without core pinning, with some concurrent tests. Rerun idle and with production length distributions before choosing defaults.

### Agents and build latency

[observed] The 2026-12-12 Laser syntax trial compared 12 tasks × three models × four surfaces. Braced Beam took 4,190 initial code tokens and the indented Pythonic variant took 3,460. Both passed 35/36 compiled trials before repair. That study measured returned source on isolated tasks. It did not measure total agent costs for large K changes. [The reader](../crates/laser-syntax/src/compact/mod.rs) still expands to Beam.

[observed] Upstream [Phase 18](https://github.com/ccheever/laser/blob/2c41c448c57ba674129d37da98eff050ab782f00/llp/0032.001-phase-18-conformance-build-verdict-and-docs.research.md) reports a 136.98 ms Target B one-line development rebuild. The K bridge and owner builds have different dependency paths. Confidence is low that replacing Clang or introducing a worker would improve the dominant cost here.

## Ten proposals and their dependencies

[inferred] Each draft includes a first experiment and a decision about expansion. The numbers group ideas by subject. The order below reflects dependencies.

| Stage | Proposal | First observable result |
|---|---|---|
| 1 | [001 Resource effects](0034.001-resource-effects.rfc.md) | Reject the false claim, including through a wrapper |
| 1 | [000 Memory regions](0034.000-memory-regions.rfc.md) | A bounded queue succeeds or reports full without allocation |
| 1 | [004 K frontend](0034.004-k-frontend-and-incrementality.rfc.md) | Map expansion origins first, share timing work with 009 |
| 1 | [007 Agent authoring](0034.007-agent-authoring.rfc.md) | Explain the rejected call chain at the original K location |
| 2 | [002 Typed Ibex modules](0034.002-typed-ibex-modules.rfc.md) | A batched migration in each direction with a checked schema |
| 2 | [008 Validated optimization](0034.008-validated-optimizations.rfc.md) | Check the text reduction plan before strengthening backend assumptions |
| 2 | [003 Shapes and splits](0034.003-shapes-and-splits.rfc.md) | Shape-queue and audio projections with conservative C emission |
| 3 | [005 Layout and storage](0034.005-layout-and-storage.rfc.md) | Library page codec first, compare layouts only after constant parameters |
| 3 | [006 Bounded specialization](0034.006-bounded-specialization.rfc.md) | Reuse a ring across two clients with measured code growth |
| 1–3 | [009 Execution tiers](0034.009-execution-tiers.rfc.md) | Attribute edit latency and decide whether another backend warrants a trial |

[inferred] Separate the urgent correction from the rest of Stage 1. First reproduce against the then-current upstream head and isolate the shared verifier change on that base. Bring the upstream CLI verdict and the verifier change into an isolated K integration tree while preserving ongoing edits. Check consumers on both trees. Do not wait for the new storage type, editor features, or a lengthy port before making the correction available. Use the existing bounded slice in the interim. The rest of Stage 1 delivers a fixed container, original source locations and a read-only explanation. Publish how many existing consumers lose certification. Re-run the Exact3 text and queue cases before choosing the next intervention. Treat the verifier, fixed primitive, shape semantics and guard checker as shared compiler candidates. Source mapping, editor UX, module integration and storage policy experiments start in K. Keep evidence and scope triggers separate by checkout. Avoid a fork of the underlying semantics.

## A second systems workload

[inferred] After fixed storage and the page codec, use a bounded transfer ledger with one writer as their shared acceptance fixture. Limit the first case to two accounts, 16 deduplication slots, a 16-page append-only journal, one simulated write at a time and no slot reuse. No networking or OS I/O is needed. Prepare fixed tables, aligned pages, a command queue and scratch storage. During execution validate both account IDs, duplicate request IDs, available funds, overflow and capacity before mutation. Append a sequence-numbered record, synchronously flush through a simulated library provider, then publish once and acknowledge. Only one command runs at a time. No asynchronous loan or new compiler feature is needed. A failed or ambiguous completion requires recovery before more commands. Preserve replay identity across restarts.

Define two simulator buffers, volatile and durable. A successful flush makes the full contiguous prefix durable. Before flush a crash may preserve none, a torn suffix or the entire pending record. Replay valid pages in order from a fixed genesis balance, checking file identity, sequence, predecessor, payload length and checksum. Stop at the first invalid tail. Fail closed on an interior gap. Do not accept another request after recovery until the invalid suffix is discarded durably. Deduplicate by stored request ID and payload, reject changed payload under the same ID and fail full before any mutation. A checksum is an error detector under this bounded fault model.

Compare each acknowledged prefix to a simple independent integer model. Inject short writes, duplicate requests, full capacity, torn tails and restart before and after every transition. Crashes end all writes. Never expose an old buffer to a restarted process. Check conservation, no duplicate application, deterministic replay and absence of heap activity during steady state. A completed durable write can survive even if its acknowledgement was lost. Explicitly state the simulator’s persistence guarantees. Compare the fixed container against a hand-written slice with the same codec, model and trace. Count manual checks, trusted operations, steady-state allocation calls, peak bytes, throughput and deliberately invalid cases caught statically versus in simulation. Any divergence, unexpected heap activity or acceptance of a stale view fails the trial. Prefer the simpler slice when neither bookkeeping nor error detection improves. Leave replication, consensus and production disk safety outside the claim.

## Scope and decision

[inferred] The immediate work replaces handwritten bookkeeping and duplicated interface checks. It defers a general allocator framework, implicit TS conversion, a general backend and changes to existing application wire formats. Preserve the [scope fence](../rules/NOT-DOING.md), native-only linking, ordinary Beam behavior and fresh evidence checks. No new process gate. Negative experimental results should narrow the next implementation. The proposed syntax in the children is illustrative. Only tested behavior in the identified tree counts as implemented.

## Panel and author dispositions

[observed] Fable and Neon each reviewed all eleven texts independently in two passes. The author recorded a separate self-review on the same inputs. Read [Fable](reviews/0034-k-systems-architecture.fable.md), [Neon](reviews/0034-k-systems-architecture.neon.md) and [the author](reviews/0034-k-systems-architecture.author.md). The first packet’s provisional 0033 was occupied upstream during review. The second packet and publication use 0034. Suffixes are unchanged. The changes below reflect the second pass and subsequent evidence. No reviewer is credited with reviewing the final edits.

| Question | Evidence or disagreement | Disposition in this draft |
|---|---|---|
| Correctness first | All three prioritized the false guarantee. Fable preferred an independent upstream fix. Neon wanted K integration and a usable replacement together. | Prepare the shared correction separately. Integrate it with the upstream CLI behavior on an isolated K tree, then deliver the fixed container. Count affected consumers on both bases. |
| Effects and ownership | Both outside reviewers wanted a static distinction for fixed backing and independent runtime evidence. | One lexical type, a narrow effect set, emitted-call inspection and allocator counters. Persistent ownership remains a separate research question. |
| Ibex3 | The measured loan path needs stronger revocation evidence. A copy can change observable behavior. | Test the runtime first. Require an explicit profile for loan or snapshot, with no silent substitution. Preserve the existing C ABI. |
| Performance and proof | Fable recommended an early Lean lemma. Neon required separate trust labels. | Attempt both. Retain conservative C aliasing. Recheck tiny inputs as well as throughput. |
| Authoring and builds | Fable favored independent task selection. Neon favored faster initial feedback. | Start with a small query pilot after source mapping. Expand to held-out mixed tasks later. Gather coarse stage timings before expensive tail estimates. |
| Scope | Both outside reviewers endorsed a narrower first stage, leaving later choices dependent on evidence. | Keep all ten directions in scope as experiments with stop conditions. Make the ledger synchronous and compare against slices. No blanket adoption of language features. |

[inferred] I am satisfied that the first correction is ready for implementation and the later experiments have sufficiently specific ways to fail. A proposal can succeed by demonstrating that the existing implementation is preferable. The drafts remain open for human judgment.
