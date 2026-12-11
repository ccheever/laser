# Panel Review — LLP 0017 / LLP 0017.000 (Pass 1): Neon (Independent Blind `self` Subagent)

- **Family:** Google DeepMind (Neon / Antigravity `self` subagent, `conversation://869fa360-b842-4ac5-82d0-9ef3071e1473`)
- **Provider / Runtime:** Fresh blind `self` subagent (zero shared conversation context, single `read_file` of frozen Pass 1 input only)
- **Date:** 2026-12-11
- **Redacted:** No
- **Method:** Independent blind Pass 1 panel review over frozen [panel-input](0017-phase-35-reassessment-and-rfc.pass1.panel-input.md); zero visibility into author session, codebase, or other panel seats.

---

# Blind Panel Review (Pass 1) — LLP 0017 & LLP 0017.000

Overall assessment: LLP 0017's empirical discipline (keeping Copy-and-Patch, `machine`/`yield`, `Own[ByteBuf]`, and `ibex3` patches deferred based on measured numbers) and the instinct to fix `inout`, add sub-slicing, split near-cap compiler files, and run blind agent usability checks before locking `TypedIR` for Phase 4 are well-grounded. However, LLP 0017.000 contains **five fundamental design, soundness, and methodology issues** that should be resolved before implementation.

---

## Fundamental Issues (Most Serious First)

### 1. Broken Soundness Assumptions in Decisions 1 & 2 (`FixedArray.as_slice` Stack Escape, `out`/`inout` Ownership Conflation, and Premature C11 `restrict`)
- **The issue:**
  1. **Law 3 does NOT guarantee stack-lifetime safety for `FixedArray.as_slice()` / `.as_mut_slice()`.** Decision 2 claims that because `Slice`/`MutSlice` cannot be returned from a function or stored in `Record`/`Sum`/`Arena`/`Pool`, a derived view can never outlive a stack-allocated `FixedArray`. That assumption is false: assigning `tmp.as_slice()` from an inner block (or loop body) into a `Slice` local declared in an *outer* block produces a dangling stack pointer without ever violating Law 3. Similarly, rebinding a `Slice` across `if`/`else` branches breaks single-root Law-1 lock tracking, and locking only a field path (`rec.buf`) instead of the entire root local (`rec`) still permits `rec = other` or `f(in s, inout rec)` to clobber/alias a live view.
  2. **Conflating `inout` and `out` under one `MutPtr` (`T *`) rule leaves ownership, initialization, and trap-unwind semantics unsound.** `inout` is initialized on entry and stays valid on exit (the callee must never emit `DropLocal` or `move` out of an `inout` `AffineRaii` like `Arena`/`Pool`). `out` is uninitialized on entry: if a caller passes an already-initialized `AffineRaii`, `T *` leaks it; if a callee traps mid-function before definitely initializing `out` (or after partial initialization of a `Record`/`Sum`), caller unwind `DropLocal` touches uninitialized memory or an invalid discriminant.
  3. **Emitting C11 `restrict` on `MutPtr` is an unforced UB hazard.** `MutSlice` is passed by value as `{ ptr, len }` while `MutPtr` is `T *`; any Law-1 aliasing gap (across sub-paths, `FixedArray` views, or C callers) turns into silent Clang `-O3` miscompilation UB that ASan/UBSan will not catch.
- **Why it is fundamental:** Phase 3.5 exists specifically to close compiler soundness holes before freezing `TypedIR` for Phase 4 verification. Introducing a dangling-stack-pointer hole, `AffineRaii` `out`-parameter UB, and silent `restrict` UB would create harder-to-detect miscompilations than the `inout` pass-by-value bug being fixed.
- **What to do instead:**
  - Make derived `Slice`/`MutSlice` bindings **strictly non-rebindable (`let`-only) or `with`-scoped** (or enforce lexical scope-depth domination `depth(dst) >= depth(root)` plus single-root immutability) so a view can never outlive an inner `FixedArray` or merge multiple roots across control flow.
  - Enforce **whole-root-local locking** in Law 1 (`rec.buf.as_slice()` locks root local `rec`, not just field `rec.buf`).
  - **Separate `out` from `inout`:** forbid `out` on `AffineRaii` (return `Arena`/`Pool` by value/`move`), require definite assignment on all non-trap paths for `out` (with trap-safe caller cleanup / no `DropLocal` on uninitialized `out`), and explicitly forbid `DropLocal`/consume on `inout` parameters inside callees.
  - **Omit C11 `restrict` completely** in Phase 3.5. Target B already clears `> 200k req/s` without it, and keeping Core-C free of `restrict` UB also makes Phase 4 Edge 3 validation cleaner.

