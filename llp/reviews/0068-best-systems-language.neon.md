# LLP 0068 panel review on what is missing: Neon

**Reviewer:** Neon (`google/gemini-4-neon` through OpenRouter), extra high reasoning effort
**Date:** 2026-12-23, 08:49 to 08:53 local time
**Method:** One pass on a question of direction: what keeps Laser S from being the best systems language by its seven goals. All three seats got the same message and saw no other seat's answer. They could read the repository at eb3625e724 and nothing newer.
**Outcome:** Compile at scale first, with files as modules and a small development build (86). Then generics and containers, plain speed by default and x86-64, laws by contracts. Assembly for a function or a block only with a proof. This review does not accept any Draft.
**Redactions:** Headings have another level here, and links to files are relative. The message named the owner and folders on their machine, which earlier rounds had replaced. That should not have happened.
**SHA-256 of the answer:** `dd01652f61dff971e108787cbb290be8ed813ef934bf9938128922b037dd4cfa`
**SHA-256 of the message:** `a8d1c154747fb9078d8b41716878b9b9d2fa5aea58f35393d63effbfe69b2fea`

The numbers for 5,000 functions and for 1,000 in Zig that the message gives for other compilers were measured on a busy machine, once each.

## The answer

### A. Top 5 Gaps (Ranked) — Confidence: 86%

1. **Compile scaling & module boundaries** (Goals 1, 6). Monolithic `static` C fed to Clang `-O3` with no cache or dev build causes the >300 s cliff at 55k LOC.
   - *Build / shape:* File = module with explicit imports; single typed Core IR; per-module/shard (~32–64 fns) `.c`/`.o` units compiled in parallel with a shared signature/`inline fn` header, bounded LRU `.o` cache, and `-O0` dev profile.
   - *Gate:* 55k LOC cold `-O3` < 10 s, 1-fn dev incremental < 0.3 s, cache ≤ 50 MB.

2. **Generics & core containers** (Goal 4). Without parametric types, agents hand-roll maps/pools per type, wasting tokens and inviting bugs (e.g., JSON hash DoS).
   - *Build / shape:* Monomorphized generics (`Map[K, V]`, no traits/lifetimes), built-in structural `eq`/`hash`, lowered post-monomorphization so `stops` stays unchanged; stdlib `Map`, generational `Pool`, formatting.
   - *Gate:* JSON and box-tree trials hit ≤ 1 detour/200 LOC, zero hand-rolled maps, ≥ 25% fewer agent tokens than Rust, ≤ 1.05× Rust time.

3. **Default baseline speed & x86-64 parity** (Goals 7, 2). Plain loops run 2–50× slow because Lean’s proved 64-turn pass isn’t wired into `build`; x86-64 special ops are scalar loops; checks cost 8% on the DB engine.
   - *Build / shape:* Emit Lean `Blocks` directly from Core IR by default (retiring [turns.py](../../r/turns.py), [lower.py](../../r/lower.py)), add linear-sum normalization to `Blocks`, hoist pre-loop checks in IR, add x86-64 intrinsics + `f16` in [special.py](../../r/special.py) and [lanes.py](../../r/lanes.py).
   - *Gate:* Default `build` within 1.05× of `--many-turns`; long `count` ≤ 1.05× hand-written; DB check cost ≤ 3%; 8/8 kernels ≤ 1.02× C intrinsics on Arm64 and x86-64.

4. **All-length laws & proof spine** (Goal 3). Multi-function laws are bounded (`--prove 4`), `each` hits 36 s, and `stops` lacks sums/existentials.
   - *Build / shape:* Route `law` through `stops`’s modular `needs`/`gives` verifier; track `sum` via `count`’s `PLACES` prefix deltas (~150 LOC); add `some` via witness/`count > 0`.
   - *Gate:* ≥ 1 real DB law and 10/10 array specs proved for all lengths in ≤ 5 s median; 0 unsound accepts in a fresh attack.

