# LLP 0068, 0068.000 and 0068.001 panel review: Neon

**Reviewer:** Neon (`google/gemini-4-neon` through OpenRouter), extra high reasoning effort
**Date:** 2026-12-22, 19:31 to 19:38 and 19:46 to 19:55 local time
**Method:** Two passes, the second on the revised drafts. All three seats got the same message each time, and saw no other seat's answer. They had no access to the repository.
**Outcome, first pass:** Build the same tools for Rust, unless Laser is openly a language for kernels (80 of 100). Checker yes, but another design (85). JavaScript in place no (90).
**Outcome, second pass:** No to the test and its number (90), to the restriction, the obligations and stage A (92), and to the JavaScript rules and measurement (90). This review does not accept the Drafts.
**Redactions:** None in the answers. Headings are two levels lower here. In the message, names of people were replaced by "the owner", and in the second one the author's model by "an AI agent".
**SHA-256 of the answers:** `cbef4a58ea01811a1204a29731aa1937e4bb63e9959b2a2065a54b8023cb5449`, `ec35b706f35c5342ef0cf0070d03b03065015c3d20c3ea8a5e74b7d448f5be34`
**SHA-256 of the messages:** `0be634a4450cb20a3d891ee994589cb594db4adc5c62151b5c3ad937c263ff7d`, `7e69f7a3b97f3a0f94fc1ed874881c4c308762cca7dd23f72e15148cfd7ce969`

The drafts have changed since, and got new names: Laser became Laser S, and LLP 0068.001 "JavaScript objects as records".

## First pass

#### Fundamental Issues

