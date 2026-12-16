# LLP 0034 and its ten sub-RFCs — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude Code CLI, fable alias resolved to claude-fable-5-2, high effort
**Date:** 2026-12-12
**Redacted:** No substantive redactions. Line endings and trailing spaces normalized.
**Method:** One-shot text response with tools and session persistence disabled. Both rounds covered the full family. Reviewers received the same text within each round. No outside answers were supplied in either prompt.

Round one refers to provisional draft number 0033. Upstream allocated that number separately before publication. The second round uses 0034. The same three-digit suffix always refers to the same proposal. The [research document](../0034-k-systems-architecture.research.md) records author dispositions. The packet digests identify the review inputs in the companion research bundle.

## 2026-12-12 · Pass 1

Input SHA-256 `546510303f74f8d8ad139cf1847072f660e926c71b45781ded45e0b501525d95`

# Review: LLP 0033 family (Draft)

**Decision:** Proceed, narrowed. Approve the Stage 1 soundness work now and restructure the rest before implementation. **Confidence: 72.**

**Strengths.** The family starts from a reproduced false guarantee, not a wish list. Every child names a discriminating experiment and a retreat condition. The trust boundary is reported honestly: 008 admits the guarded transform sits outside the Lean check. Native-only linking and the scope fence are preserved.

**Highest-priority implementation.** The first fix in 001: reject the `no_alloc` witness directly, through a private wrapper and across separate compilation. Pair it with one accepted fixed-capacity case and an allocator-interposed runtime test for every storage primitive. This lives in the shared verifier, so reproduce it on upstream head and treat it as an upstream candidate. Everything else stays experimental K.

## Per-document verdicts

- **0033:** Sound framing. It mixes evidence from several trees, and the ledger workload is an unbudgeted eleventh project.
- **.000:** Accept the lexical fixed arena. Split out persistent regions and in-flight page transfer, which are a typestate system of their own.
- **.001:** Accept the first fix now. Defer the wider effect set (blocking, suspension, retention, scratch bytes) until heap and script entry are solid.
- **.002:** Schema-by-digest is right. Cut automatic TS lowering, which contradicts the parent's deferral of implicit TS conversion.
- **.003:** Shared lengths have no material objection. Backend alias assertions need the same trust accounting as 008.
- **.004:** The source map is no material objection and belongs in Stage 1. The second parser is correctly gated.
- **.005:** These are two RFCs. Keep the journal-page codec as a library and defer `Columns`/`Blocks` behind 006.
- **.006:** Ship const capacity only. The eight-version budget must not change semantics or codegen selection.
- **.007:** No material objection to direction, and it asks the right question. Its trial design is underpowered as specified.
- **.008:** No material objection to design. It is sequenced too late given what depends on it.
- **.009:** No material objection. Merge its measurement into 004's harness and keep it as a decision rule.

## Fundamental concerns, ranked

**1. The no-growth guarantee has no static carrier (000 × 001 × 006).**
000 says `fixed_arena()` has no growth path but never says it is a distinct type. It then generalises to a provider interface chosen during preparation, while 001 treats an unknown provider as contributing every effect.
- *Consequence:* provider-polymorphic code is either always rejected, or the guarantee rests on a runtime flag and the witness recurs in a new form. Fixing the scan also changes what existing `no_alloc` accepts, with unknown blast radius.
- *Fix:*
  - Make the fixed arena a separate type whose runtime path contains no allocator call.
  - Carry provider effects in the interface.
  - Define `no_heap` as a strict superset of `no_alloc`, not a sibling.
  - Derive the effect scan and the runtime audit from one per-primitive table.
  - Count the functions newly rejected.

**2. Experimental K and upstream evidence are interleaved.**
The packet cites the K snapshot `7c4d640c`, `d14e09a1` for Checked Sums, and upstream `2c41c448` for Phase 18. 009 applies upstream Target B thresholds (150 ms, 2 s, 15 s) to K bridge builds that the parent says have different dependency paths.
- *Consequence:* backend and worker decisions could trigger, or fail to trigger, on numbers that do not describe the system being changed.
- *Fix:* label each proposal K-only or upstream-candidate. Establish a K baseline before any threshold applies. Reproduce the witness upstream.