### 2. Decision 3 (`extern fn` + Moving `router_worker_drive_rx` into Beam) Inverts the Sans-IO/DST Architecture, Breaks Pilot 3-Arm Parity, and Erodes `certify:` Honesty
- **The issue:** Decision 3 introduces unprefixed C `extern fn` declarations (taking raw `u64`-smuggled pointers like `in vm: u64` as well as `MutPtr`/`LaserMutSlice*`), lets an `extern fn` self-declare trusted facets so callers can still claim `certify: no_trap` / `no_alloc`, makes Pilot fail with `PilotTrap::Unsupported("extern fn ...")`, and uses this to move Target B's orchestration loop (`router_worker_drive_rx`) into Beam (`router_core.lsr`) linked via `laser build --link`.
- **Why it is fundamental:**
  1. **Wrong boundary — destroys Pilot testability and clean DST injection.** Target B's `platform.h` was 274 LOC largely because Crack 2 (`Slice.sub`) forced an artificial `ACT_ACQUIRE_SLOT` bounce-back to C. Once `Slice.sub` lands, a pure Beam state machine can process RX→HTTP→HMAC→JSON→rate-limit in one pass and return explicit host actions to a tiny Roc-style host driver (`platform_os.c` / `platform_sim.c`). Pulling the driver loop into Beam via link-time ambient C `extern fn`s **throws away 3-arm Pilot parity** for `router_core.lsr` and forces OS-vs-DST switching through global C symbol collisions instead of pure data boundaries.
  2. **Undermines `certify:` and expands Edge 5 (FFI TCB) right before Phase 4.** Allowing functions that call arbitrary C (including passing `MutPtr`/`MutSlice`, where C can violate memory safety, Law 1, or `Sum` tags) to still carry `certify: no_trap`/`no_alloc` via self-asserted "extern assumptions" breaks local honesty of the signature—anyone reading `certify:` must now also audit a separate side report. Smuggling host pointers as `u64` similarly bypasses type safety at the FFI boundary.
- **What to do instead:**
  - **Decouple Decision 3:** Land **multi-module `laser check`/`laser test` + `--std-dir`** in Phase 3.5 (clear compiler hygiene win), and **defer `extern fn`, `pub fn main()`, and `laser build --link`** out of Phase 3.5. Keep the Roc-style platform driver architecture for Target B, letting `Slice.sub` + `FixedArray.as_mut_slice` shrink `platform.h` naturally while keeping 100% of Beam pure, deterministic, and 3-arm Pilot-tested.
  - When `extern fn` is eventually introduced, put it behind an **explicit viral `ffi` facet** that cannot be erased into pure `certify: no_trap`/`no_alloc` (keep certified kernels pure and push FFI to an uncertified shell), use typed opaque host handles rather than `u64`, and require explicit `raw`/`unsafe` for mutable C pointer/slice crossings.

### 3. Decision 6's Bespoke Per-Block Core-C Symbolic Lift-Back Validator Is the Wrong Tool for Edge 3's Real Bug Class and Risks a Correlated-TCB Sinkhole
- **The issue:** Based on two real `emit.rs` miscompilations (`u64` wrap truncation and `inout` pass-by-value), Decision 6 promotes a custom per-block symbolic lift-back validator over `emit.rs`'s Core-C output (initially covering 3 kernels) to co-equal Priority 1 in Phase 4 alongside Edge 2's Lean-checked Farkas/Octagon witness checker.
- **Why it is fundamental:**
  1. **Granularity mismatch with the observed bugs:** `inout` pass-by-value is an *interprocedural* ABI / calling-convention / mutation-propagation bug. A per-block symbolic lifter over function bodies misses cross-function ABI mismatches, `.lsri` interface mismatches, and C11 UB (`restrict`, uninitialized `out`, strict aliasing) unless it formalizes C11's full interprocedural memory and ABI semantics.
  2. **Correlated-TCB & engineering trap:** Hand-writing a bespoke Core-C symbolic lifter in Rust without mechanized C11 semantics duplicates the author's own mental model of C11 (risking correlated bugs), still leaves Clang `-O3` in the TCB, and consumes major effort to cover only 3 hand-picked kernels while leaving the rest of the compiler unvalidated.
  3. **Misdiagnosed root cause of why the 2 bugs escaped:** Both bugs were immediate, deterministic execution mismatches that 3-arm parity caught the moment a real program exercised them—they escaped only because `laserc` lacked a systematic `TypedIR` op × width × `ParamMode` 3-arm parity matrix and a structured differential fuzzer.
