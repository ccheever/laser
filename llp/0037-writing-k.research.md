# LLP 0037 — Writing K after two Exact3 experiments

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Verification, Exact3
**Author:** Codex
**Date:** 2026-12-13
**Related:** [First study](0034.010-rust-authoring.research.md), [graphemes](0036-exact3-graphemes.research.md), [checked ranges](0036.004-checked-ranges.rfc.md), [writing a sequence](0037.000-write-next.rfc.md), [proof failures](0037.001-lean-feedback.rfc.md)

## Where writing the port took attention

[observed] The first study covered closed outcomes and single-field edits. This pass studies writing into borrowed storage, explaining failure and measuring code across a call boundary. Sources are the pre-edit `generated/kernel.lsrk`, `src/roots.lsrk`, `src/reset.rs` and `src/rustword.rs` in Laser-Ranges.CevLgD and Exact3 c412b1a3. These are two functions by the same author, with a deliberately tiny second example. There is no measured human preference, completion time or model success rate here.

[observed] In `boundaries` six stores through `offsets[n]` pair with six increments, including two sides of a branch, a checked Unicode path and two final writes. In `roots` the only loop has the same pair. This Rust code resets the entire vector.

```rust
roots.clear();
roots.extend(0..b.len());
```

[observed] The K kernel below gets a preallocated slice with length equal to the number of bodies. In the adapter Rust still owns clearing, growth, conversion to a bounded length and checking the returned count. Even perfect syntax in K leaves that integration cost.

```text
var n: u32=0
for j in 0..<dst.len:
  dst[n]=as_u64(j)
  n+=1
return n
```

[inferred] A missing increment is an ordinary legal overwrite in general K. A prefix build can detect broken publication at runtime. Neither helps the reader distinguish an intentional overwrite from an edit mistake at the store. Keep the cursor and capacity visible. Test a single operation that conveys both effects. Evaluate concision separately from correctness, including what happens when inserting `continue`. A high-level growable collection would change the memory model of this example.

[observed] A native Lean build of `series` with `for j in 0..<limit+n` returned “portable K failed Lean certification or cutpoint check”. Verification reported “bound.function 0 failed Lean cutpoint check” alongside residual checks. A programmer has to find the right function before trying a different expression. In the port the word loop already uses an explicit `blocks` binding. This is evidence for better failure reporting. It does not localize the rejected proof to one operator.

[inferred] Ideally show the K declaration and failed obligation directly at build time. Avoid automatically rewriting bounds or recommending proof bypass. A short expression can read a changing cursor, trap or sit in a guarded branch. We need evidence of evaluation and proof equivalence before silently moving it.

## What remains expensive

[observed] The measurements in LLP 0036.004 include a faster ASCII path and a second link order that flips the comparison with tuned Rust. Resetting eight reused slots adds about one nanosecond compared with Rust. A prettier spelling that emits the same code cannot close that gap. The host still decides how many bytes can be written and whether to publish the prefix. Returning zero can conflate an empty success with refusal outside the grapheme convention.

[inferred] Use [0037.000](0037.000-write-next.rfc.md) and [0037.001](0037.001-lean-feedback.rfc.md) as separable trials. Keep explicit edit parameters, caller-managed capacity and the existing flags for now. Defer an output type, automatic allocation, a special range primitive, changing the result ABI and inferring optimizer permissions from syntax. A future trial should include a third client with recoverable capacity failure, plus a real call site in K, before choosing a writer type. Compare code, error recovery, memory and full-call latency. The earlier layout arithmetic and text-view questions remain open.

## Reassessment after the first review

[observed] Astra and Neon proposed removing the cursor from roots. The direct spelling below passed Lean (one of one site approved). No range site was selected. The compiled object still has paired vector stores. With eight reused slots the median time was 2.804 ns versus 1.813 ns for shipping Rust, paired +52.66% [49.93, 57.71]. In the original study this was 2.758 versus 1.801 ns (`physics/summary.txt`, row `reuse 8 ship krange`). The direct trial repeated all 51 pairs, heap comparisons, solver tests, state hashes and scenes. See `author/summary.txt`, `physics/direct.asm` and `author/source/roots.lsrk`.

```text
for j in 0..<dst.len:
  dst[j]=as_u64(j)
return dst.len
```

[observed] Fable and Astra challenged the performance gate. I had labeled the validating Rust comparator `k/checked` and the checked scalar K comparator `k/scalar` in a shared table. Those are different baselines. Both reviewers read the former as K. The original `plan.txt` names the latter for retention of the experimental flag. The gains over scalar K are 24.54% and 14.20%. Comparisons with Rust still rule out adoption. The first packet also truncated the table before the requested reused-eight row. The revision includes the full rows and the original gate.

