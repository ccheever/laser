# LLP 0010 faster than Rust on CPUs and GPUs — xAI panel review, pass 2

**Reviewer family:** xAI
**Provider / runtime:** Grok CLI; grok -p -m grok-4.7 --reasoning-effort xhigh --sandbox read-only --no-subagents --no-plan
**Reported model:** grok-4.7
**Date:** 2026-10-27 (Pacific); started 2026-10-28T02:35:31Z, finished 2026-10-28T02:40:47Z
**Redacted:** no; final response preserved in full
**Method:** cli-runner; mutually blind; second and final pass on the frozen packet; no tools (the packet's first line forbids them); repository at 9f253a7ff94f27ed394928df701f6ae00cba17d4 plus the uncommitted revision
**Input SHA-256:** `355a926c3e09d60aff822f5b9581ca10f000bab5edecb04728f14a7bf7baba70`
**Response SHA-256:** `67e0191044b7a03281723b8900285f881ec535932f3320be4236eab15b54c47c`

[observed] Independent review of the [pass-2 packet](0010-faster-than-rust-cpu-and-gpu.pass2.panel-input.md): LLP 0010 as revised after pass 1. The seat did not see the other pass-2 responses; the revision's §11 summarized pass 1. The response below is unabridged and advisory; it ratifies nothing.

---

The revision is not sound yet. Refusing a private CPU backend, scoring the strongest Rust, and narrowing GPUs to Metal bulk operations are the right corrections. Four load-bearing problems remain.

### 1. Schedule search is the rejected backend, with no stop rule

The ratchet says agents search parameters of certified passes, and the gap to clang closes because anything the schedule language cannot express is residue, which is closed by extending the language. The lexer movement that matters came from register state and block layout. A schedule language that can express those is an instruction-selection and allocation backend with a proof bill on every new pass. A language that cannot express them leaves the fast image in the residue for good. Phase 3 stops T2-as-default when certificates are expensive. Nothing stops the language from growing. The two kernels named for that experiment, the lexer and UTF-8, are both bounded byte-stream classifiers, so a cheap result would not price JSON, a decompressor, or an OS path.

Certify nothing until the same uncertified pass has won on two kernels of different shape. Keep the Arm64 lowering at the fragment it already validates. Leave performance outside that fragment to clang. Treat phase 3 as a price measurement of a fixed pass set.

### 2. The numeric contract is not what the GPU executes

§5.3 puts the numeric contract inside the kernel's meaning, has Pilot implement device flush-to-zero, and says that inside one contract the execution site does not change the result. The measurement cited in the same RFC is that both GPUs flushed a subnormal sum to zero under safe math settings. That is the device leaving the mode it was asked for. Teaching Pilot to flush reproduces one observed departure. It does not bind the closed vendor compiler, which §5.4 already marks trusted, and which can contract, reassociate, or flush differently as fusion and occupancy change. §5.7 then ranks schedules by Pilot's arithmetic. Bounds, injective writes, and barrier structure still mean something. Floating-point results do not survive to the image that runs.

Prove those structural facts at source. Put floating-point results in the trusted base, next to the lowerer and the vendor toolchain, as a version-pinned envelope checked on device. Score schedules on device runs. Admit a float contract into the meaning only after a recorded corpus is stable across the schedules and compiler versions you ship.

### 3. Phase 2's gate asks the GPU work to beat the ceiling it shares

The mechanism that can beat Rust is fusion and residency across stages. The same vendor compiler, on one kernel, ties a hand-written shader at best. Phase 2 stops unless Laser is faster than Rust plus a hand-written shader, and the suite already includes Exact's production Metal pipeline. Where that pipeline is already fused and resident, the gate asks for a win past `metal` on code `metal` already sees. That is how tile kernels and a private GPU compiler come back, which §5.2 and §7 just ruled out. Where the incumbent still round-trips through the host, the residency win is real and the gate should name that round-trip.

Make phase 2 succeed on parity with the incumbent Metal arm at product sizes, plus launch conditions that arm cannot state: disjoint writes, residency, and a named numeric envelope. Require a measured host round-trip before a speedup is the target. Ship scan, sort, and reductions as a tested library in this phase, and prove them as their own deliverable. The SVG path should ship while those proofs are still open.

### 4. "Works under either goal order" does not match the plan

The two numbers in §2 can sit on a scoreboard for either reading. The funded sequence cannot. The thesis number is distance to the hand-tuned arm with proofs attached. The proofs the plan turns on by default are T1 check-removing proofs, and §1.1 shows the fast lexer image came from unproved register state and layout: proved images sit at 2.5–2.8× behind arm (c), the unproved image at 0.95×. The image proofs that would attach to the fast code stay optional, go last, and become default only if the cost experiment falls. Recommending "keep the verification order" while funding that sequence lets the project claim both readings. Only UTF-8 today is fast and proved.

Pick one funded sequence. Under a verification-first order, quote the thesis number only for kernels whose fast image is the proved one, leave the lexer as an open gap, and run the phase 3 probe before growing surfaces. Under a speed-first order, say that the shipping path is clang parity plus trusted MSL, and that image proof is a side probe.

### §9

| # | Choice | Confidence |
|---|---|---|
| 1 | Keep LLP 0000.000's order. Headline the distance to the hand-tuned arm on fragment kernels whose fast image is proved. Keep §2's two numbers. Fund that reading only; the plan does not serve both. | 0.74 |
| 2 | No general CPU backend. C through clang for whole programs; the existing fragment lowering for certified kernels; both measured on the same specialization, check removal, and profile. | 0.84 |
| 3 | Metal, bulk operations only. | 0.88 |
| 4 | Stop the lexer-only proof campaigns. Build a checker only after one uncertified pass has won on two kernels that differ in shape. The experiment prices that pass. | 0.71 |
| 5 | Restricted MSL for bulk operations and the primitive library. Tile kernels and a general backend stay excluded. | 0.90 |