- **What to do instead:** Split Edge 3 into two disciplined tracks:
  - **Immediate, whole-compiler defect elimination (Phase 3.5 / early Phase 4):** Build a **systematic `TypedIR` op × type-width × `ParamMode` 3-arm parity matrix + structured Beam/IR differential fuzzer** (comparing Pilot vs. Clang `-O0` vs. `-O3` vs. ASan/UBSan/MSan across single- and multi-module calls) plus an automated C header / `.lsri` ABI consistency checker. This would have caught 100% of observed Edge 3 bugs on day 1 and covers the entire language.
  - **Honest formal Edge 3 TCB reduction (Phase 4):** Do not hand-roll C11 semantics in a custom Rust lifter. Either verify emitted Core-C via an **established C formal tool** (e.g., CBMC or CompCert C) or lower/validate at **LLVM IR** (compare `TypedIR` against `-O0` LLVM IR + run **Alive2** for `-O0 → -O3`), while keeping Edge 2's small, self-contained Lean-verified Octagon/Farkas witness checker as the crisp formal TCB deliverable.

### 4. Decision 5's Blind Agent Bakeoff Protocol Has Load-Bearing Experimental Confounds That Invalidate a Laser-vs-Rust Goal #1 Claim
- **The issue:** Gate 3.5d proposes running one blind subagent per arm on two tasks (`TLV + CRC-32/HMAC-SHA256` with `no_alloc`, `bounds_eliminated`, `no_trap`; and a `Pool` rate-limiter) comparing Laser (given a freshly written 2-page reference card + newly extracted `std/sha256`) against Rust.
- **Why it is fundamental:** Four severe confounds make the Laser-vs-Rust comparison uninterpretable:
  1. **Asymmetric specification:** Requiring Laser to satisfy static `bounds_eliminated` / `no_trap` Octagon certification while Rust only passes black-box functional tests (where Rust may bounds-check or panic) measures two different problems.
  2. **Asymmetric stdlib:** Giving Laser pre-built `std/sha256.lsr` for Task 1 while Rust either implements SHA-256 from scratch or pulls external crates via Cargo confounds both repair turns and compile time.
  3. **Card-authoring bias vs. pretraining asymmetry:** Frontier models have massive Rust pretraining and zero Beam pretraining; simultaneously, a 2-page Beam reference card written by the benchmark authors right after designing Tasks 1–2 risks unconsciously teaching to the test.
  4. **`N=1` per arm on one model family** is dominated by run-to-run stochastic variance and cannot support quantitative claims about Goal #1.
- **What to do instead:** Separate the two objectives cleanly:
  - **For Phase 3.5's actual pre-freeze goal (catching diagnostic/ergonomic/verifier friction):** Run a **multi-trial Laser-only blind usability study** (`3–5` fresh runs across `>= 2` model families) using a **frozen, task-agnostic Beam quickstart** written *before* selecting the tasks, logging every `>= 2`-turn friction point and fixing `laserc` before Phase 4.
  - **If running a Laser-vs-Rust Goal #1 benchmark:** Remove library asymmetry (e.g., pure TLV + CRC-32 with no HMAC, or provide equivalent local SHA-256 source to both sides), enforce **equivalent acceptance bars** (either functional+perf only, or Rust zero-panic static/disassembly checks matching `certify:`), freeze docs before task creation, and run `>= 3` trials per arm across `>= 2` model families.

### 5. Decision 4 Prematurely Promotes App-Specific `http1` and `json` Parsers Into `std/` After One Consumer (Violating the Rule of Three & Mis-Ordering Gate 3.5d)
- **The issue:** Gate 3.5b extracts four modules (`std/sha256`, `std/fmt_bytes`, `std/http1`, `std/json`) from Target B into `std/` and Gate 3.5c refactors Target B onto them *before* Gate 3.5d runs blind agent authoring trials.
- **Why it is fundamental:** LLP 0017 §1 rightly applies the Rule of Three (`>= 3` independent real apps) to keep `machine`/`yield` deferred, yet Decision 4 promotes narrowly scoped, webhook-shaped Target B parsers (`http1` Keep-Alive subset; `json` scanner with string/`i32` extractors) into `std/` after a **single** application. Prematurely blessing app-specific parsers into `std/` ossifies bespoke APIs before `exact3`, `snapback6`, or `Exposé` test their generality, adds avoidable critical-path work before Phase 4, and happens *before* blind agents expose what idioms and library ergonomics Beam actually needs.
- **What to do instead:** Extract only the two genuinely universal, spec-complete primitives into `std/` in Phase 3.5: **`std/sha256.lsr`** and **`std/fmt_bytes.lsr`**. Keep `http1.lsr` and `json.lsr` as local/shared modules (e.g., under Target B or a non-blessed `contrib/`/`examples/` area) until a 2nd–3rd real app validates a general interface.