[observed] Fable challenged the one-function evidence. A reduced two-function variant has no overflowing series value, preliminary write or input decoding. The failed build still lacks a name, and verify says `limit.function 1 failed Lean cutpoint check`. Binding the upper limit before this loop succeeds. A separate negative control reads a slot on the right of an assignment. Portable verification succeeds for initialized storage. The prefix profile correctly rejects that read, reporting only `lowered bytes 147..157`. See `author/{limit,snapshot,loan}.lsrk` and matching `-before` files.

[inferred] Use direct indexing for full fills. Defer cursor syntax with one real filtered producer and no observed accidental omissions. Prioritize [proof diagnostics](0037.001-lean-feedback.rfc.md) and [write-only diagnostics](0037.002-output-feedback.rfc.md). Both should tell the author where to edit K. The two failures have different causes and different scopes.

## Results and decisions

[observed] The first packet and the revision are preserved with their independent Astra, Fable and Neon responses under `Laser-Ranges.CevLgD/panel/{author,refine}*` and `llp/reviews/0037-*`. The second round reviewed all three RFCs. All three reviewers supported the direct full-fill loop, deferring `write_next` and implementing both diagnostic changes. They asked for careful origin tracking, identity-safe call traversal, separation of proof and profile failures, tests of the cursor guard and more evidence about author mistakes. The Rust benchmark labels and smaller cases are explicit in the second packet. Several claims about the cause of timing differences and parity at large sizes remain hypotheses. The paired intervals do not establish them.

[observed] In a mutation trial, I deleted either line, duplicated either line or exchanged them at each of six sites. All 30 variants passed a release prefix build with Lean. That build certifies the requested obligations including `no_alloc`. It does not prove the intended offsets. On five test vectors with explicit expected offsets, 29 edits first failed with a nonzero runtime status and one first returned the wrong count. Removing the final increment made an empty string return zero instead of one endpoint. Zero is a legal refusal at this interface. The Rust adapter requires a positive count. None of the edits passed the output tests. See `src/mutations.py` and `author/mutations.txt`. This is a fault-injection study, with no estimate of how frequently authors make these errors.

[inferred] Prefer a way to express and check the result contract over a shorter store. The physics call permits a successful empty result. The grapheme call needs one end marker even for empty input. A general rule banning zero after a write would also break legal refusal after partial work. Keep the host checks, add the empty case to the continuing comparison and defer interface changes until a third writer is studied.

[observed] The compiler changes affect proof feedback and source reporting. The grapheme lowering produced identical C, generated Rust, headers and disassembled instructions after normalizing compiler-specific symbol prefixes and object paths. The direct roots example produced identical disassembled instructions to the explicit guarded cursor on this host. No performance credit goes to diagnostics. Results and reproduction instructions are in `Laser-Ranges.CevLgD/report.md`.

[observed] The working set links now point to this study and its two implemented trials. This pass rotated out the links for 0034.003, 0034.010 and 0036.003. The earlier range trial rotated out 0036.002. The documents remain available, including [the deferred alternative](0037.000-write-next.rfc.md). No proposal has been ratified.

## Can the writer describe its result?

[observed] At tree `7b4520fc` the direct physics loop verifies `ensures result==dst.len`. The cursor loop does not. For the grapheme writer, `ensures result<=offsets.len` is proved. A zero result always fits. The conditional rule for empty text is unsupported, even with a direct early return. A normal Lean library build accepts the intentionally false `ensures result==0` on the direct loop, consistent with [the effect-only build policy](0034.007-agent-authoring.rfc.md#source-contract-verdicts). The checked prefix profile refuses both true and false postconditions. See `Laser-Writer.58xiNM/trial` and `src/cases.py`.

[inferred] Separate two questions. Can the existing proof engine express a useful input-dependent count? Can a caller request publication only with proof of every result claim? Trial both for the two existing writers and the script-visible counter in [LLP 0036.005](0036.005-writer-results.rfc.md). A declaration should state the real rule without relying on storage order or telling K how to optimize. Any production decision still needs the full integrated Rust comparison.

[observed] [The two-round follow-up](0036.005-writer-results.rfc.md#decision-after-the-two-rounds) kept the existing linear clauses and checked them at the output boundary. The order-sensitive disjunction prototype required an extra branch and missed the original dropped-increment mutation in the remaining loop. The current set rotates out the link to [0037.002](0037.002-output-feedback.rfc.md). Its source reporting still applies.

[inferred] A clearer way to express refusal and successful completion is worth testing against a real paused operation. Keep cursor checks and an exact output oracle even when every declared count is proved.
