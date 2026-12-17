# LLP 0049.010, What should travel through a call? — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/contracts119.txt, SHA-256 7eb5e122248863922ee28567d5e32179188023e5503b78b9d283963646d913b1

## Second review

The revised research separates three genuine problems. The experiments still need tighter acceptance criteria, especially where the existing implementation would prevent the proposed evidence from being collected.

### 000 — Contract replay

**Blocker.** `BoundModule::replay` rejects missing postcondition coverage before returning a module. `check_graph` also requires a machine declaration. Introduce a provisional verification result retaining outstanding coverage obligations, then discharge them before publication. Allow a scalar-only graph without an unrelated assembly declaration.

Keep supplemental proof separate from authority to elide runtime checks. Require identical emitted guards and ordinary masks with supplemental replay enabled or disabled. Bind replay to the original typed IR before mask application.

Separate substitution failures experimentally. With `a>0` and unconstrained `b`, swapping arguments can fail solely on the requirement. Add a case with both positive and unequal so the requirement succeeds and the returned equality fails. Require weakening to fail even when the leaf body remains identical.

### 001 — Sibling validation

**Blocker.** Extending `slots` alone makes validation unsound. `Facts::kill` currently recognizes only editable parameters among validated inputs. A newly eligible loan could survive its own edit or an unknown write.

Use exact live loan identity for fact lookup and independently resolve every mutable input and write to its storage footprint for invalidation. Share the positive sibling-disjointness test, including known equal cuts and live views. Negating `conflicts_with` admits overlapping shared readers.

Test a predicate over both siblings, an edit through an alias, and a newly created sibling after validation. A reconstructed equal range cannot consume the original fact. Require rejection of same-loan edits even when the callee does nothing.

### 002 — Operation selection

**Blocker.** Selection-set equality and finding instruction words in an executable establish presence. Trace the unique call destination through the returned operand, rejecting discarded results, overwritten destinations and substituted equal-valued constants. Define whether the public root itself may be the terminal.

Add two public roots forwarding to the same terminal. Their requests must produce distinct bound evidence even when archive bytes coincide. Inspect linked call targets independently and retain `linked_verified:false`.

### Performance and adoption

The 64-word selected scan takes **1.993×** fused NEON Rust time. The largest interval includes regression. The unexpected large-array advantage over identical one-file code warrants randomized alignment and link-order controls. Batch reuse benefits both languages similarly. Successful no-replacement timings cannot establish general superiority.

Try checked cross-module specialization, short-input dispatch and vectorized range validation with proven narrowing. Preserve failure order, mutation visibility and overflow behavior. Give optimized Rust identical opportunities and measure shipping Rust separately through its actual integrated entry. Report paired uncertainty, stack, RSS, code size and release proof costs across successful and failing workloads.

Keep Rust shipping. None of these results establishes adoption parity.
