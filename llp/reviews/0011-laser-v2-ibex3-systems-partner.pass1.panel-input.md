# LLP 0011 — panel input (Pass 1 frozen packet)

**Document:** [LLP 0011](../0011-laser-v2-ibex3-systems-partner.rfc.md), Pass 1 draft (2026-12-11, SHA-256 `793975d500182880f379fd0184e57ff228399eb179626cfbafdc8f0cbba5f5e2`)
**Date:** 2026-12-11
**Seats asked:** GPT (`codex exec -m gpt-6-astra -c model_reasoning_effort="max" -s read-only`), Claude (`claude -p --model claude-fable-5-1 --effort xhigh --tools ""`), xAI (`grok -p -m grok-4.7 --effort xhigh`). `muse` binary is not installed on this host, so the panel sat three per the `panel` skill.
**Method:** `panel` skill; all seats mutually blind; one pass on this exact text.
**Packet SHA-256:** `d7500d773b9822d5be4c15c94488590da729d2b1c7ea6e1c0a6ad6669ea1cdba`

[observed] The text every seat received, unabridged:

---

IMPORTANT: you have no tools in this session; every tool call will be denied. Review from the text below only.

You are one reviewer on a panel. Do not spawn agents, clone anything, run remote
commands, or edit files. Read only.

Context. Laser is a new programming language being designed and built primarily
for AI agents to write under ccheever's direction. Humans review specifications,
contracts, capability manifests, tests, and audit reports rather than raw source
bodies. We previously built Laser v0 (trying to replace both Rust and TypeScript),
and have now archived v0 to restart Laser from scratch around everything learned
from `ibex3` (our fast 0.87 MiB Rust+C JavaScript/TypeScript VM that sweeps Hermes
21/21, has a C11 AOT compiler, a Lean 4 verified core, deterministic resumable
fuel, capability security, and the `.ibx.ts` statically verified kernel subset
compiled via TypedIR + Tier-1 DBM/Farkas abstract interpretation to C11 `-O3`).

The user's explicit goals for Laser v2:
- Be the ultimate systems language to pair with `ibex3`, replacing Rust as the
  native lower half of our stack (`exact3`, `snapback6`, `ibex3` itself, Exposé).
- Be faster than Rust where possible, share data seamlessly with `ibex3`, and make
  `ibex3` itself faster.
- Compile much faster and use far less disk space than Rust/Cargo.
- Be very cheap to formally verify.
- Be designed for agents to write, optimizing for the highest long-term ceiling
  rather than current LLM training-weight familiarity.
- Compare 4 syntax candidates (Contract-Slate-inspired, Rust-Subset, TS-Systems,
  and an agent-native candidate "Beam") before locking syntax.
- Prove out Target A (`ibex3` hot seam + dispatch slice) first, then Target B
  (a complete zero-Rust-glue Laser + `ibex3` hybrid app like `a2-edge-router`).

The document under review (LLP 0011, Pass 1 draft) follows verbatim:

---

<a id="llp-0011-laser-v2-ibex3-systems-partner"></a>

# LLP 0011: Laser v2 — An Agent-Native, Verifiable Systems Language Built to Pair with `ibex3`

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Sunfish, Pilot, Interop, Verification
**Author:** Antigravity, requested by ccheever
**Date:** 2026-12-11
**Related:** LLP 0000, LLP 0000.000, LLP 0001.017, LLP 0009, LLP 0010, [NOT-DOING](../rules/NOT-DOING.md)

## Summary

[confirmed] ccheever, 2026-12-11: restart Laser from a clean slate around everything learned from `ibex3` and `.ibx.ts`, archiving v0 (`archive/v0-2026-12-11`). Laser v2's goal is to be **the systems language built to pair with `ibex3`** — replacing Rust as the native lower half of our stack (`exact3`, `snapback6`, `ibex3` itself, and `Exposé`), while `ibex3` owns dynamic TypeScript/JavaScript, GC application logic, npm packages, and OTA modules.

[inferred] Dropping the v0 goal of replacing TypeScript eliminates the single hardest design conflict in the old corpus ([LLP 0001.017](0001.017-remaining-design-weaknesses.research.md)): trying to fuse a zero-overhead systems language and a GC'd browser/application language into one surface. Freed from that split, Laser v2 optimizes relentlessly for six properties:

1. **Faster than idiomatic Rust, and cheaper to reach the hand-tuned ceiling** — via proof-deleted bounds/overflow checks, `restrict` non-aliasing from parameter modes, arena/slab/SoA defaults, zero-FFI cross-boundary LTO with `ibex3`, and first-class SIMD/`musttail`/GPU primitives.
2. **Native, zero-glue data sharing with `ibex3` (and making `ibex3` itself faster)** — by baking `ibex3`'s four universal seam primitives (`SharedBytes`, `TypedSlab`, `FrameBuffer`, `OpaqueHandle`) plus VM-hosting primitives (`Ptr32<T, Cage>`, `musttail`, `preserve_none`, shared fuel/memory budgets) directly into the language and ABI.
3. **Dramatically faster compilation than Rust** — sub-100 ms incremental check+build loops and sub-second kernel builds via no lifetime solver, no proc-macros, interface-only local checking, per-item content-addressed caching, and a fast dev path alongside Clang `-O3` release builds.
4. **10×–100× less disk usage than Cargo** — one machine-wide deduplicated, bounded-LRU content-addressed cache shared across all git worktrees, compact binary `.lsri` interfaces (no per-worktree gigabytes of LLVM bitcode `.rlib`s), and 30 KiB–1 MiB binaries.
5. **Cheaply and continuously verifiable** — generalizing `.ibx.ts`'s Flat Disjoint-Array Value Semantics (FDAVS) and Tier-1 relational abstract interpretation (DBM/Octagons + Farkas + conditioned summaries) into a complete systems language, backed by modular SMT and async Lean 4 / Aristotle witness checking, with `--spec-lock` anti-reward-hacking.
6. **Designed for agents to write, not humans** — strict local reasoning boundaries, one canonical form, compiler-as-an-oracle structured JSON queries (`--facts-at`, `--repair-packet`, `--query`), deterministic replay via algebraic effects, and built-in multi-arm differential testing. Humans review specifications, contracts, capability manifests, tests, and audit reports.

---

