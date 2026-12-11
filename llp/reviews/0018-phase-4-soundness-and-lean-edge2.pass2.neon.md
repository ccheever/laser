### Blind Neon Panel Review (Pass 2) — Revised LLP 0018.000

The Pass 2 revision resolves the major Pass 1 blockers cleanly: cutpoint assertion maps with `FarkasCG` + `WrapPromote`, fail-closed per-site Lean deletion verdicts controlling `emit.rs`, early `ibex3-laser-optin` resync in Step 4.1, staged Step 4.2 vertical slice before Step 4.3 expansion, executable 4th-arm testing of `Semantics.lean`, banning `native_decide` plus `leanchecker`/`nanoda_bin`, and closing the two systemic Step 4.0 verifier bug classes.

Four load-bearing issues remain that will bite either soundness or Step 4.2/4.3 execution if not pinned down before coding:

---

#### 1. **Hidden TCB Hole in `emit_c` Bounds-Check Casts vs. `verify_t1` / Lean Semantics (`(uint32_t)(idx)` on 64-bit / Signed Indices)**
- **Where:** RFC §1.1 / §1.3 vs. actual C11 lowering in `crates/laser-emit-c/src/emit.rs` (lines 523, 538, 561, 576, 597, 622, 673, 716, 746, 834, 885, 1018–1021).
- **The bug:** Every runtime bounds check in `emit.rs` casts the index expression to `(uint32_t)(idx_s)` before comparing against `len`:
  - `if ((uint32_t)(idx) >= slice.len) return LASER_TRAP_BOUNDS;`
  - `if ((uint64_t)(uint32_t)(idx) + width > (uint64_t)slice.len) ...`
  - `for (l_iv = (uint32_t)(s_s); l_iv < (uint32_t)(e_s); l_iv++)`
  If `idx` has type `u64`, `usize`, or `i64` (e.g., `idx = 1u64 << 32`), `(uint32_t)(idx)` silently truncates to `0`, passes the runtime guard, and then either indexes `ptr[idx]` out-of-bounds (`SliceLoad`/`SliceStore` on line 544/582 use raw `{idx_s}`!) or silently reads index `0` (`SliceReadLe`/`V128LoadU`/`ArenaGet`). Even for `i32`, `ptr[idx]` when `idx` is unchecked relies on `0 <= idx`, while the checked path for `u64`/`i64` silently diverges from Pilot (`eval_int` compares `i128` against `len` without truncating to `u32`).
- **Why load-bearing:**
  1. Lean's fail-closed fallback (`unchecked = false -> runtime C11 guard`) is **not safe** if the C11 runtime guard itself truncates `u64`/`usize`/`i64` indices before comparing!
  2. Step 4.2's 4th differential arm (`Semantics.lean == Pilot == -O0 == -O3`) and the Step 4.0 deletion-soundness fuzzer will hit immediate divergence on 64-bit indices or `for` bounds unless `emit.rs` checks `idx < 0 || (uint64_t)idx >= (uint64_t)len` (or `laser-ir` restricts index/for-bound types to `u32`/`i32` with checked widening).
