# Panel Review — LLP 0017 / LLP 0017.000 (Pass 2): Opus (`claude-opus-5-5`, `xhigh`)

- **Family:** Anthropic Claude (Opus)
- **Provider / Runtime:** `claude -p --model opus --effort xhigh --tools ""` (`claude-opus-5-5`)
- **Date:** 2026-12-11
- **Redacted:** No
- **Method:** Independent blind Pass 2 panel review over frozen [pass2.panel-input](0017-phase-35-reassessment-and-rfc.pass2.panel-input.md); zero tools, zero visibility into other panel seats.

---

# Pass 2 Review: LLP 0017 / LLP 0017.000

The revisions fixed the Pass 1 direction. Four fundamental issues remain. Two of them come from the revisions themselves, and both concern the P0 hotfix, which is where this plan most needs to be crisp.

---

## 1. Step 0 is no longer a standalone hotfix, and it contradicts the gate sequencing

**Issue.** Pass 1 asked for the `inout` fix to land alone and first. The revised Step 0 now also carries:
- new language restrictions (`out` forbidden on `AffineRaii`, `MutSlice` rebinding as a Tier-0 error);
- an `@export_abi` guard that is still undecided ("disjointness trap *or* copy-in");
- the full conformance matrix;
- a 200+-program structured generator.

This creates three contradictions:
- **The matrix is placed in two gates.** §1.6 puts it in "Gate 3.5a/b" and §2 puts it in Step 0.
- **The matrix depends on later work.** It includes a "single/multi-module call" dimension, but multi-module `laser test` only exists after Gate 3.5b. Step 0 therefore either blocks on 3.5b or its cross-module coverage is empty. Cross-module ABI agreement (`.lsri` hash vs. header vs. callee) is exactly where a lowering-table change is most dangerous.
- **The files are near the hard cap.** `laws.rs` and `emit.rs` each have about 90 lines left before 1,500, and splits are sequenced *after* Step 0. A bundled Step 0 is likely to hit the cap mid-hotfix.

**Why fundamental.** A live P0 miscompilation now waits on a generator project, and the plan's own gate order cannot be satisfied as written.

**Instead.** Make Step 0 the smallest sound change:
- Put `c_param_passing` in a new `param_passing.rs`, used by `emit.rs`, `ffi.rs`, and `.lsri` hashing. This also avoids consuming cap budget.
- Include only the ownership rule the new lowering *needs* to stay sound: no `DropLocal` or `move` on `inout`. Passing `Arena`/`Pool` by `MutPtr` otherwise turns a callee drop into a caller use-after-free.
- Add hand-written regression rows for every type class × `inout`/`out`.
- Add one hand-built two-module Cargo/Sunfish test asserting that header, `.lsri`, and callee agree.
- Bump the Sunfish cache/ABI epoch. Changing the C calling convention of existing signatures is exactly the warm-cache hazard class from LLP 0015.
- Restore `sha256_compress`.

Then do the splits. After that, run the matrix + generator + ABI checker as their own gate, once multi-module `test` exists. The `out`/`AffineRaii` restriction, `MutSlice` rebinding rule, and `@export_abi` guard go there or in 3.5b, with the guard reduced to a single decided mechanism.

## 2. The hotfix changes `inout` semantics in C without stating the language semantics Pilot must match

**Issue.** Per Crack 1, Pilot implements `inout`/`out` by writing results back into caller locals, which reads like copy-in/copy-out. The fix makes C pass by reference.
- Under Law-1 non-aliasing, the two agree on normal return.
- They diverge on **trap paths**: C leaves partial callee mutations in caller storage, while a copy-back Pilot does not.
- The revision explicitly relies on trap-time observability: "`out` zero-initialized on entry so trap-unwinding never observes uninitialized storage." Under copy-back Pilot, the caller sees the *old* value after a trap. Under by-reference C, it sees zeros or partial writes.

The rule added to close a hole therefore creates a new Pilot-vs-C divergence, on exactly the paths DST and fault injection exercise.

The same table also leaves `inout`/`out` on `Slice`/`SlabView` descriptors as `ByVal`. Only `MutSlice` rebinding is forbidden, so rebinding an `inout Slice` parameter still diverges. That is the exact bug class being fixed, in the table meant to be authoritative.