**3. Headline native parity depends on trusted, unvalidated code (0033 × 003 × 008).**
From the parent's table, the default direct loop at 25,600 bytes is about 3.4× the guarded one. Parity with Rust therefore exists only through a transform outside the Lean check. 003 then adds `noalias`-class assertions and measures vector instructions, with no validation path.
- *Consequence:* the performance and verification goals are met by different builds.
- *Fix:*
  - Move 008's checker ahead of 003's backend assertions.
  - State the checker's own trust class (implementation language, and whether the lemma is proved once).
  - Publish every benchmark in two columns, verified-default and guarded-trusted.
  - Put alias facts in the same ledger.

**4. Scope and ordering conflicts.**
- 007's Stage 1 result needs 004's source map, which is Stage 2.
- `Blocks[Particle, 8]` in 005 needs 006's const generics.
- 000's region split and 003's view split are two mechanisms for one idea.
- 006's budget makes codegen depend on whole-program instantiation count, which fights 004's per-function cache keys and separate compilation.
- The ledger needs 000's page states and 005's codec, which are Stage 3 or unscheduled.
- *Consequence:* Stage 1 cannot finish as drawn, and speculative features become load-bearing.
- *Fix:* move the source map into Stage 1, unify split, make the budget report-only with an explicit shared/specialized choice at declaration, and schedule the ledger after its prerequisites.

**5. The experiments may not discriminate, and few target Exact3.**
- Thresholds (20% tokens, 25% p95, 10/50 ms) are not anchored to measured noise.
- A p95 from 30 samples is essentially the second-worst sample.
- The session benchmark was unpinned, with concurrent tests and a repeated phrase.
- Most first clients are audio, particles and a hypothetical ledger; Exact3 appears only in text resolution and the pending queue.
- *Consequence:* results will be read as confirmation either way, and the design may be tuned to clients that do not exist.
- *Fix:*
  - Run A/A baselines first and set thresholds relative to them.
  - Raise per-class sample counts, or report a lower percentile with intervals.
  - Have someone other than the tool designer freeze 007's tasks.
  - Require each proposal to name the Exact3 site whose handwritten bookkeeping it deletes.

## Open questions

- Does upstream `no_alloc` have the same hole?
- Is the fixed arena a distinct type, and what does a callee taking `inout Arena[T]` see?
- Can Ibex enforce detachment and read-only access for nested, script-created subviews, or is copying the real default?
- Is the ledger a test fixture or a design driver?
- Who owns the unified trust report?

## Next step

Land one narrow change set, then re-rank Stage 2 against what it shows:

1. The witness as a regression test on both trees.
2. The per-primitive effect table with the interposed-allocator test.
3. A distinct fixed `u32` arena as the accepted case.
4. The call-chain diagnostic at the original K location.
5. The count of existing certified functions that newly fail.

## 2026-12-12 · Pass 2

Input SHA-256 `a100a7096e6575c0d6eab361fdabcfac0aa4655b5f2f9715ca806d408c1f8c9d`

# Review: LLP 0034 family (Draft)

Based only on the packet; no code or linked sources were inspected.

## Decision

**Proceed with a narrowed stage 1; do not adopt the family as a ten-proposal program.** Confidence: 72 on direction, about 45 on stages 2–3 as scoped.

**Strengths**
- It starts from a reproduced false certification, not from new features.
- Most children gate expansion on an experiment with a fallback, and the non-goals are explicit.
- Trust is reported honestly: Lean coverage, the trusted checker, the C compiler and the ABI are kept separate.

**Highest-priority implementation:** the `no_alloc` fix in .001, landed upstream. Charge every potentially growing append (direct, wrapped, separately compiled), then rebase K to pick up upstream's verdict logic.

## Per-document verdicts

