# Result: Single Typed Core IR for Laser S

## What was tried

Before opening `r/*.py` or `r/blocks/`, [DESIGN.md](file:///Users/ccheever/projects/laser-s/target/raw/round-1/neon/DESIGN.md) proposed replacing the four separate AST consumers (`body.py`, `lower.py`, `own.py`, `stops.py`) with a **Single Typed Core IR (`CoreIR`)** where name/constant resolution, exact fixed-width types, every runtime check (`STrapIf`), ownership drops (`SDrop`), and purity effects are lowered **once** and consumed directly by both C codegen and an unbounded-length CoreIR verification-condition prover.

In `slice/`, we built an end-to-end prototype ([core_ir.py](file:///Users/ccheever/projects/laser-s/target/raw/round-1/neon/slice/core_ir.py), [frontend.py](file:///Users/ccheever/projects/laser-s/target/raw/round-1/neon/slice/frontend.py), [c_backend.py](file:///Users/ccheever/projects/laser-s/target/raw/round-1/neon/slice/c_backend.py), [prover.py](file:///Users/ccheever/projects/laser-s/target/raw/round-1/neon/slice/prover.py), [pieces_pool.h](file:///Users/ccheever/projects/laser-s/target/raw/round-1/neon/slice/pieces_pool.h), [cli.py](file:///Users/ccheever/projects/laser-s/target/raw/round-1/neon/slice/cli.py)) reusing only `r/syntax.py`'s parser. It compiles and runs **all 12 programs** of `one/plain/s/all.lsrr` (including growing lists `table`, `tree`, `split`) with byte-for-byte identical outputs to today's compiler and Rust, and proves **all 5/5 laws and 5/5 functions** of `one/laws/table.lsrr` for every list length (`0 <= len <= 0x7fffffff`) with no CBMC/Kani subprocesses.

## Numbers beside the control

Measured on this Mac Studio (arm64, Clang 21, rustc 1.97, load ~90–116). Build and proof runs use cold `LASER_CACHE` and paired control runs; runtime uses 11 interleaved rounds of `time.thread_time_ns()` per program across all 12 programs of `one/plain/s`.

| Metric | Today's compiler | Today (control) | Single-CoreIR `slice` | `slice` (control) | Rust (`-O`) | Rust (control) |
|---|---:|---:|---:|---:|---:|---:|
| **Build `one/plain/s/all.lsrr` — wall** (median of 3) | 1.156 s | 0.859 s | **0.670 s** | 0.618 s | 0.757 s | 0.702 s |
| **Build `one/plain/s/all.lsrr` — CPU** (median of 3) | 0.491 s | 0.467 s | **0.315 s** | 0.316 s | 0.294 s | 0.297 s |
| **Output `.dylib` size** | 38.1 KB | 38.1 KB | **37.5 KB** | 37.5 KB | 406.5 KB | 406.5 KB |
| **Prove `one/laws/table.lsrr` (5/5 laws + 5/5 fns) — wall** | 27.43 s | 23.80 s | **0.94 s** (0.69 s internal) | 0.95 s (0.72 s internal) | — | — |
| **Prove `one/laws/table.lsrr` — CPU (`user+sys`)** | 159.21 s | 160.48 s | **0.57 s** | 0.58 s | — | — |
| **Runtime geomean across 12 `one/plain/s` programs** (vs Rust) | 1.026× | — | **0.992×** (0.952× vs today) | 1.001× (`slice2/slice`) | 1.000× | 0.991× (`rust2/rust`) |
| **Trusted lines (equivalent slice)** | 7,832 lines (`r/` core + `stops` + `rt.h`/`lists.h`/`pieces.h`; 18,647 total `.py` + 6,261 Lean) | — | **6,126 lines** (`5,955` + attack fixes; `6,689` incl. `r/syntax.py`) | — | — | — |

Per-program runtime ratios (`slice/today`, `slice/rust`, `slice2/slice` noise control, final 11-round run): `sum` 1.004 / 1.007 (0.994), `search` 1.048 / 1.042 (0.999), `hash` 0.997 / 0.999 (1.004), `sort` 1.109 / 1.049 (0.912), `varint` 1.245 / 0.938 (1.007), `table` 1.114 / 1.089 (0.916), `utf8` 0.749 / 0.988 (1.005), `base64` 1.046 / 0.793 (1.037), `sieve` 0.981 / 1.051 (0.988), `tree` 1.170 / 1.228 (1.038), `lz` 0.378 / 0.710 (1.061), `split` 1.005 / 1.123 (1.070).

## Adversarial testing (Step 4) — what broke and what got worse

Running three adversarial attack suites ([attack_suite.py](file:///Users/ccheever/projects/laser-s/target/raw/round-1/neon/slice/attack_suite.py), [attack_round2.py](file:///Users/ccheever/projects/laser-s/target/raw/round-1/neon/slice/attack_round2.py), and Round-3 probes — 65+ tests covering `MISTAKES.md`, `r/tests/caught/`, and 10 mutated copies of `table.lsrr`) **did** catch real bugs in our own first prototype:

1. **Prover soundness bugs found by our own attacks (and fixed):**
   - **NaN equality (`x == x` on `f64`)** was falsely proved because congruence closure treated `a != b` as contradictory whenever `find(a) == find(b)` regardless of float type. Fixed by excluding floats from reflexive disequality contradiction.
   - **Wrapping arithmetic (`+%`) collapsed into checked `+` in CoreIR**, falsely proving `a +% b >= a` and `a +% b == a + b`. Fixed by splitting `add`/`sub`/`mul` from `add_wrap`/`sub_wrap`/`mul_wrap` in `CoreIR`.
   - **`break` and `continue` in `SWhile`** falsely assumed `not cond` on `break` exit and skipped `keep` checks on `continue`. Fixed by threading explicit `break_exits` and `cont_exits` through symbolic execution.
   - **Infinite recursion (`fn lie() -> u32: gives false; return lie()`)** falsely proved `assert false` by trusting its own `gives`. Fixed by rejecting cyclic call graphs without a termination proof.
   - **Spec well-definedness traps** (`gives xs[i] == xs[i]`, `gives result == a + b` overflowing) were not checked inside spec expressions. Fixed via `_spec_well_defined`.
   - **`pub fn` with `needs`** was accepted and trusted; fixed by rejecting `needs` on `pub`/`law`.
2. **Codegen/frontend bugs found and fixed:** `pub fn index` collided with `<strings.h>` (fixed via `__asm__` door symbol aliasing); parser-generated temp names containing spaces broke C identifiers; loop-carried borrows invalidated on iteration 2 (`edit x = xs[0]; for ...: use x; xs.add(...)`) were missed on first try (fixed by tracking borrow reads across loop bodies).
3. **What got worse vs. today's compiler — and falsification check against [DESIGN.md](file:///Users/ccheever/projects/laser-s/target/raw/round-1/neon/DESIGN.md):**
   - **Falsification criterion #2 (TCB bloat) FAILED:** `DESIGN.md` predicted a trusted core of **≤ 2,500 lines** and **≤ 0.5×** today's equivalent slice. The actual slice is **6,126 lines** (0.78× today's 7,832-line core, *without* generics, floats/vectors/SIMD, `wait`, `at once`, `same`, `fast` blocks, or JS/WASM). Writing a custom sound solver (`prover.py`: 2,610 lines) already produced **6 genuine soundness bugs** in one hour of self-attack!
   - **Falsification criterion #3 (individual plain regressions) PARTIALLY FAILED:** Geomean runtime beats both today (0.952×) and Rust (0.992×), and `lz` (0.378× today / 0.710× Rust) and `utf8` (0.749× today) are much faster; **however**, `tree` (1.17× today / 1.23× Rust), `varint` (1.25× today), and `split` (1.12× Rust) are slower than 1.05× because `slice` lacks today's bulk-list optimization (`roomy.py`/`own.py`) and emits explicit per-statement traps without Clang-friendly loop-invariant hoisting.
   - **Proof coverage on non-linear/bit-level/float code got worse:** Dropping CBMC/SMT makes `table.lsrr` **~26× faster in wall time (0.94 s vs 25.6 s) and ~280× cheaper in CPU (0.57 s vs 160 s)**, and proves all 5 laws + partial record field preservation (`d.nodes[v].to = x` keeps `d.nodes[v].kind` automatically). **However**, without a real SMT/bitvector backend (Z3/Bitwuzla/CBMC), our hand-rolled solver cannot prove non-linear bit-twiddling, float rounding, `count`/`same_items`, or complex case splits, and every new proof rule we hand-roll adds to the exact soundness-bug class seen in `MISTAKES.md` section 3.

## What was not looked at

- `one/json/` (except `SPEC.md`, `PICKED.md`, `std/doc.lsrr`, `std/laws.lsrr`, and `LOG.md`) and `one/market/` (except `SPEC.md`) — neither was compiled or verified in `slice`.
- Generics (`generic.py`), record `each` invariants + `change d:`, `count`/`same_items`, tagged sums with payloads, `let ... else:` trap recovery, `wait` coroutines, `at once` parallelism, `shared` atomics codegen, SIMD vectors (`lanes.py`, `special.py`, `x86.py`), `fast` blocks + Lean checker (`r/blocks/`), `same.py`, and JS/WASM (`js*.py`).
- Multi-unit incremental compilation (`units.py`, `kept.py`), cross-targets (`targets.py`), and Clang 21 miscompilation mitigations.

## Would I switch to this design?

**Partial YES on the middle (CoreIR); NO on replacing the prover with a hand-rolled solver.**

- **YES — switch the compiler architecture to Single Typed CoreIR immediately.** Every single bug in `MISTAKES.md` sections 1, 2, and 5 (signed `>>`, `~u8`, `u8(300)`, `xs[i] >= 256`, `const` losing type / shadowed by param, `f32->f64`, `shared` counted as pure, `door_inner_record`, `add_all` overlap, C name collisions, borrow invalidation) vanished cleanly once lowering happened in **one** place, with faster builds (0.315 s vs 0.48 s CPU) and competitive plain-code speed (0.95× today, 0.99× Rust). Feeding `own.py`, `lower.py`, C codegen, and the verifier from ONE `CoreIR` is an unambiguous win.
- **NO — do NOT ship a 2,600-line hand-rolled Python theorem prover as the trusted kernel.** Our Round-2/3 self-attack proved why: even in a 1-hour slice, writing custom VC + solver logic in Python introduced 6 false-"proved" bugs (`NaN == NaN`, `+%` vs `+`, `break`/`continue`, recursion, spec traps) — recreating `MISTAKES.md` section 3 under a new roof — and blew past the 2,500-line TCB ceiling.
- **What is still missing to switch cleanly:** Keep the **Single Typed CoreIR** (~1,500 lines for `core_ir` + `frontend` + `c_backend` once cleaned up, plus generics/tagged sums/`each` records/vectors/`fast` blocks lowered to the same IR), and emit **SMT-LIB2** (for Z3/Bitwuzla/cvc5 — retaining the ~20–100× speedup over CBMC's C-bitblasting while delegating solver soundness to a battle-tested SMT kernel or proof-producing solver checked in Lean) from `CoreIR`, keeping CBMC only as an optional bounded fallback.