I cannot verify Pilot's behavior on traps from the frozen text. That uncertainty is the point: the RFC does not pin it down.

**Why fundamental.** A "single authoritative" lowering table is only authoritative relative to a stated semantics. Without one, the conformance matrix has no defined correct answer on trap rows.

**Instead.**
- Add a normative sentence to LLP 0011.000. Either:
  - `inout`/`out` are by-reference and Pilot writes through to caller storage immediately; or
  - a trap is step-terminal and caller state is unobservable/poisoned afterward.

  Then make Pilot and the matrix match, including explicit trap-path rows.
- Forbid `inout`/`out` on all view types. Views are already second-class, and mutation goes through an `in MutSlice`. That way every `inout`/`out` row is `MutPtr`, with no exceptions.

## 3. Whole-root, lexically scoped Law-1 locking may not support Gate 3.5c's "one pure Beam step"

**Issue.** If `rx_buf` lives in Target B's uniform-ownership `ConnState` root (the motivating `conn_machine.lsr` case suggests it does), then holding `body`/`sig_hex` views from `st.rx_buf.sub(...)` takes a shared lock on all of `st` for the views' lexical scope. While those views are live, the step cannot:
- write the response into `st`'s transmit buffer;
- advance `st.phase`;
- make any `inout` call on `st`.

The collapsed step must still verify HMAC over `body`, format the response, and update `st`. It is then forced into inner-block choreography plus copies through local scratch. Some of the duplicated-scratch shape that 3.5c is meant to remove comes back.

Separately, "`let`-only, non-rebindable" is neither necessary nor sufficient for the claimed by-construction guarantee. If Beam has block or `if`/`match` expressions, a `let` in an outer scope can still be initialized from an inner-block root. The real invariant is *view scope ⊆ root's declaration scope*. That is a scope-inclusion check, not a mutability rule.

**Why fundamental.** The 3.5b soundness rule and the 3.5c exit gate ("0 C round-trips, 0 duplicated formatters") have not been checked against each other. If they conflict, 3.5c fails or gets quietly re-scoped.

**Instead.**
- State the escape rule as scope inclusion.
- Either adopt **static field-path locks** for `Record` roots (`st.rx_buf` vs. `st.tx_buf`), keeping whole-root locks for `Sum` payloads, `Pool` slots, and indexed elements; this is sound and well understood.
- Or, before freezing 3.5b, sketch the collapsed Target B step under whole-root locking and confirm it type-checks without new copies.

## 4. The cited Edge-2 evidence is a failure the Priority-1 witness checker does not obviously catch

**Issue.** Crack 5 justifies Edge 2 as Priority 1 partly by LLP 0015's warm-cache soundness hole. That was a *pipeline/binding* failure: a valid-looking proof reused for the wrong program. A Lean-checked Farkas/Octagon certificate checker proves that a witness discharges a VC. It says nothing about whether:
- the VC correctly encodes the check being deleted; or
- the VC belongs to the current IR.

Unless both are inside the checked boundary, the Priority-1 item hardens arithmetic, which has not been the observed failure mode.

**Why fundamental.** Phase 4's headline priority should close the risk it cites. As written, it may not.

**Instead.**
- Define the checker's trust boundary as `IR hash → VC generation → witness`.
- Re-check witnesses on every build, including Sunfish cache hits, against VCs regenerated from current IR.
- Name VC generation explicitly as checked or as residual TCB.
- For Edge 2, the Edge-3 generator should emit boundary-value inputs at every deleted-check site, assuming Pilot retains deleted checks. That gives Edge 2 a cheap differential detector now instead of relying on "hides by construction."

---

## No other fundamental concerns

- Keeping the Roc-style driver and deferring `extern fn` is right.
- The narrowed `std/` is right.
- The friction-study reframing is honest and appropriately non-blocking.
- The hypothesis-confirmation table is properly conditional.

---

**Verdict:** Ready with minor fixes. The direction is sound. Issues 1 and 2 should be resolved in the text before the hotfix starts, because they define what "fixed" means for a P0. Issue 3 should be resolved before 3.5b's rules freeze. Issue 4 should be resolved before Phase 4 scoping.

**Confidence:** 74