---

## Directional Choices & Confidences (§1 / §3)

1. **Decision 1 (§1.1 / Q1 — Sound `inout`/`out` `MutPtr` ABI & `restrict`):**
   - **Choice:** Adopt `ParamPassing` (`MutPtr`/`ConstPtr`/`ByVal`) for `inout`, **separate `out` from `inout`** (forbid `out` on `AffineRaii`, require definite assignment and trap-safe drop semantics, and forbid `DropLocal`/move on `inout` params inside callees), and **do NOT emit C11 `restrict`** in Phase 3.5.
   - **Confidence:** **88**

2. **Decision 2 (§1.2 / Q2 — `Slice.sub` & `FixedArray.as_slice` / `.as_mut_slice`):**
   - **Choice:** Implement both `Slice.sub`/`sub_mut` and `FixedArray.as_slice`/`as_mut_slice`, **strengthened beyond Law 3**: forbid rebinding / outer-block capture of derived views (single-assignment / `with`-scoped / scope-depth-checked) and enforce **whole-root-local locking** in Law 1 (`rec.buf` locks `rec`).
   - **Confidence:** **92**

3. **Decision 3 (§1.3 / Q3 — `extern fn`, multi-module `check`/`test`, `laser build --link`, & Target B `router_worker_drive_rx`):**
   - **Choice:** Ship **multi-module `laser check`/`laser test` + `--std-dir`** in Phase 3.5, but **defer `extern fn` + `pub fn main()` + `laser build --link`** and **keep the Roc-style platform driver** (`platform_os.c` / `platform_sim.c` driving pure, Pilot-tested Beam, shrunk by `Slice.sub`). When `extern fn` is eventually added, gate it behind an explicit viral `ffi` facet (never silently erased into pure `certify:`), forbid `u64`-smuggled pointers, and guard mutable C pointer crossings.
   - **Confidence:** **84**

4. **Decision 4 (§1.4 / Q4a — Compiler splits & `std/` extraction):**
   - **Choice:** Execute all three **compiler file splits** (`laws.rs`, `emit.rs`, `elaborate.rs`) immediately; narrow `std/` extraction to **`std/sha256.lsr` and `std/fmt_bytes.lsr` only**, keeping `http1` and `json` outside `std/` until ≥ 2–3 apps validate their APIs.
   - **Confidence:** **85**

5. **Decision 5 (§1.5 / Q4b — Blind frontier-agent authoring bakeoff):**
   - **Choice:** Run a **multi-trial (`3–5` runs, `>= 2` model families) blind Laser-only usability/diagnostic study** with a pre-frozen, task-agnostic Beam reference to drive pre-Phase-4 fixes; only run/report a Laser-vs-Rust head-to-head if specs (including panic/trap bar), library availability (no asymmetric `std/sha256`), and trial counts (`>= 3` per arm across `>= 2` families) are strictly matched.
   - **Confidence:** **87**

6. **Decision 6 (§1.6 / Q5 — Phase 4 re-sequencing & Edge 3 strategy):**
   - **Choice:** **Do NOT build a bespoke per-block Core-C symbolic lift-back validator.** Keep Edge 2 (Lean-checked Tier-1 Octagon/Farkas witness checker) as the crisp formal Phase 4 deliverable, pair it immediately with **systematic `TypedIR` op × type × `ParamMode` 3-arm parity matrices + structured differential fuzzing** (Pilot vs. `-O0` vs. `-O3` vs. ASan/UBSan/MSan) + ABI/header consistency checking for Edge 3, and use an **established formal C/LLVM verifier** (CBMC/CompCert or LLVM IR + Alive2) if/when pursuing formal Edge 3 TCB closure. Keep Tier-2 `forall` SMT deferred.
   - **Confidence:** **86**