## 1. Motivation: What `ibex3` and `.ibx.ts` Proved — and Where They Stopped

[observed] Empirical evidence from `ibex3` (`expo/ibex3`) and `snapback6` (`LLP 5000.028`, `LLP 5000.029`) establishes both halves of the opportunity:

- **`ibex3` already won the JS/TS half:** a `0.87 MiB` stripped runtime sweeping Hermes 21/21 on speed and RSS, with `.ibc` OTA bytecode, C11 AOT compilation (`ibex-aot`), `RealmTemplate` ~33 µs resets, deterministic resumable fuel, capability security (`CapTable`, `lockdown_intrinsics`), and a Lean 4 verified core.
- **`.ibx.ts` proved the verification-and-speed formula:** compiling a strict, statically verified subset via one `TypedIR` + Tier-1 DBM/Farkas prover to GNU C11 (`-O3 -ffp-contract=off`) achieved `33–66 KiB` binaries, `50–360 ms` verify+compile+link, `0` interior bounds/overflow checks on 45/45 functions across 6 kernels, and beat frontier Go on 4 of 6 Track 1 kernels while matching hand-written C within 1%.
- **Where Rust is now the drag:** in `ibex3`'s Track 2 hybrid benchmarks (`a1`–`a4`), Ibex Hybrid beat Go by `1.64×` throughput and `2.5×` tighter p99 on `a2-edge-router` (`175k req/s`, `70 µs` p99, `9.1 MiB` RSS), **but** the Rust host layer cost `~30 s` clean builds, `10–16 s` release incremental builds, ~700 LOC of manual host/seam glue, and gigabytes of per-worktree `target/` disk space. Meanwhile `ibex3` itself had to split its hot dispatch loop out of Rust into `dispatch.c` because Rust lacks guaranteed `musttail` + `preserve_none` and clean compressed-pointer cage ergonomics.
- **Where `.ibx.ts` hits its ceiling:** staying syntactically valid, Stock-Node-compatible TypeScript forced `no-alloc`, `no-indirect`, `as const` pseudo-enums, JS `i53`/bit-op quirks, and no OS I/O, arenas, threads, or C/native host hosting (confirmed by the 4/4 panel shelving of `snapback6` `LLP 5000.029`).

[inferred] **Thesis:** Keep `ibex3` for JS/TS. Build **Laser v2** as the unrestricted systems-language evolution of `.ibx.ts`'s `TypedIR` + Tier-1 prover + C11/native pipeline — adding real sum types, typed arenas/generational handles, static algebraic effects, linear resources, and first-class `ibex3` seam and VM-hosting primitives.

---

## 2. Core Semantic Architecture (Syntax-Independent)

[inferred] Every syntax candidate in §6 lowers to **the exact same canonical `TypedIR`**. Separating semantics from surface spelling lets us test 4 syntaxes empirically without fragmenting the compiler, verifier, or runtime.

### 2.1 Three-Tier Memory Model (Zero Lifetime Parameters `'a`, Zero Tracing GC)

[confirmed] ccheever, 2026-12-11: start from the 3-tier memory bet (no Rust `'a` lifetime graphs, no general tracing GC / cycle collector).

| Tier | Constructs | Ownership & Aliasing Rule | Verification Model | Typical Use |
|---|---|---|---|---|
| **Tier 1: Values & Second-Class Views (FDAVS)** | Scalars, flat `record`/`enum` values, `in`/`out`/`inout` slice & struct views, `split(buf, k)`, `ViewBundle` | Non-escaping borrows strictly scoped to the call frame; pairwise disjointness enforced statically on writable views (or via single pre-loop guard) | Pure state-passing arrays (`Except Trap (Ret × OutBufs)`); zero heap model, zero separation logic, automatic C11 `restrict` | 90% of hot loops, parsers, codecs, crypto, layout, SIMD/GPU kernels |
| **Tier 2: Linear Owned Resources & Typed Arenas** | `move` ownership, deterministic `Drop`/`using`, `Arena<T>` (bump / monotonic / dag-arena), `Pool<T>` with compact **generational handles** `Handle<T>` (`(idx: u32, gen: u32)`), `Own<T>`, `FrameBuffer<T>` | Explicit allocator passed as an effect/capability; affine/linear move prevents use-after-free and double-close; graphs/trees use `Handle<T>` into a typed `Pool<T>` instead of cyclic pointers | `Arena<T>` is a mathematical array + length; `Pool<T>` lookup checks generation (or discharges via proof); `FrameBuffer.publish()` consumes the writer view linearly | ASTs, DOM/scene trees, entity tables, storage engines, sockets, file descriptors, HTTP servers |
| **Tier 3: Immutable Refcounted Shared Data** | `SharedBytes`, `TypedSlab<T>`, `Shared<T>` | Immutable once frozen/published; atomic refcount; zero concurrent mutation; crosses threads and `ibex3` boundaries zero-copy | Pure immutable value semantics (`Shared<T>` behaves identically to `T` in specs) | Cross-thread sharing, `ibex3` seam, mmap'd files, snapshots, caches |

[inferred] **Why Blood's 128-bit generational pointers are NOT the default:** 128-bit fat pointers double pointer footprint and hurt L1/L2 cache density (the opposite of `ibex3`'s 32-bit compressed pointers). Instead, Laser v2 uses **compact 64-bit `(u32, u32)` or packed 32-bit generational handles exclusively on explicit `Pool<T>` / `OpaqueHandle<Tag>` collections** — giving agents effortless safe graphs/trees/entities without taxing hot pointer/slice code.

### 2.2 Static Algebraic Effects & Capabilities (Inspired by Blood, Compiled Zero-Cost)

[inferred] Every function declares its effects in its signature. Effects unify **capabilities, error handling, allocation, determinism, resource budgets, and resumable state machines**:

