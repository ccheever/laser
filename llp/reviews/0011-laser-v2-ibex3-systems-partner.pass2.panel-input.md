# LLP 0011 — panel input (Pass 2 frozen packet)

**Document:** [LLP 0011](../0011-laser-v2-ibex3-systems-partner.rfc.md), Pass 2 draft (2026-12-11, SHA-256 `ea10a2452f2e3bb3328ee43d8a96ada647d698505e6916fdd9867b9cdf9587c2`)
**Date:** 2026-12-11
**Seats asked:** GPT (`codex exec -m gpt-6-astra -c model_reasoning_effort="max" -s read-only`), Claude (`claude -p --model claude-fable-5-1 --effort xhigh --tools ""`), xAI (`grok -p -m grok-4.7 --reasoning-effort xhigh --deny "*"`). `muse` binary is not installed on this host, so the panel sat three per the `panel` skill.
**Method:** `panel` skill; all seats mutually blind; Pass 2 on this exact revised text after Pass 1 directional changes.
**Packet SHA-256:** `ca73a7319d0d482c4d11033672b51a3755583d340aba9e0333f8a7b04684d717`

[observed] The text every seat received, unabridged:

---

IMPORTANT: you have no tools in this session; every tool call will be denied. Review from the text below only.

You are one reviewer on a panel (Pass 2). Do not spawn agents, clone anything, run remote
commands, or edit files. Read only.

Context. This is Pass 2 of the panel review for LLP 0011 (Laser v2 — an agent-native,
cheaply verifiable systems language built to pair with `ibex3`, replacing Rust as the
native lower half of our stack). Pass 1 made significant directional changes (locking
Laws 1-5 lexical exclusivity + zero views across suspension + cage vs. external
placement; replacing dynamic algebraic effect handlers with link/main-bound capability
parameters + an explicit deterministic execution protocol; widening Target A to cover
Tier 2 + object-code tailcall verification + a Lean 4 seam ownership proof; specifying
an `ibex-ts` fork and 2-regime generics; and refining Candidate 4 into Beam-Light).

The revised document under review (LLP 0011, Pass 2 draft) follows verbatim:

---

<a id="llp-0011-laser-v2-ibex3-systems-partner"></a>

# LLP 0011: Laser v2 — An Agent-Native, Verifiable Systems Language Built to Pair with `ibex3`

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Sunfish, Pilot, Interop, Verification
**Author:** Antigravity, requested by ccheever
**Date:** 2026-12-11
**Revision:** 2026-12-11, Pass 1 blind 3-family panel revision (Astra `gpt-6-astra max`, Fable `claude-fable-5-1 xhigh`, Grok `grok-4.7 xhigh`; §9): committed Tier-2 ownership to lexical view exclusivity (Hylo/Austral model) + Tier-0 ban on views escaping returns or crossing suspension points + explicit cage vs. external placement rules; replaced dynamic mid-program algebraic effect handlers with link/`main`-bound capability parameters + explicit deterministic execution/checkpoint protocol; widened Target A to exercise Tier 2 (`.ibc` verifier / `CapTable`), first-class verified cage/tailcall TypedIR ops (with object-code `musttail` verification), and one seam ownership proof; committed Stage-0 compiler to forking/evolving `ibex-ts`'s proven TypedIR + Tier-1 DBM/Farkas prover; separated Tier-1 vs. Tier-2 speed/generics/LTO budgets honestly; tightened the syntax trial to isolate open axes while keeping all four requested candidates plus a Beam-light synthesis.
**Related:** LLP 0000, LLP 0000.000, LLP 0001.017, LLP 0009, LLP 0010, [NOT-DOING](../rules/NOT-DOING.md). Reviews: Pass 1 [input](reviews/0011-laser-v2-ibex3-systems-partner.pass1.panel-input.md), [Astra](reviews/0011-laser-v2-ibex3-systems-partner.pass1.astra.md), [Fable](reviews/0011-laser-v2-ibex3-systems-partner.pass1.fable.md), [Grok](reviews/0011-laser-v2-ibex3-systems-partner.pass1.grok.md).

## Summary

[confirmed] ccheever, 2026-12-11: restart Laser from a clean slate around everything learned from `ibex3` and `.ibx.ts`, archiving v0 (`archive/v0-2026-12-11`) and clearing the old v0 working tree. Laser v2's goal is to be **the systems language built to pair with `ibex3`** — replacing Rust as the native lower half of our stack (`exact3`, `snapback6`, `ibex3` itself, and `Exposé`), while `ibex3` owns dynamic TypeScript/JavaScript, GC application logic, npm packages, and OTA modules.

[inferred] Dropping the v0 goal of replacing TypeScript removes the central conflict of the old design ([LLP 0001.017](0001.017-remaining-design-weaknesses.research.md)): trying to unify a zero-overhead systems language and a GC'd browser language in one surface. Freed from that split, Laser v2 targets six concrete, honestly scoped properties:

1. **High runtime performance with verified safety:** Faster than idiomatic Rust on **Tier-1 flat kernels** (via proof-deleted bounds/overflow checks, sound `restrict` non-aliasing, SIMD, and arena/SoA defaults), and parity with Rust on **Tier-2 systems code** (explicitly accounting for generational-handle checks where not statically discharged) and `ibex3` VM dispatch (verified at the object-code level for real tail calls and `preserve_none`).
2. **Native, zero-glue data sharing with `ibex3`:** First-class support for `ibex3`'s four universal seam primitives (`SharedBytes`, `TypedSlab`, `FrameBuffer`, `OpaqueHandle`), explicit cage vs. external memory placement rules (`HostArena` / `Ptr32<T, Cage>`), and shared fuel/allocation budgets — eliminating `#[repr(C)]` FFI duplication and the Rust+`dispatch.c` split.
3. **Much faster check, edit, and incremental build loops than Rust:** Sub-10 ms/1k-LOC checking and sub-150 ms incremental dev builds via no lifetime solver, no proc-macros, interface-only checking, layout-passed Tier-2 containers (avoiding monomorphization explosions), and per-module content-addressed caching.
4. **10×–100× less disk usage than Cargo across worktrees:** One machine-wide bounded-LRU content-addressed Sunfish cache shared across all repos and worktrees, compact `.lsri` interfaces for dev/check builds (with ThinLTO bitcode confined strictly to explicit release builds and accounted for in the LRU cap), and tiny `30 KiB`–`3 MiB` binaries.
5. **Cheap, boundary-honest formal verification:** Generalizing `.ibx.ts`'s Flat Disjoint-Array Value Semantics (FDAVS) and Tier-1 DBM/Farkas abstract interpreter, while explicitly verifying **seam ownership transitions, cage bounds, and TCB boundaries** (not just inner numeric loops), with modular SMT and async Lean 4 witness validation bound directly to program + contract hashes.
6. **Designed for agents to write, not humans:** Strict local reasoning boundaries, one canonical form, compiler-as-an-oracle JSON queries (`--facts-at`, `--repair-packet`, `--query`), deterministic replay via an explicit runtime execution protocol, and built-in multi-arm differential testing. Humans review specifications, contracts, capability/TCB manifests, tests, and audit reports.

