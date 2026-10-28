# LLP 0010 faster than Rust on CPUs and GPUs — xAI panel review

**Reviewer family:** xAI
**Provider / runtime:** Grok CLI; grok -p -m grok-4.7 --reasoning-effort xhigh --sandbox read-only --no-subagents --no-plan
**Reported model:** grok-4.7
**Date:** 2026-10-27 (Pacific); started 2026-10-28T02:24:19Z, finished 2026-10-28T02:27:30Z
**Redacted:** no; final response preserved in full
**Method:** cli-runner; mutually blind; one pass on the frozen packet; no tools (the packet's first line forbids them); repository at 9f253a7ff94f27ed394928df701f6ae00cba17d4 plus the uncommitted draft
**Input SHA-256:** `cb663d9d45bdfdf3a3a00c6b8f4a2651436c5a5da00ac1c6b1d1230cd17ce282`
**Response SHA-256:** `f12610a296e69a9d05bebd97b506a1efd7d37a4118d1bbec2e517ee4e66ca611`

[observed] Independent review of the [frozen packet](0010-faster-than-rust-cpu-and-gpu.panel-input.md): LLP 0010 as drafted on 2026-10-27. The seat did not see the other responses. The response below is unabridged and advisory; it ratifies nothing.

---

The ratchet answers the proof question cleanly at the source level, and it does not survive contact with the speed and GPU claims as written. Five fundamental problems follow.

### 1. One serial meaning cannot be shared with the GPU

Section 5.3 says a kernel has one meaning, the serial run, and that CPU versus GPU is only a strategy. Section 1.2 and LLP 0001.013 already record the counterexample: on the M5 and on Studio B, both GPUs flushed a subnormal sum to zero under safe-math settings. Pilot on the CPU will not. For the SVG filter pipeline, the flagship GPU program, that is ordinary float arithmetic, not a corner case.

So “parallel equals serial”, differential testing against Pilot, and “strategy never changes meaning” are false for the default numeric domain. Declaring a reduction tree does not fix flush-to-zero, fused multiply-add, or reciprocal approximations. The generic theorem can still be true over exact interleavings of a race-free source program and still fail after Metal or `ptxas`.

Make the numeric contract part of the meaning. Give Pilot an implementation of each contract, including device flush-to-zero. Keep “where it runs does not change meaning” only inside one contract. The default for GPU-eligible code should be the contract both executors actually implement.

### 2. The admitted certification tax is at least as large as the only measured win

The unproved register-state plus layout image is 0.95× arm (c), and arm (c) is the stand-in for idiomatic Rust. That is about a 5% win on one lexer image. Section 4.5 then says certified code will trail uncertified code by 5–20% on the kernels you tune hardest. Stack those and the certified image lands at roughly 1.00–1.19× idiomatic Rust. Provable-by-default gives back the entire claim.

The same data says where the tension actually sits. Source proofs that delete checks are not what produced the win: the proved images are still 2.5–2.8× behind arm (c). The win is unproved layout and register state. Those are image changes, which is the expensive kind.

T1 can be the default now, and it is compatible with speed. T2 should be an optional slower mode with a published gap, not a ratchet that is assumed to reach the fast image. Do not treat “fraction of instructions certified” as progress toward the speed goal.

### 3. A general CPU backend is the wrong commitment, and it contradicts the GPU trust cut

The GPU half of this RFC permanently trusts the vendor compiler, because the ISA and the driver are closed and because that is where the work is supposed to move. The CPU half refuses the analogous cut so that T2 can reach instruction words. That spends the scarce effort on the side the RFC says matters less, and it reopens “a general-purpose compiler backend of our own”, which NOT-DOING exists to prevent.

The 5% lexer result is real and is not a reason to own codegen for JSON, hash tables, sort, and decompressors. Those are the programs where LLVM’s vectorizer, scheduler, and inliner are the product. A fragment backend that wins on a closed-world lexer can still lose the suite for years, and goal 3 (fast compilation) gets worse the whole time. Phase 1 also ships those passes uncertified, so the project pays the backend cost before it has the proof benefit that justified it.

Certify Laser-to-Laser passes, emit C or LLVM with the facts Rust cannot state (no aliasing, proved bounds, closed world), and trust clang the way section 5.4 trusts Metal. Keep the existing Arm64 lowering as the verification vehicle for fragment kernels where its instruction counts already beat clang. Reopen a general backend only after a second program, not the lexer, still loses to that path.

### 4. The suite measures the wrong race, on programs the fragment may not contain

“Faster than Rust” is defined as a geometric mean against idiomatic safe Rust. The UTF-8 table already shows why that headline is hollow: `std::str::from_utf8` is 4–5× behind simdutf, and the proved validator is at simdutf parity. Phase 1’s stop line uses the idiomatic comparison, so the campaign can succeed while losing to the crates users actually run.

The suite also misses the goal that justifies the language. Exact’s lexer and one SVG filter are represented. Snapback4 and Exposé are absent. An OS and a second product are full of code the fragment rejects: heap, recursion, dynamic dispatch, unbounded loops, a memory model. Section 3’s “narrowness is what beats Rust” argument applies only where the hardware already imposes that narrowness. JSON, a hash table, and a decompressor are in the suite precisely because they strain it. If they cannot be written in the fragment, phase 1’s passes never touch them, and the mean is taken over the programs that were easy.

Build the bar from one hot path in each of exact2, snapback4, and Exposé, plus the SVG pipeline. Score each against the best crate and, where one exists, the hand-tuned arm. Mark each path in-fragment or not. Paths outside the fragment do not go in the mean that can declare victory, and they do not get to expand the fragment for free.

### 5. The mechanism that produced the speed is the one the plan retires

Section 3 credits per-kernel agent search, checked against a frozen IR, as a reason the language can beat Rust. Section 4.5 then says one-off tricks need one-off proofs unless they become certified passes. Section 7 cancels the lexer-specific campaigns and moves the effort into general passes. The 0.95× image is `tables-scavenge` plus profile-guided layout, which is a campaign result on one program. Nothing shown says that result survives being generalized, or that a certificate for block permutation and a register map can express it.

Agent-hours per hot loop also do not extend to Exposé. They scale with headcount and kernels, not with the compiler.

Keep campaign wins as labeled uncertified specializations, outside the language claim. Promote a transform into a general pass only after it fires on two programs. Fund phase 3’s checker only for those passes. Until then, “faster than Rust” is a property of a search budget, not of Laser.

### Decisions in §9

1. **Goal order: no.** Do not make the §2 geomean against idiomatic Rust the leading goal, and do not reorder goals 2 and 5 that way. Lead with T1 speed on product hot paths against the best Rust arm. T2 stays optional. Confidence **0.74**.

2. **Backend: LLVM/clang as the CPU code generator**, with certified Laser passes in front of it. Not the recommended general own backend. A fragment lowering may remain where it already beats clang. Confidence **0.62**.

3. **First GPU target: Metal.** The products, the fleet, and LLP 0001.013’s evidence are Apple Silicon. Confidence **0.84**.

4. **Budget: stop the lexer-specific route (b) layers.** Put that effort into general passes that have already won uncertified (phase 1). Do not start checker C (phase 3) until such a pass exists on more than the lexer. Confidence **0.70**.

5. **Scope fence: move “GPU compiler” off NOT-DOING only for bulk operations and tile kernels emitted as MSL.** Leave “a general-purpose compiler backend of our own” on the list. Confidence **0.72**.