##### 1. Postponing floats, growing memory, threads, and generics as "later RFCs" is a load-bearing assumption that does not hold
- **Document:** Document 1 (`0068-laser.rfc.md`)
- **The issue:** Document 1 positions Laser as a general systems language replacing Rust ("simple high-level code and the lowest level in one language") while deferring floats, growing memory, threads, traits, and generics until later RFCs — and running the Step 3 go/no-go test before they exist.
- **Why it is fundamental:** Those features are not orthogonal add-ons; they directly collide with every pillar that currently makes Laser look attractive. Rule 4 ("a loan can't be kept"), automatic `stops` across all 144 SQL functions in 2.8 s, `same`'s algebraic equivalence, and the modest 22.6% token reduction (17,837 vs. 23,035) all depend on Laser being a single-threaded, integer-only, fixed-buffer language.
  - Adding growing memory/dynamic data structures either forces manual integer-indexed arenas (replacing dangling pointers with stale-index bugs that `stops` cannot catch without heavy invariants) or forces reinventing owned containers, `Drop`, and borrowing (erasing Rule 4's simplicity and blowing up CBMC).
  - Adding floats (`f64`) breaks algebraic reassociation (`(a + b) + c != a + (b + c)`, NaNs, signed zero) in `same` and degrades CBMC dramatically.
  - Adding threads breaks single-threaded `ask`/`stops` and requires a concurrent aliasing model (`Send`/`Sync` or equivalent).
  - Because of this, Step 3's stop rule is structurally biased: any component writable in Laser today lives inside its fixed-buffer integer comfort zone, so winning Step 3 does not show Laser can replace Rust on real systems like Ibex3 or Exact3.
- **What I would do instead:** Make an explicit fork now. Either (a) abandon the "Rust replacement" framing and position Laser as a **small verified-kernel DSL** paired with Rust/TypeScript, or (b) design Laser's memory-growth, float, and concurrency story *before* investing in Documents 2 and 3, and run Step 3 on a component that exercises them. Otherwise, build the proven defect-finding tools (`ask`, `doubt`, failure models, auto-harness `stops`) on Rust.

---

##### 2. The safety-and-performance architecture is backwards: Rule 2 is already broken on plain loops, and `fast` bodies attack the wrong slice of performance
- **Document:** Document 1 (`0068-laser.rfc.md`, with Backgrounds A and B)
- **The issue:** Laser refuses to eliminate provably dead runtime checks ("no proof ever takes a check away"), compensates with an unproved 64-turn speculative rollback loop transformation (`turns.py`) that `ask`/`doubt`/`stops` never even inspect, and then invests heavily in manually written `fast` bodies (`same`) to recover speed.
- **Why it is fundamental:**
  1. **Unacknowledged Rule 2 violation:** Document 1 claims *"Today rule 2 is broken in one place: `same` can ship a wrong fast body."* That is false. `turns.py` silently rewrites plain `for` loops into speculative 64-turn rollback loops and is only fuzz-tested (`tests/loops.py`), not proved. A bug there ships a wrong answer on ordinary *plain* code while bypassing `ask` and `stops`.
  2. **Wrong performance target:** Keeping every check inside hot loops — plus 64-turn rollback overhead on short/mutable loops — is why plain Laser is 1.34×–3.63× slower than Rust on 5 of 6 microkernels (`find short` 3.63×, `blend long` 3.20×, `cells` 2.18×–2.42×, `adds` 1.34×, `count` 1.35×) and missed the SQL database bar by 13% on two statement types.
  3. **Narrow payoff from `fast` bodies:** `fast` bodies only cover single-loop leaf functions returning a word or nothing, so real hot paths (`lookup`, `machine`, SQL internals) cannot use them. Even on the 6 toy kernels that *do* have them, fast bodies lose to plain on 2 (`total`: 1.06 vs. 0.73; `find long`: 1.60 vs. 1.01) and still lose to Rust on 4 (`find long` 1.60, `find short` 1.24, `adds` 1.21, `blend long` 1.09). Hand-writing 28 lines of SIMD bit-twiddling (`blend`) also contradicts "fast without tuning."
- **What I would do instead:** Make **proved check elimination and runtime-guarded loop versioning on plain code** the primary speed mechanism instead of unproved `turns.py` + single-loop `fast` bodies. A tiny Lean-proved pass (interval arithmetic, `for 0..<len` bounds, dominating guards) eliminates nearly all bounds and arithmetic checks across *all* functions — including `lookup`, `machine`, and the SQL engine — while keeping Rule 2 intact and letting Clang auto-vectorize plain loops cleanly. Reserve `fast` bodies only for genuine SIMD/register kernels that auto-vectorization cannot reach.

---

##### 3. Document 2's closed, custom 1,500-line proof checker conflates loop induction with single-step bitvector reasoning and will hit an expressiveness wall
- **Document:** Document 2 (`0068.000-small-checker.rfc.md`)
- **The issue:** Document 2 rejects bit-level solvers with *"sums over 64 lanes and thousands of turns are their weak side. I haven't measured it"*, and commits to hand-writing and proving a single closed checker (≤1,500 lines, frozen for Stage B) that directly verifies wrapped, shifted, masked, and multiplied lane algebra (`blend`) alongside loop invariants and `Farkas` inequalities.
- **Why it is fundamental:** This confuses **across-turns loop induction** (thousands of turns) with **within-a-step equivalence** (one fast iteration = 8–64 lanes = loop-free). Once the untrusted searcher provides cutpoints, loop invariants, and step counts, the step obligations never span "thousands of turns." Hand-coding a custom bitvector/SIMD algebra simplifier inside a frozen 1,500-line Lean checker forces you to predict every SIMD idiom upfront (`a ^ 255 == 255 - a`, byte-reinterpreting `Pixel[] as u32[]` as `u16x16`, `odd_pairs`, quantified prefix invariants needed even for `find`'s overlapping tail, lookup-table shuffles, SWAR tricks). Freezing the checker (Stage B rule 2) makes it brittle against fresh agent-written kernels; extending it endlessly breaks the small-TCB premise.
- **What I would do instead:** Use a materially simpler, more general two-part Lean design:
  1. A **tiny, fixed verified VC generator (VCG)** proved once over the 30-form core IR: given `plain`, `fast`, and the searcher's cutpoints, invariants, and termination measures, it emits loop-free step VCs.
  2. **Existing, Lean-proved certificate checkers** for those loop-free VCs: `bv_decide` (external SAT solver emitting Lean-verified LRAT certificates — solves `blend`, `find`, `adds`, `count` inner steps, and unseen SIMD bit-tricks with zero custom algebra rules), `Farkas`/`omega` for linear bounds and termination, and a ring/AC normalizer for wide word reductions (`total`, where 64×64 multiplication is expensive to bit-blast). Proof search still lives completely outside Lean, checking stays deterministic and proved once, and new SIMD tricks work without editing the checker.

---

##### 4. Document 2's theorem, trust boundary, and Stage A test have structural soundness and validation holes
- **Document:** Document 2 (`0068.000-small-checker.rfc.md`)
- **The issue:** Three independent flaws undermine the guarantee even if the Lean theorem compiles:
  1. **One-sided termination hole:** The theorem only states *"for every input for which the plain body comes to an end, the fast body does too..."* Because `stops` is not a gate and plain bodies can loop or call, any input on which `plain` diverges leaves `fast` unconstrained — `fast` can return a wrong answer and still satisfy the theorem, violating Rule 2. (Likewise, allowing memory to differ on `stop` — which `fast adds` relies on — is only valid if `stop` is an immediate, unrecoverable process abort with no shared/FFI-inspected memory, and slice disjointness must be explicitly modeled or checked in the core.)
  2. **False "lowering affects both bodies equally" claim + C UB:** Dismissing lowering bugs as *"changes both bodies, as in any compiler"* does not hold when `plain` and `fast` exercise largely disjoint language features (scalar structs vs. `u8x64`, `odd_pairs`, `first`, `total`, `Pixel[] as u32[]`). Emitting C at `-O3` also exposes `fast` uniquely to C UB (strict aliasing and 1-byte-vs-4-byte alignment on `Pixel[] as u32[]`, unaligned tail loads `text[n-16..<n]`, and little-endian assumptions in `blend`).
  3. **Stage A skips the hard axes:** Testing only `total` and `find` — while building only the core forms they need — leaves out memory mutation, aliasing, deferred-stop writes, call graphs, and `blend` (the admitted hardest part). Stage A rule 3 therefore silently skips the toughest `r/tests/refused/` cases (`stale`, `blocks`, `circle`).
- **What I would do instead:** Strengthen the theorem to **bidirectional observational equivalence** (covering divergence, explicit disjointness/memory-model preconditions, and stop semantics); emit a strict-aliasing-free, alignment-safe C subset (via `memcpy`/explicit byte loads) or direct LLVM IR; and make Stage A **`find` + `blend` (or `adds` + `blend`)** over a core that includes mutable memory and call graphs so every hard axis and every `r/tests/refused/` case is tested upfront.

---

##### 5. Document 3's rules do not make reading JS objects in place invisible, and building it second targets a dead-end performance tier in the wrong order
- **Document:** Document 3 (`0068.001-javascript-values.rfc.md`)
- **The issue:**
  1. **Broken semantic invisibility:** Document 3 validates fields lazily as the Laser body accesses them (`rows[i]` checks tag/shape; `.price` checks slot tag), whereas the copying oracle (`serde`) eagerly validates every field of every element before the function runs. On Document 3's **own `total` example**, `id` is never read, and `price`/`qty` are skipped whenever `active == false`: passing `[{ id: "bad", price: 10, qty: 2, active: true }]` or `[{ id: 1, price: 1.5, qty: -0, active: false }]` throws a `TypeError` when copied but silently succeeds in place. Early-returning functions (or functions that stop on element 0) likewise skip later elements' getters and type errors — breaking Rule 2 (getter call counts), causing a Laser stop where copying would throw a JS error, and failing Test #3. Additionally, `SharedArrayBuffer`-backed TypedArrays allow concurrent JS worker mutation during a loan, breaking Rule 1.
  2. **Dead-end tier and impossible sequencing:** By Document 3's own benchmarks, reading JS objects in place takes **1.55 ns/obj** (1.3 ns in hand-written C) — **4.4× slower than native Laser records (0.35 ns)**, incompatible with `fast` bodies, and **more than 2× slower than Ibex3's own experimental typed compiler (0.61 ns)**. Its headline win is only against `serde` (30.14 ns), an artificially slow baseline. Worse, building it second while Laser lacks `f64`, growing memory, and general strings directly contradicts Test #5 (replacing a hot `serde` call in Exact3, when Document 1 states Exact3 cannot be written in Laser today).
- **What I would do instead:** Do not add a second pointer-chasing, tag-checking codegen path coupled to Ibex3's GC internals. Because you own Ibex3: (a) cross the boundary on **TypedArrays / flat packed native buffers (or Ibex3 native typed-struct storage)** for hot bulk data (0.35 ns, zero tag checks, works with SIMD/`fast` bodies); (b) let **Ibex3's own typed compiler** (already 0.61 ns) handle loops over ordinary JS objects; and (c) defer any JS-object interop until the core language can express real Exact3/Ibex3 components. If you still build in-place JS reading later, either validate all elements and fields upfront (and re-benchmark against a direct non-serde copier) or explicitly abandon "identical to eager copying" as the contract.

---

#### Answers to the Four Questions

##### 1. Is the case strong enough to go on, or should they build the same tools for Rust?
**Build the same tools for Rust** (unless the owner explicitly downgrades Laser from a Rust replacement to a narrow verified-kernel DSL).

The owner's own evidence is clear:
- What caught the most defects (`law`s, bad-disk models, `doubt`) *"needs no new language."*
- Speed came from algorithmic ideas where Rust matched R (0.98–0.995), while R missed the SQL engine bar by 13% on two statement types.
- Of Document 1's four justifications for a new language, the two unproven ones (`fast` bodies and JS-in-place) are weak as designed, tokens are only a 22.6% win (easily offset by LLMs' deep Rust fluency vs. agents having to read Laser's compiler), and automatic `stops` harnesses are largely achievable on a restricted safe-Rust subset via Kani function contracts (`requires`/`ensures` + auto-harness tooling) without maintaining a language and compiler.
- Meanwhile, Rust already solves the hard systems problems Laser has not yet confronted (growing memory, floats, threads, generics, ecosystem), and Step 3's stop rule (n=2 authors per side, tested on tasks inside Laser's current integer/fixed-buffer subset) is neither statistically reliable nor representative of real systems work.

**Confidence: 80**

##### 2. Document 2: right design, right theorem, right Stage A?
- **Design:** Splitting into an untrusted searcher and a Lean-proved checker over a small core IR **is** the right high-level strategy, but a closed, hand-rolled ≤1,500-line algebraic checker is **not**. Take a **different design**: a tiny verified **VCG** in Lean (proved once for cutpoint simulation, invariants, memory framing, and termination) paired with existing Lean-proved certificate checkers (`bv_decide`/LRAT for loop-free bit-level SIMD/lane algebra, `Farkas`/`omega` for linear bounds/termination, and ring/AC normalization for wide word reductions).
- **Theorem:** **No.** It needs **bidirectional observational equivalence** so `fast` cannot return a wrong answer when `plain` diverges, explicit slice-disjointness/memory-model preconditions, and an explicit requirement that `stop` is unrecoverable process abort if memory is allowed to differ on stop.
- **Stage A and fairness:** **No.** `total` and `find` are both read-only and skip mutable memory, aliasing, deferred-stop writes, call-graph cycles, and `blend` (the admitted hard part), allowing Stage A rule 3 to miss `stale`, `blocks`, and `circle`. Rule 4 (≤1 s) is ambiguous between compiled Lean and Lean's kernel, and the 3-session stop rule encourages hard-coding just `total`/`find` instead of de-risking the real problems. Replace Stage A with **`find` + `blend` (or `adds` + `blend`)** including mutable memory and call graphs in the core, and set separate budgets for compiled vs. kernel checking.

**Confidence: 85**

##### 3. Document 3: are its rules enough for JS invisibility, and is it the right thing to build second?
- **Enough for invisibility?** **No.** Lazy field/element validation visibly diverges from eager copying (`serde`) whenever fields go unread (`id`, or `price`/`qty` when `active == false`, right in `total`) or execution returns/stops before later invalid elements or getters — directly violating Rule 2 and Test #3. `SharedArrayBuffer`-backed TypedArrays also violate Rule 1, and partial `edit` writes before a stop/error diverge from copy-in/copy-out semantics.
- **Right thing to build second?** **No.** It targets a dead-end performance tier (1.55 ns/obj — slower than Ibex3's own experimental typed compiler at 0.61 ns, and 4.4× slower than native records at 0.35 ns with no `fast` bodies) and depends on testing against a hot Exact3 `serde` call while Laser lacks `f64`, growing memory, and general strings. Fix plain-code speed and missing core language features first, and share flat native buffers / TypedArrays across the Ibex3 boundary for hot bulk data.

**Confidence: 90**

##### 4. One or two changes to make the resulting code faster without weakening a guarantee
1. **Lean-proved static check elimination + runtime-guarded loop versioning:** Build a small, proved-once Lean pass (interval arithmetic, `for 0..<len` induction, dominating length/branch guards, and constant-table value bounds) to drop checks that cannot fail, paired with explicit runtime-checked loop versioning (`if` guard hoisted before a check-free loop, checked fallback in `else`). This eliminates almost all bounds, narrowing, and arithmetic checks across *every* function (e.g., all arithmetic checks in `blend`, overflow in `count`, bounds in `find`/`adds`/`cells`, constant-table masks in the bytecode decoder, and hot loops in the SQL engine), unlocks Clang auto-vectorization on plain loops without unproved 64-turn speculative rollback, and strictly preserves Rule 2.
2. **Propagate Laser's already-enforced `edit` disjointness and proved invariants to Clang/LLVM (`restrict`/`noalias`, `nonnull`, and `assume`):** Laser's loans and `pub` doors already guarantee that an `edit` slice never aliases another slice, yet lowering slices through plain C structs hides that guarantee from LLVM (unlike Rust's `&mut`, which emits LLVM `noalias`). Lowering slice pointers to local `T * restrict` variables (or emitting LLVM IR `noalias`/`nonnull`/`llvm.assume` directly for Lean-proved bounds) weakens zero guarantees and immediately unlocks vectorization, loop-invariant hoisting, and elimination of runtime alias-check overhead on short loops and SQL engine internals.

**Confidence: 85**

## Second pass

#### Fundamental Issues

##### 1. Document 1 — The deciding test measures the wrong thing with a broken metric and cannot justify a new language

* **Issue:** Document 1 commits to deciding whether Laser should replace Rust using a single metric—*agent tokens spent until passing hidden tests at ≤ 1.1× the speed of the best version in any language*—on three isolated leaf components that still lack generics, traits, threads, and a package manager, with a pass bar of 25% fewer tokens.
* **Why it is fundamental:**
  * **Wrong bar for a new language:** Even a clean 25% token reduction on three leaf modules does not remotely pay for the permanent cost of a bespoke systems language (compiler, stdlib, concurrency, abstractions, debugger, ecosystem, and fighting every future model's Rust pretraining). Document 1 also leans too hard on Background A's token evidence: R's 50% token advantage over K swung to 88–122% depending on whether its operand table and K's test code were counted, R's first correct version was 56% *longer* than K's (2,591 vs. 1,657 tokens), and the agent had to read Laser's compiler because the README wasn't enough.
  * **Ignores the owner's actual differentiator (Rattle-grade verification):** Passing hidden tests does not measure verification strength; an unverified program that happens to pass hidden tests beats a formally verified one that spent more tokens. Penalizing tokens creates a direct incentive *against* running `ask`, `doubt`, and `stops`. Meanwhile, Document 1 openly concedes that Laser does *not* reach Rattle's strength (laws are fuzzed or bounded to small lengths, `stops` only checks panic freedom using Kani/CBMC with manual `needs`/`gives`/`keep` contracts, and Document 2 leaves Clang unverified).
  * **Structurally broken metric:** Agents cannot see the hidden tests and cannot know what speed an outlier agent in another run will set as the 1.1× cutoff. As Background A demonstrated (where a 2× speedup came purely from an algorithmic insight that Rust matched at 0.98–0.995×), one lucky algorithmic idea can push most other runs past 1.1× and score all of them as "the worst"—turning a continuous measurement into high-variance cliff noise. The interaction between "ideas go across" and the 1.1× cliff is also undefined.
  * **Wrong scope:** Passing on three single-module leaf components without concurrency or abstraction validates a leaf DSL, not a replacement for Rust.
* **What to do instead:** Stop using token count as the deciding number. Decide on capabilities Rust structurally cannot match: **(a)** defects surviving an independent adversarial audit, **(b)** total engineering/agent effort required to obtain *comparable machine-checked unbounded safety and functional guarantees* (not just passing hidden tests), and **(c)** out-of-the-box speed on real workloads *after* algorithmic ideas are normalized across both languages (with no secret-best-speed cliff). Set a step-change hurdle (e.g., an order-of-magnitude drop in verification effort or surviving defects on non-trivial stateful systems), and explicitly decide whether Laser is targeting a *verified leaf-kernel language* or a *Rust replacement*—those require completely different evaluations.

---

##### 2. Documents 1 & 2 — Inverted roadmap: formalizing a Lean Core IR and SIMD checker before resolving the language-killing unknowns (growing memory and floats)

* **Issue:** Document 1 schedules Document 2's Lean formalization, Core IR, C backend, and SAT-backed checker as **Step 1**, ahead of **Step 3** (growing memory and floats).
* **Why it is fundamental:**
  * Document 1 itself identifies growing memory and floats as **existential kill criteria** (*"If one of them needs lifetimes, or takes `stops` away, the case for this language is gone"*), and notes that `stops` only covered all 144 SQL DB functions cleanly because all memory was handed in from outside.
  * Both features directly reshape the Core IR that Document 2 wants to freeze in Lean: growing memory changes the memory model, aliasing invariants, and rollback semantics; IEEE-754 floats are non-associative (breaking Document 2's "Sums" normalizer and exact-equivalence SIMD reductions) and hostile to SAT bit-blasting.
  * Meanwhile, the only stated justification for doing Document 2 first (*"It repairs something that is on by default"*) is trivial to solve without Lean: disable the unverified 64-turn compiler pass by default behind a flag, just as fast bodies were already gated behind `--believe-same`. Document 2 admits 64-turn blocks brought the SQL database **nothing**, and neither Exact3 nor Ibex3 has been measured. Building a Lean formalization first maximizes sunk cost on an unvalidated optimization over a toy language subset.
* **What to do instead:** Flip the order immediately. Gate the 64-turn pass behind an opt-in flag today, then design **growing memory and floats first** (including whether `stops` and loan-free ownership survive them). Simultaneously measure Exact3 and Ibex3 to see whether verified fast loops even matter on real workloads. Only write Document 2's Lean Core IR *after* growing memory and floats are settled and proven viable, so the Core IR models the real language once.

---

##### 3. Document 3 — "Check every declared field first" destroys the premise of dual-compiled in-place JS object reading, and the first measurement uses a `serde` strawman

* **Issue:** Once invisibility forces checking every declared field of every object before the Laser function runs, Document 3's design pays two pointer-chasing passes over scattered JS heap objects while coupling Laser's compiler to Ibex3's internal heap and GC—yet its go/no-go test measures only whether slow `serde` copying (29.8 ns/obj) is ≥ 50% of an Exact3 call.
* **Why it is fundamental:**
  * **Check-first invalidates in-place reading:** In the lazy prototype (1.55 ns/obj), in-place reading skipped unread fields. Once Pass 1 must chase every object pointer, check every shape, and load/validate every declared field anyway, **discarding those unboxed values and re-chasing the exact same JS heap pointers in Pass 2** (2.24 ns/obj) is strictly inferior to a **shape-specialized bulk unpacker** that writes the already-validated fields sequentially into a flat native scratch buffer during Pass 1 and runs the *single* standard native function at 0.35 ns/obj. At large array sizes that exceed L1/L2 cache, Document 3's two-pass design streams the entire scattered JS heap from DRAM *twice*, whereas unpacking streams the scattered JS heap once and then runs SIMD-vectorized native code over compact packed memory.
  * **The "same pass" escape hatch (1.76 ns/obj) is unsound:** Whenever a function can stop (e.g., `total` overflowing `u64`—which Document 1 notes happens at 65,537 rows) or return early (`find`), fusing validation with execution throws the wrong error (Laser stop instead of conversion error), returns early instead of throwing, or skips getters on later objects.
  * **Wrong go/no-go baseline:** Document 3's own numbers show **Ibex3's existing record view** is already 4.28–5.20 ns/obj (eliminating 83–86% of `serde`'s 29.8 ns overhead without touching Laser's compiler), and **Ibex3's own JS compiler** runs at 0.61 ns/obj (3.7× faster than check-first Laser in-place reading!). Using `serde` ≥ 50% as the gate almost guarantees a false positive that justifies a fragile compiler backend (with no SIMD, no `edit`, no `extern fn`, no `u64`/`i64`, and GC coupling) to capture a tiny residual margin over a fast unpacker or Ibex's existing view.
* **What to do instead:** Drop dual-compiled in-place object reading from Laser. Keep O(1) raw-pointer views for TypedArrays (standard FFI, zero compiler coupling), and for arrays of JS objects build a **shape-specialized fast unpacker** into a flat native scratch buffer (reusable by both Rust and Laser, preserving 100% copying semantics, enabling SIMD `fast` blocks and `edit`, and keeping GC/heap layout out of Laser's compiler). Benchmark Exact3's hottest calls against *that* unpacker, Ibex's existing record view, and Ibex3's JS JIT before considering any compiler-level JS heap integration.

---

##### 4. Document 2 — Restricting `fast` blocks to fixed-`K` turns with scalar boundaries breaks reductions, variable-stride kernels, floats, and register control—while still missing Rattle's TCB

* **Issue:** Limiting authors to a block that executes a fixed `K` turns of a single plain loop and returns to the plain loop's scalar variables at every block boundary prevents carrying SIMD state across iterations, excludes most non-trivial systems kernels, cannot survive floating-point vectorization, and leaves Core→C and Clang `-O3` unverified.
* **Why it is fundamental:**
  * **No cross-iteration vector accumulators:** Any reduction (`total`, `count`, dot product, CRC, histogram) must horizontally reduce back into the plain loop's scalar variables every `K` turns. Document 2's own benchmarks expose the cost: `total` in blocks is **60% slower than the plain loop** (1.17 vs. 0.73), and `count` short fails the RFC's own 1.15 bar (1.20 vs. 0.97 free form) because Background C's dynamic inner batching (`min((len - at) / 64, 255)`) cannot be expressed with a fixed `K` without either paying horizontal reductions every 64 bytes or choosing `K = 16,320` (which skips short inputs and blows up unrolled checking).
  * **Excludes the very workloads Document 1 targets:** Out of Document 2's 6 microbenchmarks (10 cases), blocks meaningfully beat plain *and* match/beat Rust on only 3 (`blend`, `cells`, `count` long). Parsers (UTF-8, JSON, varint), codecs, stream compaction/filtering, hash probes (`lookup`), bytecode interpreters (`machine`), and multi-loop tiled algorithms are variable-stride or multi-loop and cannot be written as fixed-`K` single-loop blocks at all.
  * **Breaks on floats and doesn't reach Floor 5 or Rattle:** Vectorizing floating-point sums requires reassociating additions, which changes rounding—so an exact-equivalence checker must reject them. Register-level Arm64 control (Floor 5) also lives across loop iterations, not inside a compiler-generated C wrapper loop. Worse, checking at a 30-form Core IR leaves **Source→Core**, **Core→C** (including SIMD lane ops that occur *only* in fast blocks and type-punning casts like `Pixel[] as u32[]` that risk C strict-aliasing/alignment UB), static non-aliasing/no-recursion passes, and **Clang `-O3`** completely trusted—far weaker than Rattle's machine-code guarantee.
* **What to do instead:** Rather than a single "fixed-`K` scalar-boundary block" template, support a small family of **proved-once loop skeletons**—at minimum: **(a)** fixed-`K` map/search (the current block), **(b)** split-reduce / associative-commutative fold where a vector accumulator persists across iterations and reduces once at the end (fixing `total` and `count`), and **(c)** bounded variable-stride chunking (`1..=K` turns per step) for parsers/codecs. Explicitly decide whether Rattle-level machine-code assurance is still a real goal; if so, target LLVM IR or Arm64 validation rather than stopping above Clang with an unverified C printer.

---

##### 5. Document 2 — Routing the compiler's own 64-turn pass through a per-loop SAT/Lean checker instead of proving the generic pass once

* **Issue:** Document 2 verifies the compiler's automatic 64-turn speculative strip-mining transformation (`turns.py`) by feeding every compiled loop's 64-turn block through the same per-block SAT/algebraic equivalence checker used for author-written SIMD bit-hacks.
* **Why it is fundamental:**
  * This conflates two completely different verification problems. Author-written `fast` blocks invent arbitrary algebraic/bit-level rewrites and therefore need per-block translation validation. The compiler's 64-turn pass is a **single, uniform, mechanical program transformation**: run the exact same loop body AST 64 times under a flag-raising/write-buffering interpretation and commit iff the flag is clear.
  * Unrolling 64 iterations of arbitrary user loops into a SAT/algebraic checker adds compile-time latency (up to 30 s per loop), explodes on loops containing 64-bit multiplies or complex expressions (Stage B1 already budgets for 10% failure), and fails completely once floats arrive—even though the transformation never changes arithmetic order at all.
* **What to do instead:** Prove the compiler's speculative flag-and-buffer strip-mining transformation **once** by structural induction over the Core IR in Lean (showing that the flag-raising interpretation of any pure/disjoint-write body `B` agrees with the trapping interpretation whenever the flag stays false, and writes nothing otherwise). That yields **100% coverage**, **0 ms compile-time proof search**, and works automatically for 64-bit arithmetic, helper calls, and IEEE-754 floats.

---

#### Four Questions

##### 1. Document 1's test and deciding number
**No** to both. The test will not settle whether Laser should be a language, and its deciding number is the wrong one.

* **Why it won't settle the question:** Testing three isolated leaf components without generics, traits, threads, or a package manager cannot validate a replacement for Rust—only a leaf-kernel DSL. Three components is too small a sample of problem shapes to generalize, pretraining familiarity (billions of Rust tokens vs. zero Laser tokens) severely confounds the result, and a 25% token reduction on leaf code is far too low an economic bar to justify building and maintaining a new systems language. Most critically, the test does not measure the owner's core differentiator (verification strength approaching Rattle at low effort).
* **Why the deciding number is wrong:** "Tokens until passing hidden tests and ≤ 1.1× the best version in any language" depends on two thresholds invisible to the agent, creates a high-variance cliff whenever one agent discovers an algorithmic trick (as Background A showed), creates a perverse incentive *against* thorough verification, and elevates rapidly cheapening token spend over defect rates and formal assurance.

**Confidence: 90**

##### 2. Document 2's restriction, proof sufficiency, and Stage A
**No** to all three.

* **Is the restriction right?** It cleanly eliminates the multi-loop bugs that broke `same`, so it is a good *special case*, not the right general restriction. Forcing every block back to scalar variables breaks reductions (`total` is 60% slower than plain; `count` short fails the 1.15 bar because dynamic 255-iteration batching doesn't fit fixed `K`); fixed stride excludes parsers, codecs, hash lookups, interpreters, and the SQL DB; exact equivalence rejects vectorized float reductions; and per-block checking is the wrong tool for the compiler's uniform 64-turn pass.
* **Is what it proves sufficient for its claim?** No—there are gaps in both the stated Lean obligations and the TCB:
  * *Proof obligations:* Row 2 (*"returns the same in one of these turns"*) omits requiring that no *earlier* turn in `i..<i+k` stopped or returned a different value and that memory matches the exact returning turn. Early-start overlapping (*"carries nothing from turn to turn"*) is **unsound** as stated: `blend` carries no scalar variables across turns, yet re-executing earlier turns double-blends `to[i]` and corrupts memory—early-start requires write-read idempotency/non-interference. Quantifying over arbitrary pre-turn states without propagating pre-loop assertions and inductive loop invariants (e.g., `n <= i` in `count`) either rejects valid blocks or fails on unreachable states. Row 3 must also explicitly prove zero writes on every failing path.
  * *End-to-end TCB:* Proving equivalence on the Core IR still leaves Source→Core, Core→C (especially SIMD lane ops that do not cancel out, plus type-punning casts like `Pixel[] as u32[]` that risk C strict-aliasing/alignment UB), static alias/recursion checks, and Clang `-O3` unverified—so the claim does not hold for the shipped binary.
* **Will Stage A show whether the idea works?** No. Both `adds` and `blend` are stateless, branchless, lane-independent, small-bitwidth kernels. Stage A tests **none** of the hard parts of the design: not the "Sums" solver, not Bits+Sums composition (as in `count`'s `some -% eq_mask`), not loop-carried state, not early return or early-start (`find`), not conditional control flow (`cells`), not 64-bit multiplication scalability, and not 64-turn compiler blocks. Passing Stage A proves only that Lean's existing `bv_decide` checks trivial elementwise bitvector blocks.

**Confidence: 92**

##### 3. Document 3's rules and first measurement
**No** to both.

* **Are the rules enough to make reading in place invisible?** No:
  1. **Single-pass fusion is unsound:** Allowing checks to run in the same pass as the function breaks invisibility whenever the function can stop (e.g., `total` overflowing on row 5 before discovering `price: 1.5` or a getter on row 500) or return early (`find`), yielding the wrong error, no error, or missing getter side effects.
  2. **Undeclared properties and descriptors vs. `serde`:** Standard JS-to-`serde` deserializers iterate own enumerable keys, which invokes getters on *extra* undeclared fields and ignores non-enumerable declared fields. Checking only declared fields via shape slots diverges from `serde` unless exact object-kind, own-enumerable, and extra-property rules match `serde` verbatim (and rejecting objects with extra fields hurts real JS callers).
  3. **Array/TypedArray/GC hazards:** Dense array checks must exclude subclasses with overridden accessors, non-plain prototypes if `serde` uses iteration (`Symbol.iterator`), and detached TypedArray buffers. Rule 2 also assumes preventing JS calls/allocation on the current thread stops Ibex3's moving GC—which fails if Ibex3 uses or ever adds concurrent/background compaction or requires safepoints in long native loops.
* **Is the measurement that comes first the right one?** No. Measuring whether `serde` (29.8 ns/obj) is ≥ 50% of an Exact3 call only measures how slow `serde` is, not whether dual-compiled in-place reading (2.24 ns/obj) is worth its complexity. It ignores **Ibex3's existing record view** (4.28–5.20 ns/obj), **Ibex3's own JS JIT** (0.61 ns/obj), and a **shape-specialized bulk unpacker** into flat native memory (one pointer-chasing pass + 0.35 ns/obj native SIMD).

**Confidence: 90**

##### 4. What to change before the first line of the checker is written

1. **Invert the roadmap—do not start the checker yet.** Gate the unverified 64-turn compiler pass behind a flag today, then design **growing memory and floats first** so you know whether Laser's thesis (`stops` + no lifetimes) survives them and what the real Core IR must represent. Measure Exact3 and Ibex3 workloads first to verify that `fast` blocks actually move the needle on real code.
2. **Remove the compiler's 64-turn pass from the per-block checker.** Plan to prove that uniform flag-and-buffer strip-mining transformation **once** by structural induction in Lean instead of translation-validating every loop with SAT.
3. **Fix Document 2's block abstraction and formal specification up front.** Add a proved-once **split-reduce / fold** skeleton (so vector accumulators stay in registers across iterations) and decide how float reductions fit; tighten Row 2 (no earlier stops/returns, exact memory state), early-start preconditions (memory idempotency, not just no loop-carried scalars), zero-write give-up, and loop-invariant/precondition propagation; and build a differential fuzzer comparing the executable Lean Core against compiled C on lane ops and type-punning casts from day one.
4. **Replace Stage A with a falsifying test suite.** Include `count` (Bits+Sums composition + loop-carried accumulator), `find` (early return + early-start), `blend` (bit-blasting + reinterpretation), and a conditional or 64-bit-multiply block so Stage A actually tests the hard risks before Stage B.
5. **Fix the gates in Documents 1 and 3 before committing further build effort.** Replace Document 1's token-cliff metric with a verification-and-defect-centered evaluation worthy of justifying a language, and replace Document 3's `serde` baseline with Ibex's record view, Ibex3's JS JIT, and a shape-specialized bulk unpacker (dropping the unsound single-pass fusion claim).

**Confidence: 90**
