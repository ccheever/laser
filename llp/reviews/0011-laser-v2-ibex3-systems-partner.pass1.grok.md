# LLP 0011 Laser v2 (Pass 1) — xAI panel review

**Reviewer family:** xAI
**Provider / runtime:** Grok CLI; `grok -p ... -m grok-4.7 --reasoning-effort xhigh --deny "*" --no-subagents --no-plan`
**Reported model:** grok-4.7
**Date:** 2026-12-11 (UTC); started 2026-12-11T07:08:01Z, finished 2026-12-11T07:13:57Z
**Redacted:** no; final response preserved in full
**Method:** cli-runner; mutually blind; Pass 1 on the frozen packet; all tools denied (`--deny "*"`, `--no-subagents`, `--no-plan`; Linux host lacked `bwrap` for `--sandbox`)
**Input SHA-256:** `d7500d773b9822d5be4c15c94488590da729d2b1c7ea6e1c0a6ad6669ea1cdba`
**Response SHA-256:** `062f54f8de60c6e104a38b60e07567d75302f9a0c0e5f6b755a89911553d2b65`

[observed] Independent review of the [frozen Pass 1 packet](0011-laser-v2-ibex3-systems-partner.pass1.panel-input.md): LLP 0011 as drafted on 2026-12-11 before revision. The seat did not see the other responses. The response below is unabridged and advisory; it ratifies nothing.

---

The three-tier split is the right restart after v0. As written, three load-bearing claims do not hold, and two simpler restrictions are required before this covers Targets A and B.

### 1. Tier-1 check-deletion does not extend to the code that justifies the language

The speed story and the “cheaply verifiable systems language” story are extrapolated from `.ibx.ts`: no allocation, no indirect calls, no heap aliasing, no I/O, 45 straight kernels. In this RFC the new work — generational pools, effectful I/O, and the bytecode dispatcher — sits outside that fragment. `Ptr32`, `musttail`, and `preserve_none` are reached through `effect raw`. The exit bar (“100% of safe loops have zero interior checks”) can be met while every new systems feature stays unchecked.

That breaks the thesis. The hot dispatcher is then trusted C with a frontend, which is the `dispatch.c` split already in tree, and Target B is safe only by generation checks and bounds checks that Tier-1 does not delete. DBM/octagon facts (`±x ± y ≤ c`) discharge `count <= i` and `outIds.len >= slab.len`. They do not discharge handle chasing, UTF-8/HTTP state, or data-dependent indices.

Keep Tier-1 exactly as wide as flat numeric and slab kernels. Make cage load/store, fuel checkpoints, and tail calls ordinary TypedIR operations whose bounds are cage-limit facts, and reserve `raw` for asm and foreign C. State Target B safety as linear resources plus generation checks. Promise check-deletion only where the index arithmetic is affine.

### 2. A suspending frame that captures a view is a borrow checker

Tier-1 views are sound because they die with the call frame. `yield` and async `io` lower to state machines that outlive that frame. The RFC never says what those frames may capture. Target B is a keep-alive parser: the obvious program holds an `in` view of the receive buffer across “need more bytes.”

If that view is legal, the compiler must track which borrows outlive a suspend point. That solver is the lifetime graph this design drops. If the view is illegal but not a Tier-0 error, the first router will grow the solver under schedule pressure, or it will be unsound.

Make it a Tier-0 error: a suspended frame contains values, handles, cursors, and owned or arena buffers. Specify the router as sans-IO. The parser returns `NeedMore` plus a cursor in one turn; the connection state machine owns the buffer. Fuel strip-mining stays inside one frame and is a different mechanism.

### 3. A nursery slice and a cage pointer are not the same value

`Ptr32<T, Cage>` is `cage_base + offset32`. The seam chapter also says Laser strings and bytes passed into a turn become zero-copy ASCII slices in the nursery, copied only on promotion. Stack, arena, and mmap storage outside the cage has no `offset32`. Treating those bytes as nursery pointers is a use-after-free waiting for `Drop` or the next GC promotion, and it breaks the compressed-pointer invariant that makes `ibex3` small.

Target A’s “zero-glue sharing” needs an explicit placement rule. Bytes the VM will load through `Ptr32` are allocated in a `HostArena` that already lives inside the cage reservation, pinned for the turn, and copied if the value is promoted into a movable GC object. `SharedBytes` and slabs cross as frozen handles or external descriptors. Arbitrary Laser memory does not become a cage offset.