- **0034:** Accept as framing. Stage 1 is too wide, and the evidence spans several checkouts.
- **.000:** Accept lexical `FixedArena[u32]`. Move the persistent-owner and in-flight-transfer sections to a later draft.
- **.001:** Accept "First fix" now. The "Representation" section is a different, much larger proposal.
- **.002:** Direction is sound and copy-by-default is right. Start by reproducing the current subset under a schema; it depends on .001's script-entry effect.
- **.003:** Accept stage one (preconditions plus `split`, no emission changes). No material objection to the staging.
- **.004:** Accept source mapping. The direct parser and query cache are correctly conditional. No material objection.
- **.005:** Accept the library page codec only. No material objection.
- **.006:** Accept constant capacity only; defer `T`.
- **.007:** Accept read-only queries. The trial design is sound for a pilot. No material objection.
- **.008:** Accept, and raise its priority. Default K is about 3.4× matched Rust at 25,600 bytes; parity exists only on the guarded path.
- **.009:** No material objection. Fold its harness into .004.

## Fundamental concerns (ranked)

**1. The soundness fix is on the wrong tree and bundled with K-only work.**
- The append defect reproduces on both upstream revisions; only the false `PROVED` verdict is K-specific. Stage 1 nonetheless ends only when K locations, explanations, parity and instrumentation all land.
- Consequence: a known false guarantee waits behind source mapping, and a K-side fix risks the semantic fork the parent wants to avoid.
- Fix: one upstream patch first, then rebase K, then the decertification census.
- Add a check independent of the annotation table. Allocator counters see only exercised paths, so consider static reachability from certified functions to allocator symbols in the emitted C.
- Resolve why a budget-zero arena grew to 2,048 bytes; that may be a third defect.

**2. .001 grows from one table into a full effect system.**
- It adds blocking, I/O, suspension, per-argument retention, traps, scratch byte bounds, `no_heap` and published export bounds, without a client for most of them.
- Consequence: false rejections, summary cost and frozen interface commitments, which delays .002.
- Fix: v1 tracks heap acquire/grow, heap release, GC, script entry and unknown. Each further effect needs a named client.

**3. Conflicts around .000.**
- .000 says a simulator alone cannot justify a language feature. Its own experiment exercises late completions with a deterministic provider, and the parent's ledger is simulator-only with pending commits.
- `FixedArena` cannot decay to `Arena` and generics arrive in stage 3, so helpers get duplicated. That is the bookkeeping the family aims to remove.
- .001 charges erased or dynamic providers with every effect, so .000's provider interface can void the no-allocation evidence.
- Fix: model ledger pending pages as a library state machine with generation checks, and drop late completions from the first experiment. Require statically closed providers. Either accept stage-1 duplication explicitly or pull constant capacity (.006) forward.

**4. The fast path rests on the least-verified component, and alias evidence has no owner.**
- .008 replaces an unvalidated transformation with a trusted Rust checker. That relocates trust; the gain is plan binding and fail-closed behaviour.
- .003 defers `restrict` to .008, and .008 disclaims provenance and lifetime.
- Consequence: the parity claim stays "trusted", and .003's vectorization gain is unreachable under any current proposal.
- Fix: mechanize the small arithmetic lemma in Lean in the first deliverable, since the residual trust is then only shape matching. Name an owner for the alias witness, or state that .003 delivers legality and diagnostics only.
- Measure the short-input crossover: guarded K was slower at 11 bytes.

**5. Experimental design.**
- Timings come from different trees, one unpinned machine and concurrent load. The parent concedes this.
- The ledger has no comparator or failure criterion, so it cannot fail as a test of language affordances.
- Fix: rerun idle after the rebase with production length distributions. Pre-register ledger metrics (manual bookkeeping sites, trusted sites, defects caught at compile time versus by the simulator) against a hand-written slice baseline.

## Open questions

- Does budget zero mean unlimited, or are budgets unenforced?
- How many certified consumers fail after the fix, and what do they declare until `FixedArena` exists?
- Who decides when a "shared compiler candidate" moves upstream, and on what evidence?
- Does the pinned Ibex3 runtime enforce read-only attachment and whole-backing revocation? If not, .002's loan work reduces to reported copies.

## Next step

1. Land the upstream verifier patch with a growable control, a wrapper and a separately compiled case.
2. Rebase K and publish the census.
3. Implement `FixedArena[u32]` on the Exact3 pending queue with allocator instrumentation, then re-measure before choosing among .002, .008 and .003.