- **Fix needed in Step 4.0:** Either explicitly forbid non-`u32`/`i32` indices & `ForCounted` bounds at Tier 0, OR widen all C11 bounds guards to signed-negative + `uint64_t` comparison (and fix `ForCounted` loop variable/bound C type to match `iv`'s declared `ScalarTy`, not hardcoded `uint32_t`).

---

#### 2. **Uncertified `WrapAdd` / `ForCounted` / `SliceTail` Seam: `u32::MAX` Slice Length & `ForCounted` Increment Overflow**
- **Where:** RFC §1.1.1 bullet 4 ("seed slice parameters with exact `0 <= len <= u32::MAX`... `i < s.len` already gives `i <= u32::MAX - 1`, so `i + 1 <= u32::MAX` holds without any artificial `INT32_MAX` cap!").
- **Why this still breaks in two places:**
  1. Look at `examples/http_head.lsr:58` (`body_off: pos + 1`, `path_off = pos + 1`) and `emit.rs:1021` (`for (l_i = start; l_i < _end; l_i++)`). For `u32`, `pos < filled <= u32::MAX` gives `pos <= u32::MAX - 1`, so `pos + 1 <= u32::MAX` is indeed fine—**but** `SliceEqAt` / `SliceReadLe` / `V128LoadU` (`pos + 4 <= len`, `pos + 16 <= len`) and `verify_t1.rs:1173` / `1189` (`var - len <= -(c + width)` on `WrapAdd`) break if `len == u32::MAX` and `pos` is `u32` (actually `pos + width <= len <= u32::MAX` stays in `u32` only when `pos` and `width` are non-negative, EXCEPT in `prove_in_bounds` line 1180–1195 where `WrapAdd` `iv +% c` checks `iv <= len - (c + width)` WITHOUT checking `len <= u32::MAX - 0` vs `i32::MAX` for signed `iv: i32`!). More acutely: in `ForCounted` with an **`i32`** induction variable or any signed arithmetic (`i + 1` on `i32`), `len <= u32::MAX` no longer proves `i < s.len => i + 1 <= i32::MAX`, and `verify_t1.rs:273,446,485,650,666` + `domain_ops.rs:349` + `spec_audit.rs:68` all currently hardcode `i32::MAX` for `len_var`.
  2. In `ForCounted` (`verify_t1.rs:762`), `body_state.assign_increment(iv_v, 1)` assumes `iv` does not wrap; if `iv` is `i32` and `end == i32::MAX`, `iv++` in C (`emit.rs:1021` casts to `uint32_t`!) actually wraps or causes signed overflow UB if emitted as `int32_t`—and if `start` or `end` is `u32` up to `u32::MAX`, `l_iv = u32::MAX - 1; l_iv++` reaches `u32::MAX` cleanly, **except** if the loop body mutates `iv` or `end` is `> i32::MAX` while `len_var` was clamped to `i32::MAX` at one site (`reseed_var_type_bounds`) and `u32::MAX` at another.
- **Fix needed before Step 4.0 coding:** Pick **one** unambiguous invariant for `Slice`/`SlabView` `.len` across `verify_t1`, `domain_ops`, `spec_audit`, `emit.rs`, `ffi.rs`, and Lean `Semantics.lean`:
  - Recommended: `0 <= slice.len <= u32::MAX` everywhere (removing every `i32::MAX` slice assumption in `verify_t1`/`domain_ops`/`spec_audit`, keeping `<= i32::MAX` strictly for `Arena`/`Pool` which enforce it in `rt_h.rs`), AND explicitly enforce in Lean + `verify_t1` that `WrapAdd`/`WrapSub` promotion always checks `MIN_T <= expr <= MAX_T` against the *expression's own `ScalarTy`*, never implicitly via `slice.len <= i32::MAX`. (And verify `verify_t1.rs:1180–1195` `WrapAdd` bounds shortcut is deleted or routed through the unified `WrapPromote` check!)

---

#### 3. **Unresolved Contract-Checking Semantics for `inout`/`out` Params, Internal Calls, and `ensures:` in `CheckIr` + `verify_t1`**
- **Where:** RFC §1.1.1 bullet 2 ("Every internal `IrStmt::Call` / cross-module `__modcall_*` checks the callee's `requires:[args/params]` as a local call-site obligation..."), §1.3.2 ("Module-Level Soundness Theorem... local + imported `.lsri` contract signatures with explicit `inout`/return effects and `requires`/`ensures` contracts").
- **Three concrete gaps that will stall Step 4.0 and Step 4.2:**
  1. **Cross-module `.lsri` / `ImportedFnMeta` has no contracts yet, and AST expressions can't simply be substituted across modules if they reference `LocalId`s or module-local `RecordId`/`SumId`s:** Look at `crates/laser-ir/src/module_graph.rs:53-59` (`ExportedFn`) and `crates/laser-ir/src/ir.rs:529-536` (`ImportedFnMeta`) — neither carries `requires` or `ensures`, and `PureExpr::Local(LocalId, ..)` / `PureExpr::SliceLen { slice: LocalId }` are indexed by callee-local IDs. Step 4.0 needs a canonical **parameter-indexed contract representation** (e.g., `ParamRef(param_idx)` or remapping `callee.params[k] -> caller_arg[k]`) AND must handle non-local actual arguments (e.g., `callee(x + 1, s)` where `requires:` mentions `p.len` or `p <= 10` — and if `arg` contains checked arithmetic, `emit.rs` must evaluate call args ONCE into temps before checking `requires:` and passing to the callee so side-effects/checked ops aren't duplicated!).
  2. **Post-call `ensures:` assumption is omitted in Step 4.0 and underspecified for `inout`/`out` in Step 4.2:** Step 4.0 mentions checking callee `requires:` at call sites, and Step 4.2 mentions "post-call" cutpoints and `requires`/`ensures` contracts—but neither specifies:
     - What `requires:`/`ensures:` may refer to for `inout`/`out` parameters (`old(x)` vs post-state `x`? Note `Pilot` at `crates/laser-pilot/src/lib.rs:177` evaluates `ensures:` against *post-body* `env`, NOT pre-state!). If a callee takes `inout pos: u32` and has `ensures: pos <= buf.len`, that's post-state; if a function mutates an `in` `var` or `inout` param referenced in `ensures:`, `verify_t1` and Lean MUST agree with Pilot on whether `ensures:` reads post-state `env` (and forbids mutating `in` params or snapshots pre-state).
     - That `emit.rs` must emit call-site `requires:` guards **before** the call AND must run `on_err_drops` (or jump to `_laser_trap:`) if the call-site `requires:` guard traps! Otherwise a failed call-site `requires:` leaks live `Arena`/`Pool` locals in the caller.
  3. **Call-site `requires:` guards on `pub` / `@export_abi` functions:** RFC §1.1.1 says every `@export_abi` / `pub` entry point ALWAYS emits its runtime `requires:` entry guards, AND every internal call site checks `requires:`. That is sound (slightly redundant only when a `pub` fn is called internally and the call-site check is unproved, whereas if proved at the call site you'd still pay the callee's entry guard unless you keep internal entrypoints or accept the tiny guard cost on internal calls to `pub` fns). That trade-off is fine, **just state it explicitly** so Step 4.0 doesn't break `0 LASER_TRAP_*` / `certify: no_trap` on a `pub` helper called internally (because the `pub` callee still contains a `LASER_TRAP_CONTRACT` entry check — `certified_no_trap` must distinguish *entry precondition guard* from *internal body traps*, otherwise NO `pub` function with `requires:` can EVER be `certified_no_trap`!).
  - **Pause and note that last point — it is a direct self-contradiction in the RFC:**
    - §1.1.2 says: *"A function is `certified_no_trap` if and only if ZERO trap-capable IR nodes remain unchecked (including... unchecked call-site `requires:`, non-`no_trap` callees...)"*.
    - §1.1.1 says: *"Every `@export_abi` / `pub` entry point ALWAYS emits its runtime `requires:` entry guards."*
    - `examples/slab_scan.lsr:11-20` and `examples/http_head.lsr:20-24` are BOTH `pub fn` with BOTH `requires:` AND `certify: no_trap`!
    - So `certified_no_trap` MUST explicitly mean: *"assuming the function's own `requires:` holds on entry, ZERO trap-capable operations in its body (including internal calls' `requires:` and callees' bodies) can trap."* And callers of a `pub` fn with `requires:` still prove the callee's `requires:` at the call site to inherit `no_trap`! Pin this definition explicitly in §1.1.2 and §1.3.2.