- **Built-in core effects:**
  - `alloc(A)` — allocation against a specific allocator/arena/budget. Pure `no-alloc` functions omit `alloc`.
  - `fail<E>` — typed recoverable errors (lowers to flat `Result`/tagged return, zero exceptions/unwinding).
  - `trap` — bounds/overflow/assertion trap. Functions whose Tier-1/2 proofs discharge every trap site certify `no-trap` (omitting `trap` from their effective row).
  - `fuel` — cooperative fuel/cancellation checkpoints (compiled to strip-mined chunked checks on hot loops, sharing `ibex3`'s exact `fuel_budget_left` contract).
  - `io(Cap)` — `net`, `fs`, `clock`, `rng`, `env`, etc. **No ambient authority exists anywhere.**
  - `yield<Req, Resp>` — one-shot resumable sans-I/O protocol / coroutine effect, compiled statically to a caller-owned flat byte-backed state machine (generalizing `.ibx.ts`'s `LLP 0020.022` `function*` lowering).
  - `raw` — explicit low-level escape hatch (raw pointers, FFI, inline SIMD/asm, `musttail` dispatch). Transitively visible in the signature and itemized in the human-readable audit manifest (`trusted_lines`).
- **Handler compilation rule (strictly zero-GC):**
  - **Tail-resumptive handlers** (allocators, clocks, RNG, loggers, capability mocks, DST fault injectors) monomorphize/inline directly — zero indirect call, zero heap allocation.
  - **One-shot suspending handlers** (`yield`, async I/O, resumable fuel) lower to flat state-machine structs.
  - **Multi-shot delimited continuations are explicitly excluded** (incompatible with linear ownership and cheap verification).
- **Deterministic Simulation Testing (DST) for free:** swapping `clock`, `rng`, `net`, and `fs` handlers at `main` turns any Laser + `ibex3` system into a bit-identical deterministic simulator.

### 2.3 First-Class `ibex3` Seam & VM-Hosting Primitives

[inferred] Laser v2 treats `ibex3` as a co-designed sibling runtime, not a foreign C library:

1. **Native Seam Types (`ibex3` LLP 0007):**
   - `slab record Row { ... }` guarantees deterministic `IBSL v1` 8-byte-aligned layout (scalars + UTF-8/UTF-16 string pool offsets + `row_rev` directory) AND automatically emits `ibex3` `RegisteredRecordShape` descriptors, `.d.ts` views, and Swift/Kotlin/Wasm readers from one source.
   - `SharedBytes` (`Arc<[u8]>` / `mmap`), `FrameBuffer<T>` (linear `publish()` that detaches the writer view identically on native and web), and `OpaqueHandle<Tag>` (generational + `account_partition_epoch`-fenced) are first-class standard types with zero FFI marshaling boilerplate.
   - `HostArena` copy-on-promotion borrows: Laser strings/bytes passed into an `ibex3` turn are zero-copy ASCII slices in the nursery and copy-on-promote automatically if retained past turn end.
2. **VM-Hosting Primitives (so Laser can write `ibex3`'s own hot paths):**
   - **Cage-relative compressed pointers:** `Ptr32<T, Cage>` (`cage_base + offset32` single-instruction decompression on arm64/x86-64, with `cage_base` pinnable in a register).
   - **Guaranteed tail calls & custom hot-loop calling conventions:** `tailcall` (`[[clang::musttail]]`) and `@cc(preserve_none)` so threaded/tail-call VM dispatch loops live in Laser rather than a separate `dispatch.c` file with `static_assert` mirroring.
   - **Unified `ibex-aot` ↔ Laser LTO boundary:** because both `ibex-aot` and Laser v2 emit compatible C11/LLVM IR against one `VmState`/`Fuel`/`Heap` ABI, Clang `-O3` + LTO can inline Laser host functions directly into AOT-compiled TypeScript calls (and vice versa) with zero FFI trampoline.
   - **Shared resource budgets:** Laser host functions invoked from `ibex3` accept the realm's `fuel` and `alloc` budget effects directly, closing the native-builtin OOM/timeout gap automatically.

### 2.4 Arithmetic, Determinism, & Layout

- **Three clean arithmetic regimes** (directly carrying over `ibex3` `LLP 0020.005 §4.2`):
  1. **Exact-or-trap default integers (`i32`, `u32`, `i64`, `u64`, `isize`, `usize`):** overflow traps by default (zero C signed-overflow UB), lifting cleanly into linear integer arithmetic (`QF_LIA`) for Tier-1/2 check deletion.
  2. **Explicit wrapping & bitwise operations:** `+%`, `-%`, `*%`, `<<`, `>>`, `&`, `|`, `^` (or named `wrap_add`/`wrap_mul`), lowering to portable unsigned C11 arithmetic for hashing, crypto, and codecs (`QF_BV`).
  3. **Deterministic IEEE-754 floats (`f32`, `f64`):** strict `-ffp-contract=off -fno-fast-math`, canonical quiet NaN at byte-store boundaries, explicit `total_cmp`, and optional `@fast_math` only when explicitly opted out of `bit-exact`.
- **Portable SIMD (`v128`:** `u8x16`, `i32x4`, `f32x4`, `f64x2`) + opt-in target intrinsics behind `effect raw` with mandatory portable scalar oracle for differential testing.
- **Explicit layout control:** `record` (compiler-packed or `@repr(C)` / `slab`), tagged `enum` (dense integer discriminant + union), `FixedArray<T, N>` (stack-allocated, no heap), and bounded deterministic `comptime` table builders (zero proc-macros, dead-pruned from binaries).

---

## 3. Compiler, Backends, Compile Speed, & Disk Space Architecture

[inferred] This section answers Fork 3 (compiler implementation, backends, compile speed, and disk space) with concrete mechanisms and falsifiable budgets.

### 3.1 Implementation Language & Bootstrap Path

- **Stage 0 compiler (`laserc`):** Pure Rust workspace with **zero heavy compiler dependencies** (no LLVM crate, no Cranelift unless explicitly benchmarked for dev mode, no `serde` on hot paths; flat arena AST/IR, string interning, respecting the 1,500-line file cap). This reuses the exact architecture that gave `crates/ibex-ts` **~1.5M LOC/s** frontend throughput (`0.66 ms` per 1,000 LOC).
- **Stage 1 (future, gated on Target B):** Self-host `laserc` in Laser v2 once the language comfortably expresses `exact3`/`ibex3` host services.

### 3.2 Backend Strategy: Fast Dev Loop + Peak Release Speed

| Mode | Pipeline | Target Latency | Code Quality | Why |
|---|---|---|---|---|
| **`check` / `verify`** | Parse → Type/Effect Check → `TypedIR` → Tier-0 Certify + Tier-1 DBM/Farkas | `< 10 ms` per 1k LOC | N/A | Instant agent feedback; all errors + repair packets in one pass |
| **`test` (Oracle Arm)** | `TypedIR` → **Pilot** compact bytecode/tree oracle (all bounds/overflow/contract checks forced ON) | `< 30 ms` cold | Reference oracle | Catches any verifier/codegen miscompilation immediately; enables instant `--falsify` PBT before proving |
| **`build --dev`** | Content-addressed per-module `TypedIR` → clean C11 piped to `clang -O0` (or `-O1`) + `lld`/`mold` (with cached `.o` per unchanged module) | **`< 150 ms`** incremental edit-to-run | Debuggable, ASan/UBSan ready | `.ibx.ts` already measured `52–66 ms` full `clang -O1` stdin compile+link! Evaluate a tiny direct backend (QBE / Cranelift / custom arm64+x64 emitter) **only if** cached Clang `-O0` + `lld` exceeds `150 ms` on 50k-LOC workspaces |
| **`build --release`** | `TypedIR` → clean GNU C11 (`restrict`, pre-loop hoisted guards, `musttail`, `preserve_none`, NEON/AVX2 intrinsics) → `clang -O3 -ffp-contract=off -flto=thin` (+ optional PGO) | `0.2–3 s` incremental | **≥ Rust `-O3` + LTO**; `30 KiB`–`1 MiB` binaries | World-class arm64/x86-64/iOS/Android/macOS/Linux codegen with zero LLVM bytes inside `laserc` |
| **Special Targets (Phase 2+)** | `--target wasm` (direct or C→clang wasm32), `--target msl` (GPU bulk/tile kernels reusing `laser-tile` lessons), `--target js` (optional for pure Tier-1 FDAVS kernels) | — | — | Deferred until Targets A & B pass |

[inferred] **Why C11 + Clang is the right Stage-0 native backend (and when to revisit it):**
- **Pros:** Zero multi-hundred-MB LLVM dependency in `laserc`; instant iOS/macOS/Android/Linux cross-compilation; direct header sharing with `ibex3` (`dispatch_abi.h`, `ibex_seam.h`) and C libraries (`sqlite3`, `zlib`, OS syscalls); free Clang ASan/UBSan/TSan and `lldb` debugging; proven `52 ms` compile+link and C-ceiling `-O3` auto-vectorization in `.ibx.ts`.
- **Cons / risks to watch:** C11 compilation can become the bottleneck for 100k+ LOC clean builds, and C UB rules require extreme care in emitted helpers (fixed by unsigned-wrapping helpers, `memcpy` aliasing, `-std=c11 -Wall -Werror -fsanitize=undefined`, and CBMC verification of the tiny runtime header). **Trigger to add a direct dev backend (e.g., QBE or custom direct emitter):** only if content-addressed module-level Clang `-O0` + `lld` fails the `< 150 ms` incremental or `< 5 s` clean-build budget on Target B.

### 3.3 Solving Cargo's Disk-Space Explosion (Sunfish Cache Architecture)

[inferred] Why Rust/Cargo eats 20–100+ GiB on developer/agent machines (especially with 30+ parallel git worktrees):
1. Every worktree has an isolated `target/` directory duplicating compiled stdlib, dependencies, and proc-macros.
2. `.rlib` archives embed full LLVM bitcode + massive unstripped DWARF debug info + redundant monomorphizations per crate.
3. Build artifacts never self-evict.

Laser v2's **Sunfish** build cache solves all three structurally:
1. **Per-item & per-module content addressing (inspired by Blood/Unison):** Every module's normalized `TypedIR` (stripped of comments, formatting, and private body hashes when computing public interfaces) hashes to a BLAKE3 key. Changing whitespace or an unrelated function body produces **zero new artifacts and zero recompiles**.
2. **One machine-wide deduplicated cache (`~/.cache/laser/sunfish` or `$LASER_CACHE_DIR`):** Shared across *every* repo and *every* git worktree. Workspace build directories contain only hardlinks/reflinks to the final output binary (~`0.1–3 MiB`, **zero local `target/` sprawl**).
3. **Compact binary interfaces (`.lsri`) instead of LLVM bitcode `.rlib`s:** Public module interfaces store only types, effect rows, contracts, layouts, and Tier-1 summaries (~kilobytes, not tens of megabytes).
4. **Hard bounded LRU disk budget (default `2 GiB` machine-wide, configurable):** Sunfish automatically evicts cold `.o`/proof cache entries whenever total cache size crosses its cap.
5. **No proc-macro binaries, no 300-crate dependency trees:** Small, zero-bloat certified stdlib (`@laser/std/*`) + direct C ABI for external native libraries (SQLite, BoringSSL, platform SDKs).

---

## 4. Verification & Agent-Native Tooling

[inferred] Directly generalizing `.ibx.ts`'s `LLP 0020.005` / `0020.028` verification stack:

### 4.1 Four-Tier Verification Pyramid (Never Blocks the Inner Loop)

| Tier | Engine | Budget | Default? | What It Proves & Unlocks |
|---|---|---|---|---|
| **T0 — Structural Dataflow** | Pure-Rust pass in `laserc` | `< 5 ms` | Always ON | Effect soundness, `no-alloc`, `no-indirect`, `no-raw`, `disjoint-buffers`, linear resource consumption, exhaustive `match`, `bit-exact` |
| **T1 — Relational Abstract Interpretation** | Pure-Rust Intervals + DBM/Octagons (`±x ± y ≤ c`) + Farkas + conditioned struct-return summaries | `< 20 ms` / module | Always ON | Automatic `bounds-eliminated`, `no-overflow`, `no-div-zero`, `no-trap` — **deletes runtime checks in C11 codegen automatically** |
| **T2 — Modular SMT + Falsify-First PBT** | Fast Pilot PBT falsification (`< 50 ms`) + warm in-process Z3/Bitwuzla (`QF_LIA`/`QF_BV`, bounded array-property fragment, deterministic `rlimit`) | `< 100 ms` / fn | Opt-in (`laser verify`) | Arbitrary `requires`/`ensures`, `invariant`/`decreases`, state-machine safety, reference equivalence (`ensures(result == naive_spec(...))`) |
| **T3 — Lean 4 + Aristotle Witness Replay** | `TypedIR → Lean 4` + tiny Lean-proved witness checker (removing `laserc`'s analyzer and Z3 from the release TCB) | Async per commit | Async CI | Machine-checked zero-`sorry` certificates for core kernels, security boundaries, and `raw` invariants |

### 4.2 Agent-Oracle CLI (Built In from Day 1)

Every subcommand supports `--json` and reports **all diagnostics in one pass** (zero fail-fast):
- `laser check --json` — all type, ownership, effect, and T0/T1 findings with spans and concrete rewrite hints.
- `laser verify --explain --json` — structured `RepairPacket`: exact failing trap/obligation site, concrete runnable counterexample input, and automatic classification (**confirmed entry-reachable bug** vs. **weak loop invariant / CTI**).
- `laser query facts <file>:<line>:<col>` — dumps exact DBM intervals, relational facts, and alias roots known at that source location.
- `laser query layout <Type>` — prints exact `sizeof`, `alignof`, field offsets, `IBSL v1` stride, and `ibex3` `ShapeId` compatibility.
- `laser query checks <fn>` — lists every remaining un-elided bounds/overflow/generation check in a function so agents target optimization precisely.
- `laser test` — runs **3-arm differential parity** automatically: (1) Native `-O3` (proved checks elided), (2) Native ASan/UBSan, (3) Pilot checked oracle (every check forced ON).
- `laser spec-lock` — hashes public signatures, effect rows, `requires`/`ensures`, and certified facets so an agent repairing or optimizing a body cannot silently weaken specs or add `raw`/`io` effects.
- `laser audit` — human-reviewable report: specs, capability/effect manifest, `raw` trusted line count, proof tiers per module, binary size, and benchmark ledger. **Humans review this, not `.lsr` bodies.**

---

## 5. Concrete Prove-It Targets (Target A → Target B)

[confirmed] ccheever, 2026-12-11: execute Target A first, then Target B.

### Target A: Rewrite an `ibex3` Hot Subsystem in Laser v2

Build Laser v2 up through the minimum core needed to implement and ship **two real `ibex3` hot subsystems** (replacing Rust + `dispatch.c` split):
1. **`ibex-seam` (`TypedSlab` `IBSL v1` reader/writer + SIMD ASCII validator + `HostArena` zero-copy bridge + `FrameBuffer` ping-pong)** — exercises Tier-1 FDAVS, `slab record`, linear `FrameBuffer.publish()`, SIMD `v128`, and direct `ibex3` C/Rust interop.
2. **A core `ibex3` bytecode dispatch slice + SIMD JSON/UTF-8 leaf** — exercises `Ptr32<T, Cage>`, `tailcall` (`musttail`), `@cc(preserve_none)`, `effect raw` isolation, and unified fuel/budget accounting.

**Target A exit bars (all measured head-to-head against current Rust + C `ibex3`):**
- **Runtime:** `≤ 1.0×` current Rust+C `ibex3` (target `≤ 0.90×` on seam + dispatch via single-language LTO + zero interior checks).
- **Compile time:** `< 300 ms` clean build of Target A, `< 100 ms` incremental edit-to-test.
- **Disk usage:** `< 20 MiB` total build cache footprint (vs. hundreds of MiB–GiB for Rust `target/`).
- **Binary size:** `≤ 1.0×` current stripped size.
- **Verification:** `100%` of safe loops achieve `0` interior bounds/overflow checks at Tier 1; `raw` lines explicitly bounded and audited; 3-arm differential parity + ASan/UBSan 100% green.

### Target B: Complete Laser v2 + `ibex3` Hybrid Application (Zero Rust Glue)

Replace the Rust host + `.ibx.ts` kernel split of `ibex3`'s **`a2-edge-router`** (signed HTTP/1.1 keep-alive router running fuel-sandboxed tenant TypeScript policy rules on `ibex-vm`/`ibex-aot`) with a **pure Laser v2 + `ibex3` application** (zero Rust host code):
- Exercises Tier-2 typed arenas/pools (`Handle<Conn>`), linear socket/FD resources, static algebraic effects (`io(net)`, `clock`, `fuel`, `alloc`), `ibex3` host embedding with zero manual FFI glue, and deterministic simulation testing (DST) by swapping `io(net)`/`clock` handlers.

**Target B exit bars (head-to-head against `a2-edge-router` Go & Rust-Ibex-Hybrid from `LLP 0020.024`):**
- **Runtime:** `≥ 175k req/s` (`≤ 70 µs` p99, beating both Go and Rust-Ibex-Hybrid).
- **Build time:** `< 2 s` clean release build, `< 200 ms` dev incremental rebuild (vs. `30 s` clean / `10–16 s` release incremental in Rust-Ibex-Hybrid).
- **Disk usage:** `< 50 MiB` shared Sunfish cache across all worktrees.
- **Binary size & RSS:** `≤ 3.0 MiB` stripped binary, `≤ 9.0 MiB` peak RSS.
- **Agent authoring cost:** blind frontier agent trial shows fewer repair turns, lower wall-clock time, and lower token burn than Rust-Ibex-Hybrid.

---

## 6. Syntax Exploration: Four Candidate Surfaces

[confirmed] ccheever, 2026-12-11: try **three requested syntaxes** plus an open **4th candidate**, optimizing for the **highest long-term ceiling** rather than short-term model training-weight familiarity:

1. **Candidate 1 — Slate (Contract-Slate-inspired: Pythonic indentation + TypeScript type syntax)**
2. **Candidate 2 — Rust-Subset (Pruned, regular Rust without `'a` lifetimes, turbofish, or macros)**
3. **Candidate 3 — TS-Systems (TypeScript-flavored systems syntax extending `.ibx.ts`)**
4. **Candidate 4 — Beam (Constraints-First Canonical / Agent-Native Syntax)** *(our proposed 4th candidate)*

### 6.1 Why Candidate 4 ("Beam") Exists

[inferred] If we are willing to aim for the **ideal long-term agent language** rather than stay glued to human-era syntax conventions, what actually causes agents (and verifiers, and incremental compilers) friction in C/Rust/TS/Python syntaxes?

1. **Indentation-only blocks (Python/Slate) break easily under partial edits and line-range patches**, whereas **braces `{ ... }` alone lose block identity** when nested 5 levels deep (`}` `}` `}` `}` `}`).
2. **Constraints arrive too late in traditional signatures:** in C/Rust/TS, parameter names, types, mutability modes, effects, and `requires`/`ensures` are scattered across prefixes, colons, trailing `where` clauses, and body statements. For an autoregressive generator (and for human spec review!), **putting the contract header first as a uniform structured block** — inputs with modes, outputs, effects, `requires`, `ensures`, then `body` — turns every function into a clean spec-above-implementation packet ([LLP 0006.038](0006.038-generation-ordered-syntax.rfc.md)).
3. **Explicit keyword-tagged clauses beat punctuation soup:** humans invent terse punctuation (`&mut`, `'a`, `::<>`, `| 0`, `>>> 0`, `=>`, `?`, `!`) to save keystrokes. Agents do *not* type with fingers; punctuation overloading (`<` for generics vs. less-than, `&` for borrow vs. bitand, `*` for deref vs. multiply, `:` for type vs. ternary vs. label) creates parser ambiguity and subtle repair errors. Using **unambiguous brackets `Type[T]`**, **named modes (`in`/`out`/`inout`/`move`)**, **named arithmetic (`+%`, `wrap_add`)**, and **explicit closing keywords or clean braced blocks with labeled headers** eliminates ambiguity completely while staying effortlessly readable for spec audits.
4. **Zero statement/expression duality & strict left-to-right dataflow:** every block ends with an explicit `return` (or `yield`/`fail`); no implicit-semicolon last-expression traps; no operator-precedence puzzles on bitwise vs. comparison operators (parentheses required across mixed precedence classes — error-detecting redundancy from [LLP 0006.039](0006.039-error-detecting-redundancy.rfc.md)).

### 6.2 Side-by-Side Comparison on One Real `ibex3` Seam + Systems Module

Below is the **exact same program** written in all four candidate syntaxes. It exercises every core Laser v2 feature in ~45 lines:
- An `IBSL v1` `slab record` shared zero-copy with `ibex3`
- A tagged `enum` (`ScanErr`)
- A pure Tier-1 FDAVS kernel (`filter_messages`) with `in`/`out` parameter modes, `requires`/`ensures`, `invariant`, and automatic bounds elimination
- A Tier-2 + algebraic-effects host function (`publish_batch`) using `Arena`, `Handle`, linear `FrameBuffer.publish()`, `HostArena` / `ibex3` handoff, and `effect` rows (`alloc`, `fuel`, `fail`)

---

#### Candidate 1: **Slate** (Contract-Slate-inspired: Pythonic indentation + TypeScript type syntax)

```text
// Candidate 1: Slate (indentation-structured, TS-style types: T[], T?, A | B, Type<T>)

slab record MessageRow
  id: u64
  channelId: u32
  score: f64
  authorOff: u32
  authorLen: u32

enum ScanErr
  OutputTooSmall(needed: u32)
  InvalidSlab(offset: u32)

fn filterMessages(
  in slab: SlabView<MessageRow>,
  channel: u32,
  minScore: f64,
  out outIds: u64[],
) -> u32
  effects fuel
  requires outIds.len >= slab.len
  ensures result <= slab.len
  let count: u32 = 0
  for i in 0..slab.len
    invariant count <= i
    let row = slab.at(i)
    if row.channelId == channel && row.score >= minScore
      outIds[count] = row.id
      count += 1
  return count

fn publishBatch(
  in slab: SlabView<MessageRow>,
  channel: u32,
  move frame: FrameBuffer<u64>,
  inout vm: IbexRealm,
) -> SharedBytes
  effects alloc, fuel, fail<ScanErr>
  if frame.cap < slab.len
    fail ScanErr.OutputTooSmall(slab.len)
  let ids = frame.writable()
  let n = filterMessages(slab, channel, 0.5, out ids)
  let published = frame.publish(n)        // linear move: `frame` & `ids` detached
  return vm.handOffBuffer(move published) // zero-copy into ibex3
```

**Strengths of Slate:** Very clean, low visual noise, aligns naturally with Exact3's Contract vNext (`shape`/`enum`/`fn`, TS type spelling `T[]`, `T?`, `Type<T>`, `&&`/`||`/`!`). Easy for humans reviewing specs/headers.
**Weaknesses of Slate:** Indentation sensitivity is a known hazard for agent line-range/search-replace edits (a 2-space shift silently changes control-flow nesting, especially in deep `if`/`match`/`for` blocks); Contract itself ended up adding Option B `{ ... }` canonical formatting in `LLP 1223.000` for tooling/CST robustness!

---

#### Candidate 2: **Rust-Subset** (Pruned, regular Rust — no `'a`, no turbofish, no macros)

```rust
// Candidate 2: Rust-Subset (braced, Rust-familiar keywords, explicit modes & effects)

#[slab]
record MessageRow {
    id: u64,
    channel_id: u32,
    score: f64,
    author_off: u32,
    author_len: u32,
}

enum ScanErr {
    OutputTooSmall { needed: u32 },
    InvalidSlab { offset: u32 },
}

fn filter_messages(
    in slab: SlabView<MessageRow>,
    channel: u32,
    min_score: f64,
    out out_ids: [u64],
) -> u32
    with fuel
    requires out_ids.len >= slab.len
    ensures result <= slab.len
{
    let mut count: u32 = 0;
    for i in 0..slab.len
        invariant count <= i
    {
        let row = slab.at(i);
        if row.channel_id == channel && row.score >= min_score {
            out_ids[count] = row.id;
            count += 1;
        }
    }
    return count;
}

fn publish_batch(
    in slab: SlabView<MessageRow>,
    channel: u32,
    move frame: FrameBuffer<u64>,
    inout vm: IbexRealm,
) -> SharedBytes
    with alloc, fuel, fail<ScanErr>
{
    if frame.cap < slab.len {
        fail ScanErr::OutputTooSmall { needed: slab.len };
    }
    let ids = frame.writable();
    let n = filter_messages(slab, channel, 0.5, out ids);
    let published = frame.publish(n);
    return vm.hand_off_buffer(move published);
}
```

**Strengths of Rust-Subset:** Brace-delimited (resilient to agent partial edits and trivial to auto-format), zero impedance mismatch with systems concepts (`u8`/`u32`/`u64`, `enum`, `match`, `record`, `move`), huge existing LLM prior *and* eliminates Rust's hardest syntax traps (`'a`, `::<>`, `&mut`, macro `!`, implicit return semicolon bugs).
**Weaknesses of Rust-Subset:** Uncanny-valley risk — agents trained heavily on Rust may accidentally emit `&mut`, `Vec::new()`, `?`, `impl Trait`, or `match` arm commas/semicolons that differ slightly from the pruned subset (measurable in our syntax trial!).

---

#### Candidate 3: **TS-Systems** (TypeScript-flavored systems syntax extending `.ibx.ts`)

```ts
// Candidate 3: TS-Systems (TypeScript syntax freed from JS runtime constraints)

slab type MessageRow = {
  readonly id: u64;
  readonly channelId: u32;
  readonly score: f64;
  readonly authorOff: u32;
  readonly authorLen: u32;
};

enum ScanErr {
  OutputTooSmall(needed: u32),
  InvalidSlab(offset: u32),
}

export function filterMessages(
  slab: In<SlabView<MessageRow>>,
  channel: u32,
  minScore: f64,
  outIds: Out<Slice<u64>>,
): u32
  effects(fuel)
  requires(outIds.length >= slab.length)
  ensures((r) => r <= slab.length)
{
  let count: u32 = 0;
  for (let i: u32 = 0; i < slab.length; i += 1)
    invariant(count <= i)
  {
    const row = slab.at(i);
    if (row.channelId === channel && row.score >= minScore) {
      outIds[count] = row.id;
      count += 1;
    }
  }
  return count;
}

export function publishBatch(
  slab: In<SlabView<MessageRow>>,
  channel: u32,
  frame: Move<FrameBuffer<u64>>,
  vm: InOut<IbexRealm>,
): SharedBytes
  effects(alloc, fuel, fail<ScanErr>)
{
  if (frame.cap < slab.length) {
    fail ScanErr.OutputTooSmall(slab.length);
  }
  const ids = frame.writable();
  const n = filterMessages(slab, channel, 0.5, out(ids));
  const published = frame.publish(n);
  return vm.handOffBuffer(move(published));
}
```

**Strengths of TS-Systems:** Seamless visual continuity with `ibex3`'s TypeScript app code and existing `.ibx.ts` kernels; agents move between `.ts` (in `ibex3`) and `.lsr` (Laser host) with minimal context switch.
**Weaknesses of TS-Systems:** Once you add real tagged `enum`s with payloads, `match`, `Move<T>`, `effects(...)`, `fail`, `Ptr32`, and `tailcall`, it is **no longer valid TypeScript** (loses Stock-Node and `tsc` compatibility anyway!) while still carrying JS syntactic noise (`===`, `for (let i = 0; i < n; i += 1)`, `readonly`, `function`, `In<Slice<u64>>` angle-bracket nesting).

---

#### Candidate 4: **Beam** (Constraints-First Canonical / Agent-Native Syntax)

```text
// Candidate 4: Beam (generation-ordered spec header, unambiguous brackets `[T]`,
// explicit block closers / zero punctuation overloading, zero precedence traps)

slab MessageRow {
  id: u64
  channel_id: u32
  score: f64
  author_off: u32
  author_len: u32
}

sum ScanErr {
  OutputTooSmall(needed: u32)
  InvalidSlab(offset: u32)
}

fn filter_messages {
  params: (
    in  slab:    SlabView[MessageRow],
    in  channel: u32,
    in  min_score: f64,
    out out_ids: Slice[u64],
  )
  returns: u32
  effects: [fuel]
  certify: [no_alloc, bounds_eliminated, no_trap]
  requires: out_ids.len >= slab.len
  ensures:  result <= slab.len
  body: {
    var count: u32 = 0
    for i in 0 .. slab.len {
      invariant count <= i
      let row = slab.at(i)
      if (row.channel_id == channel) && (row.score >= min_score) {
        out_ids[count] = row.id
        count = count + 1
      }
    }
    return count
  }
}

fn publish_batch {
  params: (
    in    slab:    SlabView[MessageRow],
    in    channel: u32,
    move  frame:   FrameBuffer[u64],
    inout vm:      IbexRealm,
  )
  returns: SharedBytes
  effects: [alloc, fuel, fail[ScanErr]]
  body: {
    if frame.cap < slab.len {
      fail ScanErr.OutputTooSmall(needed: slab.len)
    }
    let ids = frame.writable()
    let n = filter_messages(
      slab: slab,
      channel: channel,
      min_score: 0.5,
      out_ids: out ids,
    )
    let published = frame.publish(count: n)
    return vm.hand_off_buffer(buf: move published)
  }
}
```

**Key deliberate design bets in Beam (Candidate 4):**
1. **Spec-First Item Structure (`params` / `returns` / `effects` / `certify` / `requires` / `ensures` / `body`):** Every top-level function is literally a structured record whose spec header is cleanly separable from its `body`. Humans auditing intent read the header and skip `body`; `laser spec-lock` hashes everything *above* `body:` trivially; autoregressive agents see every constraint before emitting the first token of `body`.
2. **`[T]` for type parameters instead of `<T>`:** Completely eliminates the `<` / `>` lexer & parser ambiguity (zero turbofish `::<T>`, zero `>>` shift conflicts, instant LL(1) parsing).
3. **Mandatory named arguments on multi-argument calls (optional on 1-arg):** Prevents the single commonest silent agent bug in systems code — swapping two `u32` arguments (`offset` vs `len`, `src` vs `dst`, `channel` vs `flags`)!
4. **No semicolons, brace-delimited blocks, explicit `let` (immutable) vs `var` (mutable), explicit `return` / `fail`:** Survives partial edits cleanly (unlike pure indentation), has zero trailing-semicolon return bugs (unlike Rust), and requires explicit parentheses when mixing boolean/bitwise/comparison operators.
5. **One canonical layout (`laser fmt` is lossless and deterministic):** Zero formatting flags, zero alternate spellings.

---

### 6.3 How We Decide Between the Four Syntaxes (Controlled Experiment)

[inferred] Rather than arguing syntax by taste, run a **small, fast, blind 4-arm syntax trial** before locking the parser for Target A:

1. **Fixed semantics, 4 thin grammars:** Write a ~2-page reference card for each of Slate, Rust-Subset, TS-Systems, and Beam, targeting the same 5 representative systems tasks (an `IBSL v1` slab scanner, a generational `Pool<Node>` tree transform, a `FrameBuffer` ping-pong producer, a `tailcall` bytecode dispatch loop, and an effect-handled HTTP request parser with `requires`/`ensures`).
2. **Evaluate on two axes (separating "in-weights prior" from "long-term ceiling"):**
   - **Axis 1 — Blind frontier-agent authoring & repair:** Run fresh subagents given *only* the 2-page syntax card + structured compiler diagnostics. Measure: (a) parse/type/verification pass rate, (b) edit/patch breakage rate (especially indentation corruption on Slate vs. uncanny-valley Rust/TS leaks vs. Beam's named-arg/bracket discipline), (c) wall-clock time and repair turns, and (d) token efficiency.
   - **Axis 2 — Structural ceiling (independent of today's weights):** Parser simplicity (LL(1) / ambiguity count / CST round-trip cleanliness), diff stability under edits, spec-vs-body separability for human audit & `--spec-lock`, and error-detecting redundancy (catching swapped args, precedence bugs, silent mutation).
3. **Decision rule:** Because ccheever explicitly prioritizes **long-term ceiling over current training-weight familiarity**, if Beam (or a hybrid such as **Slate-braced** or **Beam-light**) wins clearly on Axis 2 without a severe authoring cliff on Axis 1 (or with trivial 1-turn recovery via compiler hints), choose the higher-ceiling syntax. Otherwise pick the clean winner across both axes.

---

## 7. Phased Execution Plan

| Phase | Scope | Exit Criterion |
|---|---|---|
| **Phase 0 — Syntax Trial & RFC Lock** | Review this RFC (optionally via `/panel`), run the 4-syntax comparison on the 5 tasks, settle the syntax + memory/effect details into `LLP 0011.000` (spec). | One chosen syntax; panel/human sign-off on core semantics. |
| **Phase 1 — `laserc` Core + Pilot + C11 Backend + Sunfish Cache** | Fresh Rust workspace (`laserc`) with: chosen parser + lossless CST, `TypedIR`, Tier-0 dataflow + Tier-1 DBM/Farkas prover, Pilot checked oracle, C11 `-O3` emitter, machine-wide bounded-LRU Sunfish cache, structured `--json` agent oracle CLI. | 3-arm differential parity (Native `-O3` == ASan/UBSan == Pilot); `< 20 ms` Tier-1 check; `< 100 ms` incremental dev build. |
| **Phase 2 — Target A (`ibex3` Seam & Hot Dispatch Slice)** | Implement `ibex-seam` (`TypedSlab`, `SharedBytes`, `FrameBuffer`, `HostArena`, SIMD ASCII) + `Ptr32`/`tailcall`/`preserve_none` dispatch slice in Laser v2 and link live into `ibex3`. | Hits all Target A bars (§5): `≤ 1.0×` Rust+C runtime, `< 300 ms` clean / `< 100 ms` incr build, `< 20 MiB` cache, `0` interior bounds checks in safe loops. |
| **Phase 3 — Target B (`a2-edge-router` Pure Laser + `ibex3`)** | Add Tier-2 `Arena<T>`/`Pool<T>`/`Handle<T>`, static algebraic effects (`io(net)`, `clock`, `alloc`, `fuel`, `fail`), linear socket/FD resources, and zero-glue `ibex3` embedding; ship `a2-edge-router` with zero Rust host code + DST replay tests. | Hits all Target B bars (§5): `≥ 175k req/s`, `≤ 70 µs` p99, `< 2 s` clean / `< 200 ms` dev incr, `< 50 MiB` cache, `≤ 3.0 MiB` binary, `≤ 9.0 MiB` RSS. |
| **Phase 4 — Tier-2 SMT, Lean 4 Witness Replay & Self-Hosting Gate** | Wire modular Z3/Bitwuzla VCs + Lean 4 witness checker (`--spec-lock`, `laser audit`), evaluate direct dev backend if needed, and decide on self-hosting `laserc` + GPU/Wasm targets. | Zero-`sorry` Lean witness check on Target A kernels; measured proof cost below Rust/Verus. |

---

## 8. Open Questions

1. **Relationship to `.ibx.ts`:** Should `.ibx.ts` remain a separate TS-compatible dialect inside `ibex3` (for zero-Wasm browser `.mjs` kernels), or should `laserc` also accept a thin `.ibx.ts` frontend / `--target js` emitter for pure Tier-1 FDAVS modules?
2. **Hybrid syntax option:** What if the syntax trial shows **Beam's spec-first headers + `[T]` generics + named args** paired with **Slate's light expression style** (or **Rust-Subset's body statements**) beats any pure candidate? We should explicitly allow a clean synthesis after seeing the 4-arm comparison.
3. **Generational `Handle<T>` width:** Should `Handle<T>` default to 64-bit `(idx: u32, gen: u32)` (4B entries, 4B generations — zero ABA risk) with an opt-in `CompactHandle<T>` (`u32`: 20-bit idx + 12-bit gen) for ultra-dense tables?
4. **Concurrency & Shared Memory:** Beyond single-threaded event loops + immutable `Shared<T>`/`SharedBytes`/`TypedSlab` message passing + linear `FrameBuffer` handoff between threads, what exact opt-in atomics/parallel-for primitive does `exact3` / `Exposé` need in Phase 3+?
5. **Cleanup of v0 code in this repo:** Should we keep the archived v0 crates (`crates/laser-*`, `validator/`, `ladder/`, `showcase/`) in git history only (`archive/v0-2026-12-11` tag) and clear the working tree when Phase 1 begins, or build Laser v2 under a clean `v2/` directory until Target A passes?

---

Report only fundamental issues: wrong problem, wrong approach, a load-bearing
assumption that does not hold, a materially simpler design, a constraint that
breaks it. At most five, most serious first. For each: the issue, why it is
fundamental, and what you would do instead.

Also explicitly include a brief directional call (with confidence 0-100) on:
1. Whether the 3-tier memory model + static algebraic effects can actually cover
   Targets A and B without collapsing back into Rust's borrow checker or C's UB.
2. Whether any of the 4 syntax candidates (or a specific synthesis) clearly has the
   highest long-term ceiling for agent authoring & verification.
3. Whether the C11/Clang + Sunfish cache + Pilot strategy can deliver the compile-time,
   disk-space, and speed targets.

Do not report nitpicks, naming, edge cases, or details that implementation will
surface. If you have no fundamental concerns, say so — that is a useful answer.