---

## 1. Motivation: What `ibex3` and `.ibx.ts` Proved — and Where They Stopped

[observed] Empirical evidence from `ibex3` (`expo/ibex3`) and `snapback6` (`LLP 5000.028`, `LLP 5000.029`) defines both halves of the opportunity:

- **`ibex3` already solves the JS/TS half:** a `0.87 MiB` stripped runtime sweeping Hermes 21/21 on speed and RSS, with `.ibc` OTA bytecode, C11 AOT (`ibex-aot`), `RealmTemplate` ~33 µs resets, deterministic resumable fuel, capability security (`CapTable`, `lockdown_intrinsics`), and a Lean 4 verified core.
- **`.ibx.ts` proved the Tier-1 verification + C11 pipeline:** one `TypedIR` + pure-Rust Tier-1 DBM/Farkas prover emitting GNU C11 (`-O3 -ffp-contract=off`) achieved `33–66 KiB` binaries, `50–360 ms` verify+compile+link, `0` interior bounds/overflow checks across 45/45 functions on 6 kernels, and beat frontier Go on 4 of 6 Track 1 kernels while matching hand-written C within 1%.
- **Where Rust is the operational drag:** in `ibex3`'s Track 2 hybrid benchmarks (`a1`–`a4`), Ibex Hybrid beat Go on `a2-edge-router` (`175k req/s` vs. `106k`, `70 µs` p99 vs. `172 µs`, `9.1 MiB` RSS vs. `19.6 MiB`), **but** the Rust host layer cost `~30 s` clean builds, `10–16 s` release incremental builds, ~700 LOC of manual seam/host glue, and tens of gigabytes of per-worktree `target/` sprawl. Inside `ibex3`, Rust also forced splitting the hot dispatch loop into `dispatch.c` with `static_assert` layout mirroring because Rust lacks guaranteed `musttail` + `preserve_none`.
- **Where `.ibx.ts` stops:** staying valid Stock-Node TypeScript forces `no-alloc`, `no-indirect`, `as const` pseudo-enums, JS `i53`/bit-op quirks, and zero OS I/O, arenas, pools, or host embedding (confirmed by the 4/4 panel shelving of `snapback6` `LLP 5000.029`).

[inferred] **Thesis:** Keep `ibex3` for JS/TS. **Fork and evolve `crates/ibex-ts`'s proven `TypedIR`, Tier-1 DBM/Farkas verifier, and C11 emitter** into **Laser v2** — a complete, agent-native systems language with real sum types, lexical-exclusivity Tier-2 arenas/pools, link-bound capability rows, and first-class `ibex3` seam and VM-hosting semantics.

---

## 2. Core Semantic Architecture (Syntax-Independent)

[inferred] All syntax candidates in §6 lower to **one canonical `TypedIR`**. Every load-bearing ownership, suspension, placement, and capability rule is fixed here before writing any parser.

### 2.1 Three-Tier Memory & Ownership Transition Model (Zero `'a` Lifetimes, Zero Tracing GC)