---

#### 4. **Step 4.2 `FarkasCG` Certificate Rule Alone Cannot Replay Multi-Step Octagon Tightening or Unreachable (`Bottom`) Branches**
- **Where:** RFC §1.3.1 (`FarkasCG (mults : List (Nat × Nat)) (div : Nat)` checking `acc == div * goal.coeffs`, `Int.ediv rhs_sum div <= goal.rhs`).
- **Two concrete completeness traps in the certificate grammar:**
  1. **Unreachable (`Bottom`) cutpoints / contradictory branches (`0 <= -1`):** In `if` / `SwitchInt` / loop exit branches that are statically dead (e.g., `entails_cond` checks `neg.is_bottom()`, or an impossible `else` arm contains an unchecked access), the obligation isn't proving a specific `goal` inequality — it's proving `False` (i.e., `0 <= -1` from local hypotheses via `FarkasCG` with `goal.coeffs = []`, `goal.rhs = -1`, or a `Contradiction (cert : ProofCert)` constructor). Allowing `Contradiction` cleanly handles dead branches and `IsBottom` cutpoints; without it, any dead-branch check deletion or `Match`/`SwitchInt` exhaustiveness pruning stalls in Step 4.2/4.3.
  2. **Chained integer tightening (`S+` strengthening in `octagon.rs:189–205, 491–508`):** A single-division `FarkasCG` handles `2x <= 2k+1 => x <= k` in one step (`div = 2`), **but** `octagon.rs`'s strengthening step derives `x - y <= floor(2a/2) + floor(2b/2)` by dividing *two* separate unary bounds (`2x <= 2a+1` and `-2y <= 2b+1`) BEFORE adding them! In one `FarkasCG` step with `div = 2`, summing them gives `2x - 2y <= 2a + 2b + 2 => floor((2a+2b+2)/2) = a + b + 1`, which is **strictly weaker by 1** than `floor((2a+1)/2) + floor((2b+1)/2) = a + b`!
     - **Easy fix:** Add a `LetCut (cut : LinIneq) (proof : ProofCert) (rest : ProofCert)` (or sequential list of derived cuts `steps : List (LinIneq × ProofCert)`) to `ProofCert` right in Step 4.2! That is ~15 lines of Lean, stays completely kernel-reducible, and makes `ProofCert` **complete for arbitrary Chvátal–Gomory rank** (every `octagon.rs` tight-closure & strengthening derivation replays cleanly!).

---

### Summary & Verdict

The overall architecture, staging (`4.0 -> 4.1 ibex3 -> 4.2 narrow vertical slice -> 4.3 expansion`), and TCB story are now genuinely solid and aligned with the codebase. None of the four findings above invalidate the direction — all four are localized, high-impact soundness/spec gaps that take small targeted edits to the RFC before starting Step 4.0 and Step 4.2:

1. Fix C11 `(uint32_t)(idx)` truncation in bounds guards and `ForCounted` lowering (TCB hole on 64-bit/signed indices).
2. Commit to one uniform `slice.len <= u32::MAX` invariant (removing `i32::MAX` slice seeding and fixing `WrapAdd` bounds shortcuts to check `ScalarTy` bounds explicitly).
3. Pin the exact semantics of `certified_no_trap` on `pub` functions with `requires:`, parameter-indexed `.lsri` contracts + single-eval call-site guards + `on_err_drops` on guard trap, and post-state `ensures:` semantics for `inout`/`out`.
4. Add `Contradiction` and sequential `LetCut` (chained CG cuts) to `ProofCert` in Step 4.2 so dead branches and `octagon.rs` strengthening replay cleanly.

**Verdict:** `Ready with minor fixes`
**Confidence:** `88`