5. **Cross-core shared state** (Goal 2). Fork-join `at once` can’t express histograms, counters, queues, or early-exit search (~1,200 LOC in Ibex/Exact3).
   - *Build / shape:* Commutative `reduce` loans (`+`, `min`, `max`, `|`) inside `at once` (preserving sequential `ask`/`stops` semantics) plus standalone explicit-ordering `Atomic[u32/u64]` outside `at once`.
   - *Gate:* Parallel histogram, early-exit search, and lock-free counter pass TSan at 36 cores within 1.05× Rust/Rayon.

### B. Lowest Floor — Confidence: 88%

**Wrong framing:** (i) and (ii) aren’t mutually exclusive. Pick **(iv) Hybrid: (i) as the 98% floor, plus (ii) strictly as a proved leaf/block escape hatch. Reject (iii).**

- Typed instructions (i) already hit 0.94–1.01× of C+Arm intrinsics on 8/8 kernels, stay portable (Arm64/x86-64/Wasm), and save agent tokens. Finish x86-64, `f16`, and matrix ops here first.
- Own codegen (iii) is a multi-year trap against LLVM.
- Verified `asm` (ii) unlocks the remaining 1–2% when LLVM mis-schedules or spills, restricted to straight-line/bounded loop blocks or leaf functions validated by SMT/SAT against the plain body over an ISA model—**never** shipping unproved `asm` (Rule 2).

### C. Compile Cost: Which First? — Confidence: 92%

**Wrong granularity:** *Per-function* C units explode Clang spawn/header-parse overhead on cold builds.

1. **First:** Per-module/shard (~32–64 fns) cached C units + parallel Clang + `-O0` dev mode + signature-cached incremental frontend. Kills the >300 s cliff in weeks.
2. **Second:** Rewrite the frontend in S once generics/modules stabilize, removing the 7k LOC/s Python ceiling on cold 55k-LOC builds while dogfooding S.
3. **Skip an own dev backend** unless per-module Clang `-O0` (~50–100 ms incremental) fails latency gates.

### D. Proofs: Check Removal & All-Length Laws — Confidence: 95% (checks), 85% (laws)

- **Trust `stops` to remove checks? No.** Two hunts found 12 unsoundness bugs after 6,500 random programs missed all of them; CBMC (~300k LOC) + 2,700 LOC of Python VCGen cannot sit in the memory-safety TCB (breaks Rule 2).
- **Wrong question:** Before building a verified check-eliminator, cut the DB engine’s 8% overhead via **IR loop-invariant check hoisting, range-friendly C for Clang, and Lean-proved `--many-turns`**—zero prover trust.
- **Required evidence if still needed:** Only a **small Lean-proved checker validating solver certificates (e.g., LRAT) over the exact Core IR that prints C.**
- **Cheapest all-length laws:** Replace bounded `--prove N` unrolling by running `law`s through `stops`’s modular contract verifier (`needs`/`gives` + Skolemized `PLACES`), adding `sum` prefix deltas and `some` witnesses.

### E. Design Mistakes to Change Now — Confidence: 90%

1. **Five parallel AST-to-C lowerings** ([body.py](../../r/body.py), [stops.py](../../r/stops.py), [lower.py](../../r/lower.py), [turns.py](../../r/turns.py), [js.py](../../r/js.py)). Nearly every soundness bug (`stops`’s 12, `same`’s 14, unchecked `lower.py`, `stops` forgetting sibling fields) comes from semantic drift across visitors. **Fix now:** One small typed Core IR; lower source once; all backends, verifiers, and JS views consume it. Delete [same.py](../../r/same.py).
2. **Ambient global namespace / implicit cross-file injection.** Dumping `use`d names and letting root files supply missing symbols blocks modular caching, stdlib, and 50k-LOC builds. **Fix now:** Explicit module interfaces and imports.
3. **Statement-granular `each` checking.** Enforcing record invariants after every line forces double-writes and copies on coupled structures (JSON `graft`). **Fix now:** Check `each` at function or explicit mutation-block boundaries.