[confirmed] ccheever, 2026-12-11: start from the 3-tier memory model (no Rust `'a` lifetime graphs, no general tracing GC).
[inferred] Following Pass 1 panel convergence (Astra #1, Fable #1, Grok #2/#3), the three tiers are closed by **five hard Tier-0 ownership & transition laws**:

| Tier | Constructs | Ownership & Aliasing Rule | Verification & Runtime Cost | Typical Use |
|---|---|---|---|---|
| **Tier 1: Values & Second-Class Views (FDAVS)** | Scalars, flat `record`/`enum` values, `in`/`out`/`inout` slice & struct views, `split(buf, k)`, `ViewBundle` | Views are strictly non-escaping (lexical / call-frame scoped). Pairwise disjointness is enforced statically across writable views (or via a single pre-loop overlap branch). | Pure state-passing arrays (`Except Trap (Ret × OutBufs)`); zero heap model; Tier-1 DBM/Farkas deletes affine bounds & overflow checks. **Beats idiomatic Rust.** | Hot loops, parsers, codecs, crypto, SIMD, `TypedSlab` scans, layout |
| **Tier 2: Linear Owned Resources, Typed Arenas & Generational Pools** | `move` ownership, deterministic `Drop`/`using`, `Arena<T>` (bump / monotonic / dag-arena), `Pool<T>` with compact generational `Handle<T>` (`(idx: u32, gen: u32)`), `Own<T>`, `FrameBuffer<T>` | Explicit allocator capability. **Law 1 (Lexical Exclusivity, Hylo/Austral model):** deriving a view (`in`/`inout`/`out`) from an owned collection locks that collection (read-lock on `in`, exclusive-lock on `inout`/`out`) for the view's exact lexical scope; mutating or moving the owner while locked is a Tier-0 error. | `Arena<T>` is a mathematical array + length; `Pool<T>` access performs a generation load+compare+branch unless discharged by proof. **Parity with Rust where proved; honest gen-check cost otherwise.** | HTTP routers, ASTs, DOM/scene trees, `.ibc` verifier, `CapTable`, sockets, storage engines |
| **Tier 3: Immutable Refcounted Shared Data** | `SharedBytes`, `TypedSlab<T>`, `Shared<T>` | Immutable once frozen/published; atomic refcount; zero concurrent mutation; crosses threads and `ibex3` boundaries zero-copy. | Pure immutable value semantics (`Shared<T>` behaves identically to `T` in specs). | Cross-thread sharing, `ibex3` seam, mmap'd files, snapshots, caches |

**Five Non-Negotiable Ownership & Transition Laws (enforced at Tier 0):**

1. **Law 1 — Lexical exclusivity on derived views (no lifetime solver):** A view derived from an owned `Arena<T>`, `Pool<T>`, `FrameBuffer<T>`, or `Own<T>` locks its parent root for its lexical block. No reference may be stored inside a `record`, `enum`, `Pool`, or returned from a function.
2. **Law 2 — Escaping positions carry values, cursors, or handles — never views:** A parser that scans an HTTP receive buffer returns a value cursor `Span { off: u32, len: u32 }` (or `Handle<T>`) against an owner-held buffer, never a borrowed slice `&'a [u8]`. The Tier-1 prover verifies `off + len <= buf.len` directly from cursor invariants.
3. **Law 3 — Zero views across suspension points (`yield` / async / resumable fuel):** A suspended state-machine frame may contain **only owned values, owned/arena buffers, cursors (`Span`), `Handle<T>`, and immutable Tier-3 `Shared*` values**. Holding any Tier-1 view live across a `yield` or async boundary is a **hard Tier-0 compile error**; the resumed turn re-derives temporary views from its owned buffer. *(Strip-mined fuel checks stay inside one active frame and never escape views.)*
4. **Law 4 — Linear publication & detachment (`FrameBuffer.publish()`):** Calling `frame.publish(used)` consumes the linear `FrameBuffer` writer token (invalidating any derived writable slice via Law 1) and returns an immutable `PublishedBuffer` / `SharedBytes` (or detaches the `ibex3` `ArrayBuffer` view with `byteLength == 0` atomically at the seam). Once published, bytes are strictly read-only until all readers release and the buffer recycles.
5. **Law 5 — Threading falls out structurally:** Linear `move` values are `Send`, immutable Tier-3 `Shared*` values are `Sync`, and shared mutable aliasing does not exist in safe Laser — giving race-free thread-per-core concurrency with zero new borrow-checker theory (explicit atomics/rings live in a narrow `std::sync` boundary).

### 2.2 Capability & Effect Rows + Explicit Deterministic Execution Protocol

[inferred] Following Pass 1 panel convergence (Astra #3, Fable #3, Grok #5), Laser v2 **drops arbitrary mid-program algebraic effect handlers and row-polymorphic handler inference** (which would force indirect evidence passing, monomorphization bloat, or a global solver). Instead, Laser v2 separates **what signatures declare** from **how handlers bind and execute**:

1. **Signature Effect & Capability Manifests (always visible, locally checked):**
   Every function's signature explicitly declares:
   - **Resource & authority capabilities** (passed as static capability parameters, **bound once at `main` or link time**): `alloc(A)`, `io(net)`, `io(fs)`, `clock`, `rng`, `env`. **Zero ambient authority anywhere.**
   - **Typed recoverable errors:** `fail<E>` — compiles directly to a flat tagged return value (`Result`-equivalent, zero exception unwinding).
   - **Compiler-tracked safety & cost facets:** `trap` (omitted when Tier-1/2 proves `no-trap`), `fuel` (builtin cooperative budget checkpoint), `raw` (narrow low-level escape hatch itemized in `laser audit`).
   - **One-shot sans-I/O state machines:** `machine` / `yield<Req, Resp>` — lowers statically to a caller-owned flat byte-backed state machine obeying Law 3 (zero views across `yield`, zero GC closures).
2. **Deterministic Simulation Testing (DST) via Link-Time Binding + Explicit Execution Protocol:**
   Declaring `clock` and `io(net)` makes dependencies visible, **not** deterministic by itself (Astra #3). Laser v2 therefore specifies a small **Deterministic Execution Protocol** (`std::runtime`):
   - **Single deterministic scheduler:** A DST build binds `main` to a seeded simulated runtime (`sim_net`, `sim_clock`, `sim_rng`, `sim_fs`) with a deterministic FIFO/seeded-priority event queue, explicit I/O completion ordering, and deterministic cancellation ordering.
   - **Explicit fuel & allocation charging:** Cooperative `fuel` checkpoints sit on loop back-edges (strip-mined on pure Tier-1 loops) and function calls; every `alloc(A)` charges the realm/request byte cap before committing memory.
   - **Bounded uninterruptible foreign/native calls:** Any `raw` / C FFI call crossing into a fueled context must declare a static cost bound or poll the cooperative budget hook; unbounded C calls are flagged explicitly in `laser audit` as a containment boundary assumption.
   - **Honest crash-domain boundary:** Just like `ibex3` (`LLP 5000.028 §2.2`), Laser safe code prevents logic/memory faults; bugs inside `raw` blocks remain process-fatal and are isolated behind audited boundaries.

### 2.3 First-Class `ibex3` Seam & Explicit Placement Rules

[inferred] Incorporating Grok #3 and Astra #1/#2, Laser v2 enforces a **strict placement distinction** between `ibex3` cage-resident memory and external native memory — **arbitrary Laser stack/arena/mmap memory NEVER becomes a `Ptr32` cage offset**:

| Memory Domain | Representation | Lifetime & GC Rule | Laser Type |
|---|---|---|---|
| **External Immutable Shared** | Native `Arc<[u8]>` / `mmap` outside `ibex3`'s cage | Refcounted; never moves; wrapped in `ibex3` as small in-cage `FLAG_EXTERNAL` header holding a 64-bit pointer | `SharedBytes`, `TypedSlab<T>` (`slab record`) |
| **External Single-Writer Ping-Pong** | External native buffer outside the cage | Linear `publish()` detaches the writer view (`Law 4`); never concurrently mutated across JS and Laser | `FrameBuffer<T>` |
| **Turn-Scoped Host-to-VM Borrow (`HostArena`)** | Either a pinned turn-scoped external `HostArena` slice (referenced via `StringExternalCell` / `FLAG_HOST_ARENA` 64-bit pointer) or cage-allocated nursery cell — **explicitly typed** | Zero-copy during the turn; minor GC / turn-end **copy-on-promotion** copies surviving strings into normal old-gen GC cells before `HostArena` releases deterministically (zero UAF, zero pinning leak) | `HostArenaSlice` / `TurnBorrow` |
| **Cage-Resident VM Heap** | `cage_base + offset32` (`u32`, 8-byte aligned, `< cage_limit`) | Owned exclusively by `ibex-heap` GC; movable at any GC safepoint; validated against `cage_limit` | `Ptr32<T, Cage>` |
| **Capability Resource Handle** | `(id: u32, gen: u32, tag: u16, epoch: u32)` | Generational + partition-epoch fenced in `CapTable`; immediate invalidation on sign-out | `OpaqueHandle<Tag>` |

**First-Class VM-Hosting `TypedIR` Operations (Not Hidden Inside `raw`):**
To keep `ibex3`'s hot dispatcher verifiable rather than burying it inside untrusted `raw` C (Grok #1, #4):
- **Checked Cage Loads/Stores (`cage_load` / `cage_store`):** First-class `TypedIR` operations whose memory safety obligation is an explicit alignment + `offset32 + sizeof(T) <= cage_limit` fact (discharged by Tier-1/2 or checked at the boundary, never unchecked raw pointer arithmetic).
- **First-Class Tail Dispatch (`tailcall` + `@cc(preserve_none)`):** A `TypedIR` terminator requiring identical handler signatures and zero pending `Drop`/cleanup actions in the caller frame. **Object-code verification gate (Grok #4):** C11 `[[clang::musttail]]` is never trusted by itself — `laserc` inspects the compiled object file (`llvm-objdump` / symbol relocations) for every `@must_tail` function and **fails the build** if Clang emitted a non-tail `call`/`bl` or failed to preserve the pinned-register convention!
- **Unified Schema Generation:** Declaring `slab record MessageRow { ... }` guarantees deterministic `IBSL v1` 8-byte-aligned layout AND emits the matching `ibex3` `RegisteredRecordShape`, `.d.ts` view, and Swift/Kotlin/Wasm descriptors from one source.

### 2.4 Sound `restrict`, Arithmetic, & Determinism

- **Sound `restrict` Emission Rule (Fable Call 1, Grok #4):** Emitting C11 `restrict` on aliased pointers is silent UB invisible to ASan. Therefore `laserc` emits `restrict` **ONLY** when:
  1. Pairwise disjointness is established structurally by Tier-0 ownership (distinct local/arena roots or `split()` intervals), **OR**
  2. For FFI/exported buffer parameters, `laserc` emits an explicit runtime entry overlap check branching to a `restrict`-qualified fast path with a non-`restrict` fallback path (or trapping on overlap per the ABI contract).
  3. Until the Lean witness checker lands in Phase 4, CI continuously runs differential builds comparing **checks-elided (`-O3`)** vs. **all-checks-forced** vs. **Pilot oracle** (and production `ibex3` integration modules can pin `--contracts=boundary` with entry checks always on).
- **Three Arithmetic Regimes:**
  1. **Exact-or-trap default integers (`i32`, `u32`, `i64`, `u64`, `usize`):** overflow traps by default (zero C signed-overflow UB), lifting directly into `QF_LIA` for Tier-1/2 check deletion.
  2. **Explicit wrapping & bitwise arithmetic:** `+%`, `-%`, `*%`, `&`, `|`, `^`, `<<`, `>>` lowering to portable unsigned C11 helpers (`QF_BV`).
  3. **Deterministic IEEE-754 floats (`f32`, `f64`):** strict `-ffp-contract=off -fno-fast-math`, canonical quiet NaN at byte-store boundaries, explicit `total_cmp`.
- **Portable SIMD (`v128`):** `u8x16`, `i32x4`, `f32x4`, `f64x2`; target-specific intrinsics (e.g., ARMv8 SHA-256) sit behind `effect raw` with a mandatory pure-Laser scalar oracle tested differentially in `laser test`.

---

## 3. Compiler, Generics, Backends, Compile Speed, & Disk Space

[inferred] Incorporating Pass 1 feedback on release compile time, ThinLTO artifacts, and `ibex-ts` reuse (Astra #4, Fable #2/#4, Grok #4/Call 3):

### 3.1 Stage-0 Implementation: Fork & Evolve `crates/ibex-ts`

- **Do not rewrite the proven core from scratch (Fable #2):** Stage-0 `laserc` forks/reuses the proven architecture and modules of `expo/ibex3`'s `crates/ibex-ts` (`TypedIR`, `verify_t1` DBM/Octagons + Farkas + conditioned struct summaries, `certify_alias`, `repair_packet`, and `emit_c` GNU C11 emitter), stripping out JS/Stock-Node parity constraints and adding Laser v2's parser/CST, Tier-2 lexical-exclusivity checker, `Pool`/`Arena`/`Handle`, capability parameters, `cage_load`/`tailcall`, Pilot checked oracle, and Sunfish cache.
- **Stage-1 self-hosting:** Deferred past Target B; only pursued if measurements justify it.

### 3.2 Generics Policy (How Laser v2 Beats Rust on Build Time)

[inferred] Rust release builds are slow primarily because LLVM optimizes massive trees of monomorphized generics and LTO bitcode (Fable #4, Grok Call 3). Laser v2 adopts an explicit **two-regime generics policy**:
1. **Tier-1 kernels & hot inner loops (`@inline` / `no-alloc`):** Monomorphized per concrete scalar/POD type so Clang `-O3` gets full vectorization and zero abstraction overhead.
2. **Tier-2 containers (`Arena<T>`, `Pool<T>`, `Slab<T>`, `FrameBuffer<T>`, `Map<K, V>`, HTTP/I/O plumbing):** Compiled **once** via **layout-descriptor passing** (`(size, align, drop_fn)` — like Swift witness tables / Zig erased runtime slices), eliminating 80%+ of redundant LLVM IR generation and duplicate `.o` codegen across a workspace.
3. **Zero proc-macros, zero `build.rs` arbitrary execution:** Replaced by bounded, pure, deterministic `comptime` table builders (dead-pruned from output binaries).

### 3.3 Backend & Build Latency Strategy (Honest Definitions)

Every build-time bar below separates **Laser-code clean** (rebuilding all Laser modules against a pinned, prebuilt/cached `ibex3` static archive) from **full-world cold** (rebuilding `ibex3` itself from source).

| Mode | Pipeline | Target Latency | Notes |
|---|---|---|---|
| **`laser check`** | Parse → Type/Law/Cap Check → `TypedIR` → Tier-0 + Tier-1 DBM/Farkas | `< 10 ms` / 1k LOC | Never invokes Clang; all diagnostics + repair packets in one pass |
| **`laser test` (Oracle)** | `TypedIR` → **Pilot** checked interpreter (every check forced ON) | `< 30 ms` cold | Independent oracle + `< 50 ms` PBT falsification |
| **`laser build --dev`** | Per-module content-addressed C11 → `clang -O0` + `lld`/`mold` (only changed modules recompiled) | `< 150 ms` incremental | Zero ThinLTO bitcode in dev mode; ASan/UBSan ready |
| **`laser build --release`** | Per-module C11 (`restrict`, pre-loop guards, `musttail` + objdump check) → `clang -O3 -ffp-contract=off` (optional `--lto=thin` only when requested or on final app link) | `< 300 ms` Target A clean; `< 2 s` Target B Laser-clean (no full `ibex3` rebuild) | Measure non-LTO vs. ThinLTO separately; ThinLTO across Laser↔`ibex3` only when profiled to pay for its build/cache cost |

**Explicit Escape-Hatch Trigger for a Direct Dev Backend (e.g., QBE or custom arm64/x64 emitter):**
Triggered **if and only if** either (a) cached module-level Clang `-O0` + `lld` misses `< 150 ms` incremental on Target B, **or** (b) pinned Clang fails the object-code `@must_tail` / `preserve_none` verification gate on Target A (Grok #4).

### 3.4 Sunfish Disk-Space Architecture (Accounting Honestly for LTO)

- **One machine-wide deduplicated cache (`$LASER_CACHE_DIR`, default `~/.cache/laser/sunfish`):** Shared across all repos and all git worktrees via BLAKE3 hashes of normalized `TypedIR` (comments/whitespace stripped; private body edits preserve public `.lsri` interface hash). Workspace output dirs hold only hardlinks/reflinks to final binaries (**zero per-worktree `target/` sprawl**).
- **Strict artifact separation:**
  - **Check / Dev cache:** Tiny binary `.lsri` interfaces (kilobytes) + plain `.o` objects (zero LLVM bitcode).
  - **Release LTO cache (opt-in `--lto=thin`):** ThinLTO bitcode objects are stored strictly in a separate bounded LRU partition so release builds never silently re-create Cargo's disk explosion.
- **Hard bounded LRU cap:** Default **`2 GiB` machine-wide** (configurable), auto-evicting cold `.o`, bitcode, and proof artifacts.
- **Build-minimal-first rule (Astra #4):** Implement flat content-addressed module caching in Phase 1; let real Target A/B cache measurements drive finer-grained item caching or ThinLTO partitioning.

---

## 4. Verification, Explicit TCB Ledger, & Agent-Native Tooling

[inferred] Addressing Astra #2 and Grok #1, every audit report explicitly separates **what is proved**, **what is runtime-checked**, and **what sits in the Trusted Computing Base (TCB)**:

### 4.1 Explicit Five-Edge TCB Ledger (Printed by `laser audit`)

| Edge | Phase 1–2 Assurance | Phase 4 Target Assurance |
|---|---|---|
| **1. Source → `TypedIR`** | Deterministic CST parser + Tier-0 ownership/law checker + Pilot oracle | Same + differential fuzzing |
| **2. `TypedIR` → Safety & Contracts** | Tier-0 dataflow (`< 5 ms`) + Tier-1 DBM/Octagons/Farkas (`< 20 ms`) + opt-in Tier-2 SMT (`< 100 ms`) | Lean 4 natively-compiled witness checker validating `TypedIR` + contract + witness hashes (removes `verify_t1` and Z3 from release TCB) |
| **3. `TypedIR` → C11 Emitter & Runtime Header** | **Trusted in Phase 1–3** (explicitly labeled!); mitigated by 3-arm differential parity (Native `-O3` == ASan/UBSan == Pilot) + CBMC zero-UB proof of the tiny runtime header (`laser_rt.h`) | Independent Core-C lift-back validator + CBMC-proved header pinned by SHA-256 |
| **4. C11 → Machine Code** | **Trusted Clang** + **mandatory object-code check for `@must_tail` / `preserve_none`** + ASan/UBSan fuzzing | Optional CompCert oracle on Core-C kernels / async bounded Alive2 |
| **5. Seam & `raw` Boundaries** | Explicit `raw` line count + **Target A seam ownership proof** (Lean 4 model of `FrameBuffer` publish/detach + `HostArena` copy-on-promotion + `Ptr32` cage bounds) | Machine-checked boundary certificates with every runtime assumption enumerated |

### 4.2 Agent-Oracle CLI (All Diagnostics in One Pass, Zero Fail-Fast)

- `laser check --json` — all type, Law 1–5 ownership, capability, and T0/T1 findings with exact spans and concrete fix hints.
- `laser verify --explain --json` — structured `RepairPacket` with exact failing site, minimized runnable counterexample (from `< 50 ms` Pilot PBT falsification), and automatic bug vs. weak-invariant classification.
- `laser query facts <file>:<line>:<col>` — exact DBM intervals, relational facts, and active view locks at that line.
- `laser query layout <Type>` — `sizeof`, `alignof`, field offsets, `IBSL v1` stride, and `ibex3` `ShapeId`.
- `laser query checks <fn>` — every remaining runtime bounds, overflow, or generation check in a function (so optimization targets real bottlenecks).
- `laser test` — automatic **3-arm differential parity**: (1) Native `-O3` (proved checks elided), (2) Native ASan/UBSan (all checks forced on), (3) Pilot checked interpreter.
- `laser spec-lock` — hashes public signatures, capability/effect rows, `requires`/`ensures`, and certified facets so repairing/optimizing agents cannot weaken specs or introduce `raw`/`io`.
- `laser audit` — human-reviewable summary: specs, capability manifest, `raw` trusted line count, 5-edge TCB ledger, proof coverage across boundaries, binary size, and benchmark numbers.

---

## 5. Concrete Prove-It Targets (Target A → Target B)

[confirmed] ccheever, 2026-12-11: execute Target A first, then Target B.
[inferred] Revised per Pass 1 panel (Astra #2/#4, Fable #2, Grok #1/#4) so Target A exercises **all three memory tiers, real object-code `musttail`, and one seam ownership proof** — not just easy Tier-1 loops.

### Target A: Three Real `ibex3` Subsystems Covering Tiers 1, 2, & 3

1. **A1 — `ibex-seam` (`TypedSlab` `IBSL v1` + SIMD ASCII + `FrameBuffer` ping-pong + `HostArena` bridge):** Exercises Tier-1 FDAVS, `slab record`, linear `FrameBuffer.publish()` (Law 4), `v128` SIMD, and Tier-3 `SharedBytes`.
2. **A2 — `ibex3` `.ibc` Bytecode Loader/Verifier & Realm `CapTable` (Tier-2 Prove-It!):** Exercises Tier-2 `Arena`/`Pool`/`Handle<T>`, Law 1 lexical exclusivity, Law 2 cursor returns (`Span`), layout-passed generic containers, and `fail<VerifyErr>` — proving Tier 2 works *before* Phase 3!
3. **A3 — Core `ibex3` Bytecode Dispatch Slice + SIMD JSON/UTF-8 Leaf:** Exercises first-class checked `cage_load`/`cage_store` (`Ptr32<T, Cage>`), `tailcall` + `@cc(preserve_none)` verified by **object-code inspection**, and shared fuel accounting.

**Target A exit bars (measured head-to-head against current Rust+C `ibex3`):**
- **Runtime:** Parity (`≤ 1.0×` current Rust+C `ibex3`) on dispatch & verifier; `≤ 1.0×` (stretch `≤ 0.90×`) on `ibex-seam` + SIMD leaves. (Any cross-boundary LTO speedup is measured separately from non-LTO builds.)
- **Compile time (measured separately):** Check `< 10 ms`/1k LOC; incremental dev build `< 100 ms`; clean Laser-only build of Target A `< 300 ms` (against pinned/cached `ibex3`).
- **Disk usage:** `< 20 MiB` Sunfish cache for Target A (non-LTO) + LTO partition size reported honestly.
- **Binary size:** `≤ 1.0×` current stripped size.
- **Verification & TCB:** `100%` of affine Tier-1 loops achieve `0` interior bounds/overflow checks; **zero** non-tail calls in A3 object code (`llvm-objdump` gate); **one Lean 4 seam ownership proof** covering `FrameBuffer` publish/detach + `HostArena` copy-on-promotion + `Ptr32` cage bounds; explicit `raw` line count lower than current Rust `unsafe` + `dispatch.c` lines; 3-arm parity + ASan/UBSan 100% green.

### Target B: Complete Zero-Rust-Glue Laser v2 + `ibex3` Hybrid App (`a2-edge-router`)

Replace the ~700 LOC Rust host + `.ibx.ts` kernel split of `ibex3`'s **`a2-edge-router`** (signed HTTP/1.1 keep-alive router running fuel-sandboxed tenant TypeScript policy rules on `ibex-vm`/`ibex-aot`) with a **pure Laser v2 + `ibex3` application** (zero Rust host code):
- Exercises sans-I/O keep-alive HTTP parsing obeying Laws 2 & 3 (`NeedMore` + `Span` cursors, owned connection receive buffers in `Pool<Conn>`, zero views across suspension), linear socket/FD resources, link-bound capabilities (`io(net)`, `clock`, `alloc`, `fuel`), and **end-to-end DST replay, cancellation, fuel exhaustion, and OOM containment tests**.

**Target B exit bars (head-to-head against Go and Rust-Ibex-Hybrid in `ibex3` `LLP 0020.024`):**
- **Runtime:** `≥ 175k req/s`, `≤ 70 µs` p99 (beating Go's `106k req/s` / `172 µs` p99 and matching/beating Rust-Ibex-Hybrid).
- **Build time (Laser-clean against pinned/cached `ibex3`):** `< 2 s` clean release build (`-O3`, non-LTO; ThinLTO time measured and reported separately), `< 200 ms` dev incremental rebuild (vs. `~30 s` clean / `10–16 s` release incremental in Rust-Ibex-Hybrid).
- **Disk usage:** `< 50 MiB` shared Sunfish cache across worktrees (LTO partition reported separately if enabled).
- **Binary size & RSS:** `≤ 3.0 MiB` stripped binary, `≤ 9.0 MiB` peak RSS.
- **Agent authoring & DST:** Blind frontier agent trial measures fewer repair turns and lower wall-clock time than Rust-Ibex-Hybrid; 100% bit-identical deterministic replay across simulated network faults, client disconnects, and tenant fuel/OOM kills.

---

## 6. Syntax Exploration: Four Candidate Surfaces + Beam-Light Synthesis

[confirmed] ccheever, 2026-12-11: compare **Slate** (Contract-Slate-inspired: Pythonic indentation + TS types), **Rust-Subset**, **TS-Systems**, and a **4th long-term-ceiling candidate (Beam)**, prioritizing highest long-term ceiling over current LLM training-weight familiarity.

[inferred] **Pass 1 panel insight on the 4th candidate & trial design (Astra Call 2, Fable #5/Call 2, Grok Call 2):**
- All three seats independently endorsed **Beam's structural ceiling wins**: (1) spec-first structured headers cleanly separable from `body` for human audit and `--spec-lock`, (2) brace-delimited blocks (resilient to agent line-range patches, unlike pure indentation), (3) explicit modes (`in`/`out`/`inout`/`move`) and explicit `return`/`fail`, and (4) mandatory parentheses across mixed operator precedence classes.
- Two concrete fixes caught by Fable on Pass 1's Beam draft:
  1. **Square brackets `[T]` vs. indexing `arr[i]` collision:** In Pass 1's Beam sample, `[...]` appeared both as type args (`SlabView[MessageRow]`), effect lists (`[fuel]`), and array indexing (`out_ids[count]`) — creating the exact parser ambiguity Scala had to solve by changing indexing to `(...)`! **Fix in Beam-light:** either reserve `[T]` for generics and spell indexing `out_ids.at(count)` / `out_ids.set(count, v)`, **or** keep `<T>` for generics (disambiguated cleanly by LL(1) type-position grammar — no turbofish because expressions don't take bare `<T>` without a keyword/call) and keep `out_ids[count]` for indexing. Isolate this cleanly in the trial!
  2. **Named-argument policy:** Mandatory named arguments on *every* multi-arg call taxes tight math/kernel calls (`clamp(x, 0, 255)`). Narrow the rule in Beam-light to **mandatory named arguments for adjacent same-type parameters (e.g., `(off: u32, len: u32)`) or calls with `≥ 4` parameters**, where the silent swap hazard actually lives!

### 6.1 Side-by-Side Comparison (Updated to Reflect Settled Pass-1 Semantics)

All five snippets below express the **exact same `TypedIR`** (including lexical view exclusivity, link-bound capabilities `alloc`/`fuel`, `fail<ScanErr>`, and linear `FrameBuffer.publish()`):

#### Candidate 1: **Slate** (Contract-Slate-inspired: indentation + TS type syntax)

```text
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
  caps fuel
  requires outIds.len >= slab.len
  ensures result <= slab.len
  let count: u32 = 0
  for i in 0..slab.len
    invariant count <= i
    let row = slab.at(i)
    if (row.channelId == channel) && (row.score >= minScore)
      outIds[count] = row.id
      count += 1
  return count

fn publishBatch(
  in slab: SlabView<MessageRow>,
  channel: u32,
  move frame: FrameBuffer<u64>,
  inout vm: IbexRealm,
) -> SharedBytes
  caps alloc, fuel, fail<ScanErr>
  if frame.cap < slab.len
    fail ScanErr.OutputTooSmall(slab.len)
  let n: u32 = 0
  using ids = frame.writable()          // Law 1: locks `frame` for this block
    n = filterMessages(slab, channel, 0.5, out ids)
  let published = frame.publish(n)      // Law 4: `frame` unlocked, now linearly moved
  return vm.handOffBuffer(move published)
```

#### Candidate 2: **Rust-Subset** (Pruned, regular Rust — no `'a`, no turbofish, no macros)

```rust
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
    caps fuel
    requires out_ids.len >= slab.len
    ensures result <= slab.len
{
    let mut count: u32 = 0;
    for i in 0..slab.len
        invariant count <= i
    {
        let row = slab.at(i);
        if (row.channel_id == channel) && (row.score >= min_score) {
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
    caps alloc, fuel, fail<ScanErr>
{
    if frame.cap < slab.len {
        fail ScanErr::OutputTooSmall { needed: slab.len };
    }
    let mut n: u32 = 0;
    {
        let ids = frame.writable();
        n = filter_messages(slab, channel, 0.5, out ids);
    }
    let published = frame.publish(n);
    return vm.hand_off_buffer(move published);
}
```

#### Candidate 3: **TS-Systems** (TypeScript-flavored systems syntax extending `.ibx.ts`)

```ts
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
  caps(fuel)
  requires(outIds.length >= slab.length)
  ensures((r) => r <= slab.length)
{
  let count: u32 = 0;
  for (let i: u32 = 0; i < slab.length; i += 1)
    invariant(count <= i)
  {
    const row = slab.at(i);
    if ((row.channelId === channel) && (row.score >= minScore)) {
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
  caps(alloc, fuel, fail<ScanErr>)
{
  if (frame.cap < slab.length) {
    fail ScanErr.OutputTooSmall(slab.length);
  }
  let n: u32 = 0;
  {
    const ids = frame.writable();
    n = filterMessages(slab, channel, 0.5, out(ids));
  }
  const published = frame.publish(n);
  return vm.handOffBuffer(move(published));
}
```

#### Candidate 4: **Beam-Light** (Braced, Spec-First Canonical Agent-Native Syntax — refined from Pass 1)

```text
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

fn filter_messages(
  in  slab:      SlabView[MessageRow],
  in  channel:   u32,
  in  min_score: f64,
  out out_ids:   Slice[u64],
) -> u32
  caps:     fuel
  certify:  no_alloc, bounds_eliminated, no_trap
  requires: out_ids.len >= slab.len
  ensures:  result <= slab.len
{
  var count: u32 = 0
  for i in 0 .. slab.len {
    invariant count <= i
    let row = slab.at(i)
    if (row.channel_id == channel) && (row.score >= min_score) {
      out_ids.set(count, row.id)        // zero `[T]` vs `[i]` parser collision!
      count += 1
    }
  }
  return count
}

fn publish_batch(
  in    slab:    SlabView[MessageRow],
  in    channel: u32,
  move  frame:   FrameBuffer[u64],
  inout vm:      IbexRealm,
) -> SharedBytes
  caps: alloc, fuel, fail[ScanErr]
{
  if frame.cap < slab.len {
    fail ScanErr.OutputTooSmall(needed: slab.len)
  }
  var n: u32 = 0
  with ids = frame.writable() {         // Law 1: explicit lexical lock block
    n = filter_messages(
      slab: slab,
      channel: channel,
      min_score: 0.5,
      out_ids: out ids,                 // named args required for >=4 params or adjacent same-type params
    )
  }
  let published = frame.publish(n)
  return vm.hand_off_buffer(move published)
}
```

*(Note how explicit `with ids = frame.writable() { ... }` in Beam-Light and `using` in Slate make Law 1's lexical exclusivity visually obvious to both agents and humans — when the block closes, `frame` is unlocked and ready for `frame.publish(n)`!)*

### 6.2 Fast, Attributable Syntax Trial (Phase 0 — Without Building 4 Full Compilers)

[inferred] Addressing Fable #5 (don't spend weeks building 4 full parsers before Phase 1), Phase 0 runs a **fast, 2-day paper + lightweight-parser trial** before locking the single canonical parser:

1. **Part A — Compare all 4 requested families on 5 concrete systems tasks** (`IBSL v1` slab scan, generational `Pool<Node>` transform, `FrameBuffer` publish, `tailcall` bytecode dispatch, sans-I/O HTTP keep-alive parser) using a 2-page syntax card per arm and blind frontier subagents, measuring:
   - Authoring accuracy, patch/edit survival (specifically testing multi-edit indentation breakage on Slate vs. uncanny-valley leaks on Rust/TS vs. Beam-Light's explicit spec headers), and repair turns.
   - Structural ceiling metrics: grammar ambiguity count (LL(1) conflicts), `--spec-lock` header separability, diff cleanliness, and silent argument-swap prevention.
2. **Part B — Controlled A/B on the two sharpest isolated axes** (between Rust-Subset and Beam-Light):
   - Axis X: `Type[T]` + `.at(i)`/`.set(i, v)` vs. `Type<T>` + `buf[i]`.
   - Axis Y: named args required on adjacent same-type / `≥ 4`-param calls vs. positional calls.
3. **Reversibility:** Because every surface lowers to the exact same `TypedIR` and `laser fmt` is lossless over a CST, early syntax refinements before 1.0 remain mechanically migratable via `laser fmt --canonical`.

---

## 7. Phased Execution Plan

| Phase | Scope | Exit Criterion |
|---|---|---|
| **Phase 0 — Syntax Trial & Spec Lock** | Pass 2 panel verification of this RFC; run the fast 4-candidate + isolated-axis syntax trial (§6.2); lock syntax + `TypedIR` + Laws 1–5 into `LLP 0011.000` (spec). | One chosen syntax; settled `LLP 0011.000` spec. |
| **Phase 1 — Vertical Slice (`laserc` Fork + Pilot + C11 + Minimal Sunfish)** | Fork `crates/ibex-ts` core into fresh `laserc` workspace; wire chosen CST parser, Tier-0 Laws 1–5 checker, Tier-1 DBM/Farkas prover, Pilot checked oracle, C11 emitter (sound `restrict` + `laser_rt.h`), minimal content-addressed `.o` cache, and `--json` agent oracle CLI. | 3-arm parity (Native `-O3` == ASan/UBSan == Pilot); `< 10 ms`/1k LOC check; `< 150 ms` dev incremental; CBMC clean on `laser_rt.h`. |
| **Phase 2 — Target A (`ibex-seam` + `.ibc` Verifier/`CapTable` + Dispatch Slice)** | Ship A1 (Tier-1/3 seam + SIMD), A2 (Tier-2 `Arena`/`Pool`/`Handle` + layout-passed containers), and A3 (verified `cage_load`/`cage_store` + object-code-checked `tailcall`/`preserve_none`) linked live into `ibex3` + Lean 4 seam ownership proof. | Hits all Target A bars (§5): runtime parity, `< 300 ms` Laser-clean / `< 100 ms` dev incr, `< 20 MiB` cache, `0` non-tail calls in object code, seam ownership proof green. |
| **Phase 3 — Target B (`a2-edge-router` Pure Laser + `ibex3` + DST)** | Add `std::runtime` deterministic execution protocol, linear socket/FD resources, sans-I/O keep-alive HTTP parser, and zero-glue `ibex3` embedding; ship `a2-edge-router` with zero Rust host code + full DST cancellation/fuel/OOM replay suite. | Hits all Target B bars (§5): `≥ 175k req/s`, `≤ 70 µs` p99, `< 2 s` Laser-clean release / `< 200 ms` dev incr, `< 50 MiB` cache, `≤ 3.0 MiB` binary, `≤ 9.0 MiB` RSS. |
| **Phase 4 — Tier-2 SMT, Lean 4 Witness Replay & Evaluation** | Wire modular Z3/Bitwuzla VCs + Lean 4 natively-compiled witness checker bound to `TypedIR`/contract hashes (`laser audit` TCB shrinkage); evaluate direct dev backend (if triggered), Wasm/MSL targets, and self-hosting. | Zero-`sorry` Lean witness validation on Target A kernels; measured proof cost below Rust/Verus. |

---

## 8. Open Questions

1. **Relationship to `.ibx.ts`:** Keep `.ibx.ts` inside `ibex3` for zero-Wasm browser `.mjs` kernels, or eventually feed `.ibx.ts` as a thin frontend onto `laserc`'s shared `TypedIR`? (Deferred until Target A lands so neither repo blocks the other.)
2. **Generational `Handle<T>` width:** Default to 64-bit `(idx: u32, gen: u32)` (zero ABA risk) with opt-in `CompactHandle<T>` (`u32`: 20-bit idx + 12-bit gen) for ultra-dense tables.
3. **Cross-boundary ThinLTO vs. static archive linking:** Measure actual throughput delta vs. build-time and disk-cache cost on Target A before deciding whether ThinLTO across `ibex-aot` ↔ Laser is default-on or release-opt-in.
4. **Target A2 exact `ibex3` boundary:** Confirm whether `.ibc` bytecode loader+verifier or `CapTable`+`ShapeTable` is the cleanest first Tier-2 integration seam inside `ibex3`.

---

## 9. Pass 1 Panel Review & Disposition (2026-12-11)

[observed] Three seats sat blind on Pass 1 (`Astra` `gpt-6-astra max`, `Fable` `claude-fable-5-1 xhigh`, `Grok` `grok-4.7 xhigh`; `muse` unavailable on host). All three endorsed the systems-partner restart (`ibex3` for JS/TS, Laser v2 for native systems) and converged on five fundamental revisions, all applied in this draft:

| # | Pass 1 Finding | Seats | Disposition in Pass 2 Draft |
|---|---|---|---|
| **1** | **Tier-2 ownership, view-escaping, suspension (`yield`/async), and cage placement rules were unspecified** — risking a stealth borrow checker or UAF/UB under schedule pressure. | **3/3 unanimous** (Astra #1, Fable #1, Grok #2/#3) | **Adopted (§2.1, §2.3):** Locked Laws 1–5 (Hylo/Austral lexical view exclusivity, escaping cursors/handles only, Tier-0 ban on views across suspension points, linear `FrameBuffer.publish()`, explicit cage `Ptr32` vs. external `HostArena`/descriptor placement). |
| **2** | **Dynamic mid-program algebraic effect handlers duplicate capability parameters and risk codegen bloat/solvers; effect rows alone do not give DST or bounded native builtins.** | **3/3 unanimous** (Astra #3, Fable #3, Grok #5) | **Adopted (§2.2):** Replaced arbitrary mid-program handlers with link/`main`-bound static capability parameters + flat `fail<E>` returns + `machine`/`yield` state machines + explicit `std::runtime` deterministic scheduling, cancellation, and fuel/foreign-call protocol. |
| **3** | **Target A didn't test Tier 2 or boundary verification; `musttail` C attributes and `restrict` can silently miscompile or introduce UB; `ibex-ts` fork vs. rewrite was silent.** | **3/3 unanimous** (Astra #2, Fable #2/Call 1, Grok #1/#4) | **Adopted (§2.3, §2.4, §3.1, §4.1, §5):** Added A2 (`.ibc` verifier + `CapTable` Tier-2 slice), promoted `cage_load`/`tailcall` to first-class checked `TypedIR` ops with mandatory **object-code `llvm-objdump` tailcall verification**, added a Lean 4 seam ownership proof + explicit 5-edge TCB ledger, locked sound `restrict` emission, and explicitly chose to fork/evolve `crates/ibex-ts`. |
| **4** | **Release compile times and ThinLTO disk/cache budgets borrowed Rust's LLVM bottleneck without defining generics policy or "clean build" scope; Tier-2 runtime parity vs. Tier-1 wins were conflated.** | **3/3 unanimous** (Astra #4, Fable #4, Grok Call 3) | **Adopted (§2.1, §3.2–3.4, §5):** Adopted 2-regime generics (monomorphized Tier-1 kernels, layout-passed single-compiled Tier-2 containers), defined "Laser-clean" vs. full-world builds, separated non-LTO dev/release cache from opt-in ThinLTO bitcode LRU partition, and separated Tier-1 check-deleted speed gains from honest Tier-2 parity expectations. |
| **5** | **Beam's `[T]` syntax collided with `arr[i]` indexing; mandatory named args on every multi-arg call hurt hot kernels; 4 full parsers in Phase 0 would stall Phase 1.** | **2/3 + Fable #5** (Fable #5/Call 2, Astra Call 2, Grok Call 2) | **Adopted (§6):** Refined Candidate 4 to **Beam-Light** (`.at`/`.set` eliminating `[T]`/`[i]` collision, explicit `with` lexical lock blocks, named args narrowed to adjacent same-type / `≥ 4`-param calls), kept all 4 user-requested candidates in a fast 2-day paper/card trial + isolated A/B on `[T]` vs. `<T>` and named args. |

---

Report only remaining fundamental issues (wrong problem, wrong approach, a load-bearing
assumption that still does not hold, a new contradiction introduced by the Pass 1
revision, or a constraint that breaks it). At most five, most serious first. For each:
the issue, why it is fundamental, and what you would do instead.

Do not report nitpicks, naming, edge cases, or details that implementation will surface.
If you have no remaining fundamental concerns and believe the RFC is ready to lock and
start Phase 0/1 implementation, say so explicitly — that is a very useful answer.

Also state a final directional verdict ("ready" / "ready with minor fixes" / "not ready")
and your confidence (0-100).