### 4. Writing `[[clang::musttail]]` is not a tail call

Target A exists because Rust cannot guarantee `musttail` plus `preserve_none`, so `ibex3` keeps `dispatch.c`. The RFC moves that into generated C11 and treats the attribute as the guarantee. Clang accepts `musttail` only when the call is still a tail call after its own rules: matching signature, no cleanup, no spill sequence it refuses. Generated helpers routinely fail those rules. The TypedIR proof stays green, and the failure shows up as a Clang error or, worse, as a normal call that grows the stack. `restrict` from view disjointness is the same class of bug: it is UB in C, ASan does not catch it, and the Pilot oracle does not notice a tail call that became an ordinary call. The Lean witness checker, as specified, removes the analyzer and Z3 from the TCB and leaves this emitter in it.

Keep the measured C11 path for flat Tier-1 kernels. For dispatch, pin a Clang and fail the build by inspecting the object code for a real tail call and `preserve_none`. Prove the tiny runtime header (unsigned helpers, `memcpy` aliasing) separately. The Target A bar is the object code, not the attribute in the generated source.

### 5. Effect rows duplicate the parameters the signatures already list

Modes, linear values, and an explicit allocator or capability already say what a function may do. Algebraic effects say it again, then add handler resolution and row polymorphism. Multi-shot continuations are correctly excluded. What remains still has to be monomorphized, specified for the prover, and kept sound against views. Every signature already writes the effect list, so the usual benefit of effects — context that is not threaded — is mostly gone. The cost lands on Target B, which is the first program that needs `io(net)` and suspend together. Effect inference on higher-order helpers is the plausible path back to a global solver.

Represent `io`, `alloc`, and `clock` as capability parameters, monomorphized at `main`, so a deterministic simulator is a second build of the same program. Represent `fail` as a sum return. Represent suspend as the state-machine type in issue 2. Keep `fuel` as a builtin checkpoint. Phase 1 then stays parser, TypedIR, Tier-0/1, Pilot, C11, and Sunfish, which is what Target A actually uses.

---

### Directional calls

**1. Three tiers plus effects, without a borrow checker or C UB. Qualified yes, confidence 64.**

The tiers can carry both targets: Target A on flat kernels plus verified cage operations, Target B on arenas, `Handle<T>`, and linear sockets, provided views die at suspend and cage storage is distinct from general Laser memory. Confidence in that memory model, once those two rules are language rules, is about 75. Confidence that §2.2’s effect calculus stays free of a solver, and that `raw` plus unchecked C `restrict` stays out of the hot path, is about 40. The combined design as drafted sits at 64.

**2. Syntax ceiling. Beam’s constraints, confidence 76.**

The durable set is a spec header separated from `body`, `[T]` for type arguments, required names on multi-argument calls, braces, explicit `return` / `fail`, and parentheses when operators from different precedence classes mix. That serves agents, `--spec-lock`, and an LL(1) compiler independent of current training weights. Indentation-significant Slate is a permanent line-patch hazard. Rust-Subset and TS-Systems keep punctuation overload and a false familiarity (`&mut`, `?`, `===`, angle brackets). TS-Systems also stops being TypeScript once payload enums, `Move`, and effects exist, so the continuity with `ibex3` app code does not survive the features Target B needs. A later synthesis should keep the Beam constraints. A shorter signature line still meets them. Run the four-arm trial, and let Axis 2 decide, as the RFC already says.

**3. C11/Clang, Sunfish, and Pilot. Dev loop and disk yes, confidence 72. Release speed and the “faster than Rust” package, confidence 50.**

Check and verify never call Clang, so the sub-10 ms / sub-20 ms budgets are the believable ones. Pilot as a checked oracle is what makes a C backend acceptable. One machine-wide content-addressed `.o` cache, compact `.lsri` interfaces, and a bounded LRU are the right answer to per-worktree `target/`, and they can land the Target A cache bar on a small slice. Release builds are a different system: `-flto=thin` puts LLVM bitcode back in the cache, and monomorphized `[T]` plus Clang is where the time goes. Rust release builds are slow for those reasons; the missing lifetime solver is a small term. “At least Rust `-O3`” is plausible on the seam and on dispatch where check deletion or a real `musttail` shows up in the object code, and it is a tie elsewhere because both compilers finish in LLVM. The RFC’s escape hatch — a direct dev backend if Clang misses the incremental budget — should also fire when tail calls cannot be confirmed in the binary.
