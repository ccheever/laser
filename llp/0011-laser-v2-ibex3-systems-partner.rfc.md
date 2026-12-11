<a id="llp-0011-laser-v2-ibex3-systems-partner"></a>

# LLP 0011: Laser v2 — An Agent-Native, Verifiable Systems Language Built to Pair with `ibex3`

**Type:** RFC
**Status:** Active
**Systems:** Language, Compiler, Sunfish, Pilot, Interop, Verification
**Author:** Antigravity, requested by ccheever
**Date:** 2026-12-11
**Revision:** 2026-12-11, ratified into `llp/foundation/` at ccheever's request after Phase 1 + Phase 2 (Target A0–A3) verification; previously finalized after two blind 3-family panel passes (Astra `gpt-6-astra max`, Fable `claude-fable-5-1 xhigh`, Grok `grok-4.7 xhigh`; §9) **and refined with empirical findings from the 10-language study ([LLP 0012](0012-laser-v2-prior-art-synthesis.research.md)) and 22-paper literature review ([LLP 0013](0013-laser-v2-foundational-papers-guide.research.md))**: formalized the 3-level privilege lattice + 6 ownership spec guards (`ViewBundle` strictly 2nd-class, `(in, inout)` conflict rules, no-CoW Tier-2, 2-word slices, `no_gc` as upper-bound privilege cap, `HostArenaLease` byte budgeting); added Flux strong/weak mode refinements + BMS `forall` linter + `SAT_A` lowering + Miné `UnclosedOctagon`/`ClosedOctagon` newtype packing; added Alive2 C11 emission rules (`-fno-strict-aliasing`, zero-init aggregates/padding, strict ANF `TypedIR`, TU bundling before ThinLTO, cooperating Core-C lift-back map); upgraded A3 `musttail` gate to require Clang ≥ 19 + `-Werror=unknown-attributes` + callee-saved prefix + strict `may_gc` `musttail` outlining + zero-stack-frame golden; specified CloudBuild→Cloud-Shake Sunfish with decoupled `.lsri`/`.o` and `GAP-11`-immune callee hashing; named flat Copy-and-Patch over `TypedIR` as the dev-backend escape hatch; added the exact 12 `v128` + 4 `u64` SIMD primitives, Immix chunked arenas, FDB `buggify`+swarm+`assert_sometimes!` DST, Hazelnut `Hole`/`ErrorWrap` total elaboration, and AutoVerus/AlphaVerus priority-ordered `RepairPacket` + termination/vacuity checks.
**Related:** LLP 0000, LLP 0000.000, LLP 0001.017, LLP 0009, LLP 0010, LLP 0011.000, LLP 0012, LLP 0013, [NOT-DOING](../rules/NOT-DOING.md). Reviews: Pass 1 [input](reviews/0011-laser-v2-ibex3-systems-partner.pass1.panel-input.md), [Astra](reviews/0011-laser-v2-ibex3-systems-partner.pass1.astra.md), [Fable](reviews/0011-laser-v2-ibex3-systems-partner.pass1.fable.md), [Grok](reviews/0011-laser-v2-ibex3-systems-partner.pass1.grok.md); Pass 2 [input](reviews/0011-laser-v2-ibex3-systems-partner.pass2.panel-input.md), [Astra](reviews/0011-laser-v2-ibex3-systems-partner.pass2.astra.md), [Fable](reviews/0011-laser-v2-ibex3-systems-partner.pass2.fable.md), [Grok](reviews/0011-laser-v2-ibex3-systems-partner.pass2.grok.md).

## Summary

[confirmed] ccheever, 2026-12-11: restart Laser from a clean slate around everything learned from `ibex3` and `.ibx.ts`, archiving v0 (`archive/v0-2026-12-11`) and clearing the old v0 working tree. Laser v2's goal is to be **the systems language built to pair with `ibex3`** — replacing Rust as the native lower half of our stack (`exact3`, `snapback6`, `ibex3` itself, and `Exposé`), while `ibex3` owns dynamic TypeScript/JavaScript, GC application logic, npm packages, and OTA modules.

[confirmed] ccheever, 2026-12-11 (ratified into `llp/foundation/`): Dropping the v0 goal of replacing TypeScript removes the central conflict of the old design ([LLP 0001.017](0001.017-remaining-design-weaknesses.research.md)): trying to unify a zero-overhead systems language and a GC'd browser language in one surface. Freed from that split, Laser v2 targets six concrete, honestly scoped properties:

1. **High runtime performance with verified safety:** Faster than idiomatic Rust on **Tier-1 flat kernels** (via proof-deleted bounds/overflow checks, sound `restrict` non-aliasing, SIMD, and arena/SoA defaults), and parity with Rust on **Tier-2 systems code** (explicitly accounting for generational-handle checks where not statically discharged) and `ibex3` VM dispatch (verified at LLVM-IR + pinned-triple disassembly for real tail calls and `preserve_none`).
2. **Native, zero-glue data sharing with `ibex3`:** First-class support for `ibex3`'s four universal seam primitives (`SharedBytes`, `TypedSlab`, `FrameBuffer`, `OpaqueHandle`), GC-safe `no_gc`-scoped `Ptr32<T, Cage>` access, linear `HostArenaLease` tokens across resumable fuel suspension, and shared fuel/allocation budgets — emitting bindings for TS, Rust, Swift, Kotlin, and Wasm from one schema source.
3. **Much faster check, edit, and incremental build loops than Rust:** Sub-10 ms/1k-LOC checking and sub-150 ms incremental dev builds via no lifetime solver, no proc-macros, strict acyclic module graph (Go/Roc-style no wildcard imports), interface-only checking, layout-passed Tier-2 containers, and per-module content-addressed caching.
4. **10×–100× less disk usage than Cargo across worktrees:** One machine-wide bounded-LRU content-addressed Sunfish cache shared across all repos and worktrees, compact `.lsri` interfaces for dev/check builds (with ThinLTO bitcode confined strictly to an opt-in release partition inside the LRU cap), and tiny `30 KiB`–`3 MiB` binaries.
5. **Cheap, boundary-honest formal verification:** Generalizing `.ibx.ts`'s Flat Disjoint-Array Value Semantics (FDAVS) and SPARK-Silver-style Tier-1 DBM/Farkas check deletion, paired with an executable lockstep seam state machine (Target A) and hash-bound Lean 4 witness checking (Phase 4), with every trusted edge explicitly enumerated in `laser audit`.
6. **Designed for agents to write, not humans:** Strict local reasoning boundaries, one canonical form, compiler-as-an-oracle JSON queries (`--facts-at`, `--repair-packet`, `--query`), deterministic replay via one unified non-blocking scheduler protocol, and built-in multi-arm differential testing. Humans review specifications, contracts, capability/TCB manifests, tests, and audit reports.

---

## 1. Motivation: What `ibex3` and `.ibx.ts` Proved — and Where They Stopped

[observed] Empirical evidence from `ibex3` (`expo/ibex3`) and `snapback6` (`LLP 5000.028`, `LLP 5000.029`) defines both halves of the opportunity:

- **`ibex3` already solves the JS/TS half:** a `0.87 MiB` stripped runtime sweeping Hermes 21/21 on speed and RSS, with `.ibc` OTA bytecode, C11 AOT (`ibex-aot`), `RealmTemplate` ~33 µs resets, deterministic resumable fuel, capability security (`CapTable`, `lockdown_intrinsics`), and a Lean 4 verified core.
- **`.ibx.ts` proved the Tier-1 verification + C11 pipeline:** one `TypedIR` + pure-Rust Tier-1 DBM/Farkas prover emitting GNU C11 (`-O3 -ffp-contract=off`) achieved `33–66 KiB` binaries, `50–360 ms` verify+compile+link, `0` interior bounds/overflow checks across 45/45 functions on 6 kernels, and beat frontier Go on 4 of 6 Track 1 kernels while matching hand-written C within 1%.
- **Where Rust is the operational drag:** in `ibex3`'s Track 2 hybrid benchmarks (`a1`–`a4`), Ibex Hybrid beat Go on `a2-edge-router` (`175k req/s` vs. `106k`, `70 µs` p99 vs. `172 µs`, `9.1 MiB` RSS vs. `19.6 MiB`), **but** the Rust host layer cost `~30 s` clean builds, `10–16 s` release incremental builds, ~700 LOC of manual seam/host glue, and tens of gigabytes of per-worktree `target/` sprawl. Inside `ibex3`, Rust also forced splitting the hot dispatch loop into `dispatch.c` with `static_assert` layout mirroring because Rust lacks guaranteed `musttail` + `preserve_none`.
- **Where `.ibx.ts` stops:** staying valid Stock-Node TypeScript forces `no-alloc`, `no-indirect`, `as const` pseudo-enums, JS `i53`/bit-op quirks, and zero OS I/O, arenas, pools, or host embedding (confirmed by the 4/4 panel shelving of `snapback6` `LLP 5000.029`).

[confirmed] ccheever, 2026-12-11: **Prior art synthesis:** Laser v2 combines `.ibx.ts`'s `TypedIR` + DBM/Farkas prover with **Hylo** (mutable value semantics & single-root projections), **Austral** (linear ownership & affine attenuable capabilities), **SPARK** (Silver-level default check deletion), **Go/Roc** (acyclic modules, no wildcard imports, layout-shared generics, swappable host platform), **Zig/TigerBeetle** (explicit allocators, SoA layouts, error return traces, deterministic simulation), and **BEAM/Midori** (isolated realms/arenas, abandonment over defensive unwinding, linear cross-boundary transfer).

[confirmed] ccheever, 2026-12-11: **Thesis:** Keep `ibex3` for JS/TS. **Fork and evolve `crates/ibex-ts`'s proven `TypedIR`, Tier-1 DBM/Farkas verifier, and C11 emitter** into **Laser v2** — a complete, agent-native systems language with real sum types, lexical-exclusivity Tier-2 arenas/pools, affine attenuable capabilities, and GC-sound `ibex3` seam and VM-hosting semantics.

---

## 2. Core Semantic Architecture (Syntax-Independent)

[confirmed] ccheever, 2026-12-11: All syntax candidates in §6 lower to **one canonical `TypedIR`**. Every load-bearing ownership, GC-safepoint, suspension, placement, and capability law is fixed here before writing any parser.

### 2.1 Three-Tier Memory & Ownership Transition Model (Zero `'a` Lifetimes, Zero Tracing GC)

[confirmed] ccheever, 2026-12-11: start from the 3-tier memory model (no Rust `'a` lifetime graphs, no general tracing GC).
[confirmed] ccheever, 2026-12-11: Following Pass 1 and Pass 2 panel convergence, the three tiers are closed by **six non-negotiable Tier-0 ownership & invalidation laws**:

| Tier | Constructs | Ownership & Aliasing Rule | Verification & Runtime Cost | Typical Use |
|---|---|---|---|---|
| **Tier 1: Values & Second-Class Views (FDAVS)** | Scalars, flat `record`/`enum` values, `in`/`out`/`inout` slice & struct views, `split(buf, k)`, `ViewBundle`, single-root projections | Views are strictly lexical / call-frame scoped. Pairwise disjointness is enforced statically across writable views (or via a single pre-loop overlap branch). | Pure state-passing arrays (`Except Trap (Ret × OutBufs)`); zero heap model; Tier-1 DBM/Farkas deletes affine bounds & overflow checks. **Beats idiomatic Rust.** | Hot loops, parsers, codecs, crypto, SIMD, `TypedSlab` scans, layout |
| **Tier 2: Linear Owned Resources, Typed Arenas & Generational Pools** | `move` ownership, deterministic `Drop`/`using`, `Arena<T>` (bump / monotonic / dag-arena), `Pool<T>` with compact generational `Handle<T>` (`(idx: u32, gen: u32)`), `Own<T>`, `FrameBuffer<T>`, `HostArenaLease` | Explicit `AllocCap` capability. Lexical field-path exclusivity locks derived views (Law 1); single-root projections allow user-authored containers without `raw` (Law 1a). | `Arena<T>` is a mathematical array + length; `Pool<T>` access performs a generation load+compare+branch unless discharged by proof. **Parity with Rust where proved; honest gen-check cost otherwise.** | HTTP routers, ASTs, DOM/scene trees, `.ibc` verifier, `CapTable`, sockets, storage engines |
| **Tier 3: Immutable Refcounted Shared Data** | `SharedBytes`, `TypedSlab<T>`, `Shared<T>` | Immutable once frozen/published; atomic refcount; zero concurrent mutation; crosses threads and `ibex3` boundaries zero-copy. | Pure immutable value semantics (`Shared<T>` behaves identically to `T` in specs). | Cross-thread sharing, `ibex3` seam, mmap'd files, snapshots, caches |

**Six Non-Negotiable Ownership & Invalidation Laws (enforced at Tier 0 over a 3-level privilege lattice: `FirstClass` < `SecondClassShared` (`in`) < `SecondClassExclusive` (`inout`/`out`, `Ptr32`, `ViewBundle`), [LLP 0013.000](0013.000-ownership-second-class-mvs-and-regions.research.md)):**

1. **Law 1 — Field-path lexical exclusivity + Single-Root Projections (Hylo/Austral model, zero lifetime solver):**
   - Deriving a view (`in`/`inout`/`out`) from an owned value locks the **derived field path** (`conn.rx_buf` locks `conn.rx_buf` without blocking `conn.tx_buf`; read-lock on `in`, exclusive-lock on `inout`/`out`) for the view's exact lexical block (`with v = ... { ... }`). Conflicts are enforced pairwise across `(inout/out, inout/out)` **and** `(in, inout/out)` (allowing `(in, in)` overlap); index sub-expressions `e` inside `arr[e]` cannot mutate `arr`; mutable (`inout`/`out`) views are invariant in element type. Mutating or moving a locked path is a Tier-0 error.
   - **Law 1a (Single-Root Projection Rule — user-authored containers stay safe, zero `raw`):** A function or method may return a view **if and only if** its signature marks **exactly one** `in` or `inout` parameter as the projection root (`project(root) -> View`); the returned view inherits that root's lexical field-path lock (`split(buf, k)` is the one built-in disjoint split returning two sibling locks on the same root). No view (including `ViewBundle`, which is strictly `SecondClassExclusive`) may ever be stored inside a first-class `record`, `enum`, `Arena`, or `Pool`.
   - **No implicit Copy-on-Write & 2-word slices ([LLP 0013.000](0013.000-ownership-second-class-mvs-and-regions.research.md)):** Tier-2 containers (`Arena<T>`, `Pool<T>`, `FrameBuffer<T>`) are exclusively owned (zero refcount/CoW checks — Racordon '22 measured up to `4.06×` CoW penalty without Swift's SIL optimizer); `Arena<T>` uses Immix/Cyclone-style `16–32 KB` linked chunks + overflow slab + explicit `inout reset()` (no `realloc` pointer invalidation); slices are strictly **2 words `(ptr, len)`** (avoiding Cyclone's `2.49×–6×` 3-word fat-pointer slowdown).
   - **Flux-style strong/weak ownership refinements ([LLP 0013.002](0013.002-octagons-flux-and-decidable-arrays.research.md)):** Direct lexical `inout` / field-path mutation performs **strong updates** on container length/cursor refinements (`arena.len: n → n + 1`); indexed element `inout` (`pool.get_mut(h)`) performs **weak updates** preserving container length and uniform element refinements (`Slice<u32{v: v < n}>`) with zero `old(len)` frame clauses.
2. **Law 2 — Escaping positions carry values, cursors, or handles — never views:** A parser scanning an HTTP receive buffer returns a value cursor `Span { off: u32, len: u32 }` (8 bytes) or `Handle<T>` against an owner-held buffer, never a borrowed slice `&'a [u8]`. The Tier-1 prover verifies `off + len <= buf.len` directly from cursor invariants.
3. **Law 3 — Unified Invalidation across Suspension, GC Safepoints, and VM Re-entry:**
   - **Suspended state (`yield` / `io(*)` / resumable `machine`):** A suspended state-machine frame may contain **only owned values, owned/arena buffers, linear lease tokens (`HostArenaLease`), cursors (`Span`), `Handle<T>`, and immutable Tier-3 `Shared*` values**. Holding any Tier-1 view live across a suspension point is a **hard Tier-0 compile error**; the resumed turn re-derives temporary views from its owned buffer.
   - **Foreign invalidation (`may_gc` / VM re-entry) & `no_gc` privilege cap:** Any call carrying the **`may_gc`** facet (allocating in `ibex-heap`, triggering minor/major GC, or re-entering JS/VM execution) **invalidates every live `Ptr32<T, Cage>` view and every realm-derived view** at Tier 0! Bare `Ptr32` values may live **only inside `no_gc`-checked scopes**, and `no_gc` acts as an **upper-bound privilege cap** on all callees/callbacks inside that scope (preventing Effekt-style "relative purity" from smuggling `may_gc` past a live `Ptr32`, [LLP 0013.000](0013.000-ownership-second-class-mvs-and-regions.research.md)). Any code crossing a `may_gc` safepoint must reload `Ptr32` from a GC-traced root slot (`VmRoots` / `fp->regs[i]` / `RootSlot<T>`). *(Strip-mined fuel checks inside a single `no_gc` frame do not allocate or GC; a `fuel` pause returns to the caller/scheduler via Law 3.)*
4. **Law 4 — Linear publication & detachment (`FrameBuffer.publish()`):** Calling `frame.publish(used)` consumes the linear `FrameBuffer` writer token (which Law 1 guarantees has no active derived `writable()` views) and returns an immutable `PublishedBuffer` / `SharedBytes` (atomically detaching the `ibex3` `ArrayBuffer` view with `byteLength == 0` at the seam). Once published, bytes are strictly read-only until all readers release and the buffer recycles.
5. **Law 5 — Linear `HostArenaLease` across turns & fuel suspension (budget-charged):** Passing native bytes/strings zero-copy into an `ibex3` realm **moves** ownership of the host buffer into the realm and returns a **linear owned `HostArenaLease` token** (not a borrow), charging the pinned byte capacity against the tenant's `alloc.sub_budget(...)` (preventing Cyclone-style long-lived region retention exhaustion). Because `HostArenaLease` is an owned linear value, a connection `machine` may legally hold it across a fuel suspension / `yield` under Law 3 while the backing bytes remain pinned and inaccessible to mutation/recycling. Calling `vm.reclaim(move lease)` (or aborting/resetting the realm) runs `ibex3` copy-on-promotion for any surviving JS strings/buffers and returns the owned native buffer to Laser — making UAF impossible across both synchronous turns and paused/cancelled fueled turns!
6. **Law 6 — Race-free concurrency by construction (Pony's `iso` + `val` core):** Linear `move` values are `Send`, immutable Tier-3 `Shared*` values are `Sync`, and shared mutable aliasing does not exist in safe Laser — giving race-free thread-per-core concurrency with zero new borrow-checker theory (explicit atomics/rings live in a narrow audited `std::sync` boundary).

### 2.2 Affine Attenuable Capabilities & Unified Non-Blocking Execution Protocol

[confirmed] ccheever, 2026-12-11: Incorporating Pass 1 (Astra #3, Fable #3, Grok #5) and Pass 2 (Fable #4, Grok #2), Laser v2 drops dynamic algebraic effect handlers **while keeping capabilities dynamically attenuable per tenant/request** (Austral model):

1. **Capabilities as First-Class Affine Values (Rooted in `main`, Attenuable per Request):**
   - **Link-bound host platform (Roc/Zig model):** `main` receives the root capability bundle (`RootCaps { alloc, net, fs, clock, rng, env }`) from **the linked platform** — either the OS platform (`std::platform::os`) in production or the seeded deterministic simulator (`std::platform::sim`) in DST builds. **Zero ambient authority exists anywhere.**
   - **Pure per-tenant / per-request attenuation (Austral model):** Any code holding a capability value may derive a narrower sub-capability — e.g., `let tenant_alloc = root_alloc.sub_budget(4 * MiB)` (for per-tenant OOM kills), `let host_net = root_net.allow_hosts(["api.stripe.com"])`, or epoch-fenced `OpaqueHandle` tables — and pass that attenuated capability value explicitly to callees. No global handler table, no row-polymorphic handler solver, no indirect dispatch overhead on hot loops.
2. **Signature Manifests (`caps:` / `certify:`):**
   Every function's header explicitly declares:
   - **Capabilities** (as parameters, summarized in the header for local audit): `alloc`, `net`, `fs`, `clock`, `rng`, etc.
   - **Typed recoverable errors:** `fail<E>` — compiles directly to a flat tagged return value (`Result`-equivalent, zero exception unwinding, optional lightweight Zig-style error return traces in dev builds).
   - **Compiler-tracked facets:** `trap` (omitted when Tier-1/2 proves `no_trap`), `no_gc` / `may_gc` (GC-safepoint tracking for `Ptr32`), `fuel` (cooperative budget checkpoint), `raw` (narrow low-level escape hatch itemized in `laser audit`).
   - **One-shot sans-I/O state machines:** `machine` / `yield<Req, Resp>` — lowers statically to a caller-owned flat byte-backed state machine obeying Law 3.
3. **One Unified Non-Blocking Execution Protocol (Production == DST):**
   - **No blocking libc I/O on fueled paths (Grok Pass 2 #2):** Every `io(*)` operation (`net.recv`, `net.send`, `clock.sleep`, `fs.read`) lowers to the **exact same Law-3 suspension** completed by one event-loop scheduler in both production (`epoll`/`kqueue`/`io_uring` via `std::platform::os`) and DST (`std::platform::sim` seeded FIFO/priority queue).
   - **Fuel, cancellation, and OOM are states of that scheduler:** Waiting charges fuel/deadlines in the queue; cancellation, lease-loss, and fuel exhaustion abort the suspended `machine` deterministically without stalling a host thread in a blocking kernel syscall. Any blocking `raw`/libc call on a fueled path **fails `laser audit` as a containment violation** (not merely an advisory note).
   - **Abandonment over defensive unwinding (BEAM/Midori model):** Expected errors use `fail<E>`; unrecoverable traps or OOM/fuel kills abandon the isolated realm or request arena cleanly and notify its supervisor rather than unwinding through half-mutated state.

### 2.3 First-Class `ibex3` Seam & GC-Sound VM-Hosting Protocol

[confirmed] ccheever, 2026-12-11: Addressing Pass 2's unanimous P0 finding (Astra #1, Fable #3, Grok #1), `Ptr32<T, Cage>` is **never** a bare bounds-checked integer offset — it obeys a **strict GC-sound ownership & barrier protocol**:

| Memory Domain | Representation | Lifetime, GC & Barrier Rule | Laser Type |
|---|---|---|---|
| **External Immutable Shared** | Native `Arc<[u8]>` / `mmap` outside `ibex3`'s cage | Refcounted; never moves; wrapped in `ibex3` as small in-cage `FLAG_EXTERNAL` header | `SharedBytes`, `TypedSlab<T>` (`slab record`) |
| **External Single-Writer Ping-Pong** | External native buffer outside the cage | Linear `publish()` detaches writer view (Law 4); never concurrently mutated | `FrameBuffer<T>` |
| **Pinned Host-to-VM Transfer** | Owned native buffer moved into `ibex3` | Linear `HostArenaLease` token (Law 5); pinned until explicit `vm.reclaim(move lease)` triggers copy-on-promotion (safe across fuel suspension!) | `HostArenaLease` |
| **GC-Traced VM Root** | Index into `ibex3`'s traced `VmRoots` / `fp->regs[i]` / `HandleScope` | Survives `may_gc` calls; GC updates slot on relocation | `RootSlot<T>` |
| **Cage-Resident View (`no_gc` only)** | `cage_base + offset32` (`u32`, 8B aligned, `< cage_limit`) | **Lexical view of `in`/`inout` `Cage` strictly confined to `no_gc` scopes (Law 3)!** Invalidated by any `may_gc` call. Typed loads check `CellHeader.kind` tag (or rely on verified shape/IC fact); typed stores to heap slots **structurally emit the generational write barrier** (`(obj_off - TEMPLATE_END) >= NURSERY_SIZE && is_nursery_ptr(val)`). | `Ptr32<T, Cage>` |
| **Capability Resource Handle** | `(id: u32, gen: u32, tag: u16, epoch: u32)` | Generational + partition-epoch fenced in `CapTable` | `OpaqueHandle<Tag>` |

**First-Class VM-Hosting `TypedIR` Operations & Tail-Dispatch Verification:**
- **GC-Sound Cage Ops (`cage_load` / `cage_store_barrier`):** First-class `TypedIR` ops usable only inside `no_gc`-checked scopes, enforcing alignment, `offset32 + sizeof(T) <= cage_limit`, cell-tag validity, and mandatory write barriers on reference stores. Target A3 begins cleanly with **`no_gc` fast-path opcode handlers** delegating allocating slow paths (`may_gc`) through the traced `RootSlot` / VM boundary (Astra Pass 2 #1) — zero stale `Ptr32` across collection by construction!
- **First-Class Tail Dispatch (`tailcall` + `@cc(preserve_none)`):** A `TypedIR` terminator requiring identical wide handler signatures and zero pending `Drop`/cleanup actions in the caller frame.
- **LLVM-IR + Zero-Frame Disassembly Verification Gate (Grok Pass 2 #3 + Deegen [LLP 0013.004](0013.004-copy-and-patch-and-deegen.research.md)):** Live host testing caught that **Clang 18 silently ignores `preserve_none`** (added in Clang 19), and Deegen §8.2 proved LLVM hoists stack spills from inline cold C calls onto fast-path prologues. Therefore `laserc`: (1) passes **`-Werror=unknown-attributes`** and pins Clang ≥ 19 (falling back to single-function computed-goto when `< 19`); (2) puts hot VM state (`pc`, `fp`, `cage_base`, `fuel`) in the **C callee-saved prefix** (first 4 args x86-64 / 6 args AArch64); (3) **outlines every `may_gc` slow path behind a `musttail` call to a separate cold function**; and (4) gates builds on **`musttail call preserve_none` in emitted LLVM IR** plus a pinned-triple disassembly golden asserting **zero stack-frame prologue** (`push`/`sub rsp`/`stp`) in A3 `no_gc` fast paths.
- **Single-Source Schema & Bidirectional Bindings (Fable Pass 2 #5 + Low\*/EverParse [LLP 0013.001](0013.001-lowstar-and-everparse-verified-c11-parsers.research.md)):** Declaring `slab record MessageRow { ... }` or `@export_abi` emits matching C11 `.h`, **Rust safe FFI bindings (`.rs`)**, `ibex3` `RegisteredRecordShape`, `.d.ts`, Swift 6, Kotlin/JNI, and Wasm descriptors from one source — keeping `@export_abi` structs/2-word slices intact by value (no ABI-breaking struct explosion).

### 2.4 Sound C11 Lowering, `restrict`, Arithmetic, & Portable SIMD

- **Hard C11 → Clang `-O3` Safety Rules (Low\* [LLP 0013.001](0013.001-lowstar-and-everparse-verified-c11-parsers.research.md) & Alive2 [LLP 0013.003](0013.003-pcc-translation-validation-and-alive2.research.md)):**
  - Keep `TypedIR` in **strict stratified ANF** (zero memory reads, traps, or side effects inside C sub-expressions — eliminating unspecified C11 evaluation order).
  - Always compile with **`-fno-strict-aliasing -ffp-contract=off -fno-fast-math -Werror=unknown-attributes`**: C/LLVM TBAA has no formal semantics, whereas Laser's Law-1 proved `restrict` supplies strictly stronger, sound non-aliasing and keeps emitted IR Alive2-compatible.
  - **Zero-initialize all stack structs, sum types, `machine` frames, and `slab record` padding bytes** (`undef` caused 50.4% of Alive2's LLVM bugs, and `freeze` skips padding); guard `n * sizeof(T)` allocation multiplications; avoid speculative ternaries whose untaken arm could produce LLVM `poison` (`select → and` bug).
  - Lower `Ptr32<T, Cage>` strictly via `cage_base + offset32` byte-pointer GEP (never `inttoptr` round-trips).
- **Sound `restrict` Emission Rule:** `laserc` emits C11 `restrict` **ONLY** when pairwise disjointness holds structurally via Law 1 (distinct local/arena/field-path roots or `split()`), OR via a runtime entry overlap check branching to a `restrict` fast path with a safe non-`restrict` fallback (or ABI trap). Two `in` (`const T * restrict`) params may legally alias in C11 §6.7.3.1 when neither mutates.
- **Three Arithmetic Regimes:**
  1. **Exact-or-trap default integers (`i32`, `u32`, `i64`, `u64`, `usize`):** overflow traps by default (`QF_LIA`).
  2. **Explicit wrapping & bitwise arithmetic:** `+%`, `-%`, `*%`, `&`, `|`, `^`, `<<`, `>>` via portable unsigned C11 helpers (`QF_BV`).
  3. **Deterministic IEEE-754 floats (`f32`, `f64`):** strict `-ffp-contract=off -fno-fast-math`, canonical quiet NaN at byte-store boundaries, explicit `total_cmp`.
- **Portable SIMD (`v128`) & SoA Layouts (`simdjson`/`simdutf` [LLP 0013.006](0013.006-moving-gc-dst-and-simd.research.md)):** `u8x16`, `i32x4`, `f32x4`, `f64x2` equipped with the **12 portable `u8x16` primitives** (`load_u`/`store_u`, `splat`, `and`/`or`/`xor`/`andnot`, `add_wrap`/`sub_wrap`/`sub_sat_u`, `max_u`/`min_u`, `cmpeq`/`cmpgt_s`/`cmpgt_u`, `shr_u<K>`/`shl<K>`, **`lookup_16`** [`pshufb`/`tbl`/`swizzle`], **`slide_prev<N>`** [`palignr`/`ext`], **`movemask_msb`**, `any_nonzero`/`all_ascii`) **+ 4 scalar `u64` ops** (`prefix_xor`/`clmul64`, `ctz`, `popcnt`, `clear_lsb`) + `Soa<T>` / `TypedSlab<T>` column views — enabling gigabyte/s JSON & `< 1` instr/B UTF-8 kernels with zero `raw` asm! Target-specific intrinsics (e.g. ARMv8 SHA-256) sit behind `effect raw` with a mandatory pure-Laser scalar oracle tested differentially in `laser test`.

---

## 3. Compiler, Generics, Backends, Compile Speed, & Disk Space

### 3.1 Stage-0 Implementation: Fork & Evolve `crates/ibex-ts`

- Stage-0 `laserc` **forks and evolves `expo/ibex3`'s proven `crates/ibex-ts`** (`TypedIR`, `verify_t1` DBM/Octagons + Farkas + conditioned struct summaries, `certify_alias`, `repair_packet`, `emit_c`), stripping Stock-Node/JS parity constraints and adding Laser v2's CST parser, Tier-0 Laws 1–6 checker, `no_gc`/`may_gc` facet tracking, `Arena`/`Pool`/`Handle`, affine capabilities, `cage_load`/`cage_store_barrier`/`tailcall`, Pilot checked oracle, and Sunfish cache.
- **Module graph discipline (Go/Roc rule):** Strict acyclic module DAG, unused imports are errors, and **wildcard imports are banned** so module resolution and checking parallelize trivially.

### 3.2 Two-Regime Generics Policy

1. **Tier-1 kernels & hot inner loops (`@inline` / `no_alloc`):** Monomorphized per concrete scalar/POD type for full Clang `-O3` vectorization and zero abstraction cost.
2. **Tier-2 containers (`Arena<T>`, `Pool<T>`, `Slab<T>`, `FrameBuffer<T>`, `Map<K, V>`, I/O plumbing):** Compiled **once** via **layout-descriptor passing** (`(size, align, drop_fn)`), eliminating Rust-style monomorphization explosions in LLVM.
3. **Bounded `comptime` (no proc-macros, no `build.rs`):** Deterministic pure compile-time table builders (DFAs, hash/lookup tables, schema descriptors), dead-pruned from shipped binaries.

### 3.3 Backend & Build Latency Strategy

Every build bar separates **Laser-clean** (rebuilding all Laser modules against a pinned, cached `ibex3` static archive) from **full-world cold** (rebuilding `ibex3` from source).

| Mode | Pipeline | Target Latency | Notes |
|---|---|---|---|
| **`laser check`** | Parse → Type/Laws 1–6/Cap Check → `TypedIR` → Tier-0 + Tier-1 DBM/Farkas | `< 10 ms` / 1k LOC | Never invokes Clang; all diagnostics + repair packets in one pass |
| **`laser test` (Oracle)** | `TypedIR` → **Pilot** checked interpreter (every check forced ON; recorded-trace stubs for `ibex3` cage/host calls) | `< 30 ms` cold | Independent oracle + `< 50 ms` PBT falsification |
| **`laser build --dev`** | Per-module content-addressed C11 → `clang -O0` + `lld`/`mold` (only changed modules recompiled) | `< 150 ms` incremental | Zero ThinLTO bitcode in dev mode; ASan/UBSan ready |
| **`laser build --release`** | Per-module (or package-bundled `static`/`inline` TU per Low\* [LLP 0013.001](0013.001-lowstar-and-everparse-verified-c11-parsers.research.md)) C11 → `clang -O2`/`-O3 -fno-strict-aliasing -ffp-contract=off` (opt-in `--lto=thin`) | `< 300 ms` Target A Laser-clean; `< 2 s` Target B Laser-clean | Benchmark package TU bundling + `-O2` vs `-O3` + ThinLTO separately; ThinLTO only when profiled to pay for its build/cache cost |

**Dev-mode fast backend escape hatch (Copy-and-Patch, [LLP 0013.004](0013.004-copy-and-patch-and-deegen.research.md)):** If cached module-level Clang `-O0` + `lld` misses `< 150 ms` incremental on Target B **or** Pilot bottlenecks DST/PBT runs, build a flat (non-supernode) **Copy-and-Patch JIT over `TypedIR`** (`~1.5k–3k` stencils, `< 100 KiB`, compiling at `>300 MB/s` / `100×–276×` faster than LLVM `-O0`, running 14% faster than `-O0`, with PEP-744-style x86-64 + AArch64 relocation patching) — *not* a multi-year custom optimizing CPU backend like Zig/Odin's. (`musttail` unavailability falls back to single-function computed-goto first.)

### 3.4 Sunfish Disk-Space Architecture (*Build Systems à la Carte* Blueprint, [LLP 0013.005](0013.005-build-systems-a-la-carte-sunfish.research.md))

- **CloudBuild (Phase 1) → Cloud Shake (Phase 2–3) cell — NEVER Deep Constructive Traces (Buck/Nix):**
  - Fast local per-worktree **Verifying Trace** (`<worktree>/.laser/vt.bin`) backed by one machine-wide deduplicated **Constructive Trace + BLAKE3 CAS** (`$LASER_CACHE_DIR`, default `~/.cache/laser/sunfish`).
  - **Decoupled `.lsri` vs. `.o` tasks for maximum early cutoff:** Editing a comment or private body recomputes `ModuleInterface(M)` (`< 10 ms`, no Clang) → identical BLAKE3 hash → 100% of downstream typechecks, verifications, and Clang runs skip!
  - **`GAP-11`-immune canonical hashing ([LLP 0012.003](0012.003-blood.research.md)):** Strip spans/comments to a sidecar, alpha-normalize locals, normalize all paths (`-ffile-prefix-map`), and reference every external/sibling callee strictly by **`(canonical_mod_path, symbol_name, callee_lsri_hash)`** — never compiler-internal `DefId`s or line numbers.
  - **Shallow builds & strict artifact partitioning:** Pass read-only `0444` CAS `.o` paths directly to `lld`/`mold` and hardlink/reflink *only* final binaries into `<worktree>/out/` (**zero per-worktree `target/` sprawl**). Keep `blobs/core` (`.lsri`, `.o`, certs — default **`2 GiB`** bounded LRU with build-lease GC safety) strictly separate from `blobs/lto` (opt-in ThinLTO bitcode). Enforce a **CI dual-directory byte-identity gate** (`/tmp/a` vs `/tmp/b` produce identical `.lsri`/`.o` hashes) and undeclared-I/O audit.

---

## 4. Verification, Explicit TCB Ledger, & Agent-Native Tooling

### 4.1 Explicit Five-Edge TCB Ledger (Printed by `laser audit`)

| Edge | Phase 1–2 Assurance | Phase 4 Target Assurance |
|---|---|---|
| **1. Source → `TypedIR`** | Deterministic CST parser with **Hazelnut `Hole`/`ErrorWrap` total elaboration** ([LLP 0013.007](0013.007-agent-tooling-smt-stability-and-llm-verification.research.md)) + Tier-0 Laws 1–6 & BMS `forall` linter + Pilot oracle | Same + differential fuzzing |
| **2. `TypedIR` → Safety & Contracts** | Tier-0 dataflow (`< 5 ms`) + Tier-1 **type-safe `Unclosed`/`Closed` packed integer-tight Octagons** (`k ≤ 16–24`, `i128` half-matrix) + Farkas (`< 20 ms`, SPARK-Silver default) + opt-in Tier-2 **`SAT_A`/`SAT_M` → `QF_UFLIA`** (`< 100 ms`, [LLP 0013.002](0013.002-octagons-flux-and-decidable-arrays.research.md)) | **Lean 4 natively-compiled witness checker** (BLAST per-CFG-edge decomposition + Farkas reflection, [LLP 0013.003](0013.003-pcc-translation-validation-and-alive2.research.md)) bound to `TypedIR` + `--spec-lock` BLAKE3 hashes (removes both `verify_t1` and Z3 — which had 6 soundness bugs in Alive2 — from release TCB) |
| **3. `TypedIR` → C11 Emitter & Runtime Header** | **Trusted in Phase 1–3** (explicitly labeled!); mitigated by strict ANF + `-fno-strict-aliasing` + zero-init padding + 3-arm parity + **CBMC zero-UB proof** of `laser_rt.h` & seam C header | **Cooperating Core-C lift-back validator** (~1–3k LOC Necula per-block symbolic evaluation using untrusted emitter block/var map, [LLP 0013.003](0013.003-pcc-translation-validation-and-alive2.research.md)) + CBMC-proved headers pinned by SHA-256 |
| **4. C11 → Machine Code** | **Trusted Clang ≥ 19** + **`musttail call preserve_none` LLVM-IR gate** + zero-frame disassembly golden + ASan/UBSan | Optional CompCert scalar Core-C oracle + async **Alive2** on `-fno-strict-aliasing` Tier-1 kernels (honestly labeled *bounded middle-end bug-finding*, never unbounded proof) |
| **5. Seam & `raw` Boundaries** | **Executable lockstep seam state machine** (running in lockstep with Pilot + live `ibex3` under `IBEX_GC_STRESS=1`: `FrameBuffer` publish/detach, `HostArenaLease` move/pin-across-fuel/reclaim, `Ptr32` `no_gc` invalidation, write barriers, cage bounds) + **both-side `raw` + FFI shim line count** | **Hash-bound Lean 4 proof** of the lockstep seam model tied to `TypedIR` + contract hashes, with every runtime assumption enumerated |

### 4.2 Agent-Oracle CLI (All Diagnostics in One Pass, Zero Fail-Fast, [LLP 0013.007](0013.007-agent-tooling-smt-stability-and-llm-verification.research.md))

- `laser check --json` — Hazelnut-style total elaboration (`Hole`/`ErrorWrap` nodes with gradual `~`, zero cascading fail-fast): all type, Laws 1–6 ownership, `no_gc`/`may_gc`, BMS `forall` decidability, capability, and T0/T1 findings with exact spans and concrete fix hints.
- `laser verify --explain --json` — **AutoVerus/AlphaVerus-shaped `RepairPacket`**: strict priority-ordered failure queue (`type → bounds/overflow → loop-entry → preservation → assertion → postcondition`), `(V, E, W)` progress score for REBASE/Treefinement, exact DBM/contract facts at the failing site, auto-propagated read-only outer loop facts, minimized runnable counterexample (from `< 50 ms` Pilot PBT falsification), bug vs. weak-invariant classification, and `--minimize-invariants` cleanup.
- `laser query facts <file>:<line>:<col>` — exact DBM intervals, relational facts, active field-path locks, and `no_gc` status — **queryable even inside broken/incomplete edits**.
- `laser query layout <Type>` — `sizeof`, `alignof`, field offsets, `IBSL v1` stride, and `ibex3` `ShapeId`.
- `laser query checks <fn>` — every remaining runtime bounds, overflow, or generation check in a function.
- `laser test` — automatic **3-arm differential parity** (Native `-O3` == Native ASan/UBSan all-checks-on == Pilot checked oracle, with recorded-trace stubs at native/cage seams) + `builtin-parity` CI gate (Blood `GAP-12` lesson).
- `laser spec-lock` & `laser spec-audit` — cryptographically hashes normalized AST of public signatures, capability/facet rows, `requires`/`ensures`, and certified facets (preventing AutoVerus's 12.4% unsafe-candidate rate); requires **`fuel` or explicit `decreases` termination** on certified loops (closing AlphaVerus's infinite-loop exploit); runs automated **vacuity + trivial-return probes** (`∃ args. requires(args)` + empty/constant return check).
- `laser audit` — human-reviewable report: specs, capability manifest, **both-side `raw` + shim trusted line count**, containment check (fails on blocking libc I/O in fueled paths and bans `assume`/`admit`), 5-edge TCB ledger, binary size, and benchmark ledger.

---

## 5. Concrete Prove-It Targets (Target A → Target B)

[confirmed] ccheever, 2026-12-11: execute Target A first, then Target B.

### Target A: Three Real `ibex3` Subsystems Covering Tiers 1, 2, & 3

All three subsystems own a **Laser-defined C ABI** (`@export_abi`) emitting both C11 headers and generated Rust FFI bindings from one source; **shim and `raw`/`unsafe` lines are counted on BOTH the Laser and `ibex3` Rust sides** (Fable Pass 2 #5):

1. **A1 — `ibex-seam` (`TypedSlab` `IBSL v1` + SIMD ASCII + `FrameBuffer` ping-pong + `HostArenaLease`):** Exercises Tier-1 FDAVS, `slab record`, linear `FrameBuffer.publish()` (Law 4), linear `HostArenaLease` across fuel pause (Law 5), `v128` SIMD, and Tier-3 `SharedBytes`.
2. **A2 — `ibex3` `.ibc` Bytecode Loader/Verifier (resolved concrete Tier-2 boundary — clean, self-contained C ABI over byte slices + verified function metadata, zero moving-GC coupling!):** Exercises Tier-2 `Arena`/`Pool`/`Handle<T>`, Law 1 field-path exclusivity + Law 1a single-root projections, Law 2 `Span` cursor returns, Flux-style refined index tables (`Slice<u32{v: v < n}>`), layout-passed generic containers, `fail<VerifyErr>`, and **EverParse anti-malleability checks** (exact end consumption `pos == buf.len`, shortest canonical varints, closed opcode tags, overflow-safe `count <= (len - pos) / elem_size`, [LLP 0013.001](0013.001-lowstar-and-everparse-verified-c11-parsers.research.md)).
3. **A3 — Core `ibex3` `no_gc` Bytecode Dispatch Fast-Path Slice + SIMD JSON/UTF-8 Leaf:** Exercises `no_gc`-scoped `Ptr32<T, Cage>` views, `cage_load`/`cage_store_barrier`, `RootSlot` reloads across `may_gc` slow paths (outlined via `musttail`), `tailcall` + `@cc(preserve_none)` verified by the Clang ≥ 19 LLVM-IR gate + zero-frame disassembly golden, `simdjson`/`simdutf` `v128` leaves (`lookup_16`, `slide_prev`, `prefix_xor`), and shared fuel accounting.

**Target A exit bars (measured head-to-head against current Rust+C `ibex3`):**
- **Runtime:** Parity (`≤ 1.0×` current Rust+C `ibex3`) on A2 verifier & A3 dispatch; `≤ 1.0×` (stretch `≤ 0.90×`) on A1 seam + SIMD leaves. (Non-LTO and ThinLTO measured separately.)
- **Compile time:** Check `< 10 ms`/1k LOC; incremental dev build `< 100 ms`; Laser-clean build of Target A `< 300 ms` (against pinned/cached `ibex3`).
- **Disk usage:** `< 20 MiB` Sunfish cache for Target A (non-LTO; LTO partition reported separately).
- **Binary size:** `≤ 1.0×` current stripped size.
- **Verification & TCB:** `100%` of affine Tier-1 loops achieve `0` interior bounds/overflow checks; **LLVM-IR `musttail`/`preserve_none` gate + pinned disassembly golden green** on A3; **executable lockstep seam state machine + CBMC on seam/runtime C headers + `IBEX_GC_STRESS=1` 100% green** (covering `FrameBuffer` detach, `HostArenaLease` across fuel suspension, `Ptr32` `no_gc` invalidation, and write barriers); **combined Laser `raw` + both-side FFI shim LOC strictly lower** than the replaced Rust `unsafe` + `dispatch.c` LOC; 3-arm parity + ASan/UBSan green.

### Target B: Complete Zero-Rust-Glue Laser v2 + `ibex3` Hybrid App (`a2-edge-router`)

Replace the ~700 LOC Rust host + `.ibx.ts` kernel split of `ibex3`'s **`a2-edge-router`** (signed HTTP/1.1 keep-alive router running fuel-sandboxed tenant TypeScript policy rules on `ibex-vm`/`ibex-aot`) with a **pure Laser v2 + `ibex3` application** (zero Rust host code):
- Exercises sans-I/O keep-alive HTTP/1.1 parsing & zero-copy response finalizers obeying Laws 1–3 (strong-prefix across 1-byte TCP splits, strict non-malleable anti-smuggling framing, field-path locks on `conn.rx_buf` / `conn.tx_buf`, `Span` cursors, budget-charged `HostArenaLease` across tenant fuel pauses), linear socket/FD resources, **affine per-tenant attenuated capabilities** (`alloc.sub_budget(...)`, `net.allow_hosts(...)`), unified non-blocking `io(net)` scheduler, and **FoundationDB-style DST** (virtual-time fast-forward, swarm-gated `buggify(id)`, `assert_sometimes!` hit-count CI gate, zero-observer-effect logging, live `ibex3` under `IBEX_GC_STRESS=1`, and no-restart leak sweeps, [LLP 0013.006](0013.006-moving-gc-dst-and-simd.research.md)).

**Target B exit bars (head-to-head against Go and Rust-Ibex-Hybrid in `ibex3` `LLP 0020.024`):**
- **Runtime:** `≥ 175k req/s`, `≤ 70 µs` p99 (beating Go's `106k req/s` / `172 µs` p99 and matching/beating Rust-Ibex-Hybrid).
- **Build time (Laser-clean against pinned/cached `ibex3`):** `< 2 s` clean release build (`-O3`, non-LTO; ThinLTO reported separately), `< 200 ms` dev incremental rebuild.
- **Disk usage:** `< 50 MiB` shared Sunfish cache across worktrees (LTO partition reported separately if enabled).
- **Binary size & RSS:** `≤ 3.0 MiB` stripped binary, `≤ 9.0 MiB` peak RSS.
- **Agent authoring & DST:** Blind frontier agent trial measures fewer repair turns and lower wall-clock time than Rust-Ibex-Hybrid; `laser audit` confirms zero blocking libc I/O on fueled paths; 100% bit-identical deterministic replay across simulated network faults, client disconnects, and tenant fuel/OOM kills.

---

## 6. Syntax Exploration: Four Candidate Surfaces + Beam-Light Synthesis

[confirmed] ccheever, 2026-12-11: compare **Slate** (Contract-Slate-inspired: Pythonic indentation + TS types), **Rust-Subset**, **TS-Systems**, and a **4th long-term-ceiling candidate (Beam-Light)**, prioritizing **highest long-term ceiling** over current LLM training-weight familiarity.

### 6.1 Side-by-Side Comparison (Reflecting Final Settled Semantics)

All four snippets below lower to the **exact same `TypedIR`** — exercising `slab record`, tagged `enum`/`sum`, Law 1 field-path lexical locking (`with`/`using`), Law 1a single-root projection (`frame.writable()`), Law 4 linear `frame.publish(n)`, Law 5 `HostArenaLease` / `SharedBytes`, and affine capability passing (`alloc: inout AllocCap`):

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
  facets fuel, no_gc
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
  inout alloc: AllocCap,
) -> SharedBytes
  facets fuel, fail<ScanErr>
  if frame.cap < slab.len
    fail ScanErr.OutputTooSmall(slab.len)
  let n: u32 = 0
  using ids = frame.writable()          // Law 1/1a: single-root lock on `frame`
    n = filterMessages(slab, channel, 0.5, out ids)
  let published = frame.publish(n)      // Law 4: `frame` unlocked, linearly moved
  return vm.handOffBuffer(move published, inout alloc)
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
    facets fuel, no_gc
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
    inout alloc: AllocCap,
) -> SharedBytes
    facets fuel, fail<ScanErr>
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
    return vm.hand_off_buffer(move published, inout alloc);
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
  facets(fuel, no_gc)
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
  alloc: InOut<AllocCap>,
): SharedBytes
  facets(fuel, fail<ScanErr>)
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
  return vm.handOffBuffer(move(published), inout(alloc));
}
```

#### Candidate 4: **Beam-Light** (Braced, Spec-First Canonical Agent-Native Syntax)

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
  facets:   fuel, no_gc
  certify:  no_alloc, bounds_eliminated, no_trap
  requires: out_ids.len >= slab.len
  ensures:  result <= slab.len
{
  var count: u32 = 0
  for i in 0 .. slab.len {
    invariant count <= i
    let row = slab.at(i)
    if (row.channel_id == channel) && (row.score >= min_score) {
      out_ids.set(count, row.id)        // zero `[T]` vs `[i]` parser collision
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
  inout alloc:   AllocCap,
) -> SharedBytes
  facets: fuel, fail[ScanErr]
{
  if frame.cap < slab.len {
    fail ScanErr.OutputTooSmall(needed: slab.len)
  }
  var n: u32 = 0
  with ids = frame.writable() {         // Law 1/1a: explicit lexical lock block
    n = filter_messages(
      slab: slab,
      channel: channel,
      min_score: 0.5,
      out_ids: out ids,                 // named args required for adjacent same-type or >=4 params
    )
  }
  let published = frame.publish(n)
  return vm.hand_off_buffer(move published, inout alloc)
}
```

### 6.2 Fast, Ceiling-Weighted Syntax Trial (Phase 0)

[observed] Per Fable Pass 2 (preventing raw LLM prior familiarity from silently overriding long-term ceiling), Phase 0 executed a **fast, ceiling-weighted trial** (results locked in [LLP 0011.000](0011.000-laser-v2-core-spec.spec.md)):

1. **Part A — Compare all 4 requested families on 5 representative systems tasks** (`IBSL v1` slab scan, generational `Pool<Node>` + single-root view projection, `FrameBuffer` + `HostArenaLease` handoff, `no_gc` `tailcall` bytecode dispatch, sans-I/O HTTP keep-alive parser).
2. **Primary Scoring (70% weight — Long-Term Structural Ceiling):**
   - Grammar cleanliness (LL(1) conflict count, lossless CST round-trip simplicity).
   - Patch/edit durability under partial line-range edits (explicitly testing indentation corruption vs. brace recovery).
   - Spec-header separability for human audit and `--spec-lock`.
   - Error-detecting redundancy (catching swapped same-type args, precedence bugs, silent mutation, and lexical lock scope errors).
3. **Secondary Scoring (30% weight — Repairability, NOT zero-shot recall):**
   - Given compiler hints (`--diagnostics-json`), how many repair turns does an agent need to reach 100% checked green?
4. **Part B — Controlled A/B on the two sharpest isolated axes:**
   - Axis X: `Type[T]` + `.at(i)`/`.set(i, v)` vs. `Type<T>` + `buf[i]`.
   - Axis Y: named args required on adjacent same-type / `≥ 4`-param calls vs. positional calls.
5. **Reversibility:** Every surface lowers to the exact same `TypedIR` and lossless CST, so pre-1.0 syntax adjustments stay mechanically migratable via `laser fmt --canonical`.

---

## 7. Phased Execution Plan

| Phase | Scope | Exit Criterion |
|---|---|---|
| **Phase 0 — Syntax Trial & Spec Lock** | Run the ceiling-weighted 4-candidate + isolated-axis syntax trial (§6.2); lock chosen syntax + `TypedIR` (strict ANF + 3-level privilege lattice + Flux mode refinements + Hazelnut holes) + Laws 1–6 + GC-sound `Ptr32` protocol into `LLP 0011.000` (spec). | One chosen syntax; settled `LLP 0011.000` spec closing all 6 ownership traps from `0013.000`. |
| **Phase 1 — Vertical Slice (`laserc` Fork + Pilot + C11 + Sunfish Phase 1)** | Fork `crates/ibex-ts` core into fresh `laserc` workspace; wire chosen CST parser + Hazelnut `Hole`/`ErrorWrap` elaboration, Tier-0 Laws 1–6 / `no_gc` / BMS `forall` linter, Tier-1 `Unclosed`/`Closed` packed integer-tight Octagons (`i128`) + Farkas, Pilot checked oracle, C11 emitter (`-fno-strict-aliasing`, zero-init padding, sound `restrict`, `laser_rt.h`, `@export_abi` C+Rust bindings), Sunfish Phase 1 (CloudBuild cell: decoupled `.lsri`/`.o`, `GAP-11`-immune hashing, shallow links, dual-dir determinism gate), and priority-ordered `--json` agent oracle CLI. | 3-arm parity (Native `-O3` == ASan/UBSan == Pilot); `< 10 ms`/1k LOC check; `< 150 ms` dev incremental; dual-dir byte-identity green; CBMC clean on `laser_rt.h`. |
| **Phase 2 — Target A (A1 Seam + A2 `.ibc` Verifier + A3 `no_gc` Dispatch Slice)** | Ship A1 (`TypedSlab`/12+4 portable `v128` SIMD/`FrameBuffer`/`HostArenaLease`), A2 (Tier-2 Immix-chunked `Arena`/`Pool`/`Handle` + layout-passed containers + EverParse anti-malleability `.ibc` verifier), and A3 (`no_gc` `Ptr32` + `cage_load`/`cage_store_barrier` + Clang ≥ 19 `musttail`/`preserve_none` callee-saved-prefix dispatch with outlined `may_gc` slow paths) linked live into `ibex3` + executable lockstep seam model + Sunfish multi-output partitions. | Hits all Target A bars (§5): runtime parity, `< 300 ms` Laser-clean / `< 100 ms` dev incr, `< 20 MiB` cache, LLVM-IR `musttail call preserve_none` + zero-frame disassembly golden green, lockstep seam model + CBMC + `IBEX_GC_STRESS=1` green, combined both-side `raw`+shim LOC reduced. |
| **Phase 3 — Target B (`a2-edge-router` Pure Laser + `ibex3` + FDB-Style DST)** | Add unified non-blocking `std::platform::{os,sim}` scheduler (virtual-time fast-forward, `buggify`+swarm, `assert_sometimes!`), affine attenuable capabilities, linear socket/FD resources, non-malleable keep-alive HTTP/1.1 parser + zero-copy finalizer serializer, zero-glue `ibex3` embedding, and Cloud-Shake monadic Sunfish traces; trigger flat Copy-and-Patch `TypedIR` dev JIT only if Clang `-O0` + `lld` misses `< 150 ms`. | Hits all Target B bars (§5): `≥ 175k req/s`, `≤ 70 µs` p99, `< 2 s` Laser-clean release / `< 200 ms` dev incr, `< 50 MiB` cache, `≤ 3.0 MiB` binary, `≤ 9.0 MiB` RSS, zero blocking libc I/O in `laser audit`, 0-leak sustained DST sweeps. |
| **Phase 4 — Tier-2 `SAT_A` SMT, Lean 4 Witness Replay & Edge 3/4 Closure** | Wire BMS `SAT_A`/`SAT_M` → `QF_UFLIA` (Mariposa shuffling+renaming+reseeding CI + Sunfish `FnVerifyVC` cache) + Lean 4 witness checker (BLAST per-edge + Farkas reflection, removing `verify_t1` & Z3 from TCB) + cooperating Core-C lift-back validator (~1–3k LOC Necula symbolic eval) + async bounded Alive2 CI + optional CompCert scalar oracle; evaluate Wasm/MSL and self-hosting. | Zero-`sorry` Lean witness & seam proofs bound to `TypedIR` hashes; Core-C lift-back green on Target A kernels; measured proof cost below Rust/Verus. |

---

## 8. Open Questions

1. **Relationship to `.ibx.ts`:** Keep `.ibx.ts` inside `ibex3` for zero-Wasm browser `.mjs` kernels, or eventually feed `.ibx.ts` as a thin frontend onto `laserc`'s shared `TypedIR`? (Deferred until Target A lands so neither repo blocks the other.)
2. **Generational `Handle<T>` width:** Default to 64-bit `(idx: u32, gen: u32)` (zero ABA risk) with opt-in `CompactHandle<T>` (`u32`: 20-bit idx + 12-bit gen) for ultra-dense tables.
3. **Cross-boundary ThinLTO vs. static archive linking:** Measure actual throughput delta vs. build-time and disk-cache cost on Target A before deciding whether ThinLTO across `ibex-aot` ↔ Laser is default-on or release-opt-in.

---

## 9. Panel Review Record & Dispositions (2026-12-11)

### 9.1 Pass 1 (3 seats blind: Astra, Fable, Grok; `muse` unavailable)

[observed] All three seats endorsed restarting Laser as the systems partner to `ibex3` and converged unanimously on five directional revisions, all incorporated into Pass 2:
1. **Tier-2 ownership & suspension (3/3):** Locked Hylo/Austral lexical exclusivity + zero views escaping or crossing suspension + explicit cage vs. external placement.
2. **Static effects simplification (3/3):** Dropped dynamic mid-program algebraic effect handlers in favor of explicit capability parameters + an explicit deterministic runtime protocol.
3. **Target A scope & `ibex-ts` fork (3/3):** Added a Tier-2 `ibex3` subsystem, promoted cage/tailcall ops to `TypedIR`, added sound `restrict` rules, and chose to fork `crates/ibex-ts`.
4. **Honest compile-time, generics & LTO budgets (3/3):** Adopted 2-regime generics (monomorphized Tier-1, layout-passed Tier-2), defined "Laser-clean" builds, and separated ThinLTO bitcode cache accounting.
5. **Syntax trial refinement (3/3):** Refined Candidate 4 into Beam-Light (`.at`/`.set`, narrowed named args, explicit `with` lock blocks) and scoped Phase 0 to a fast trial without 4 full parsers.

### 9.2 Pass 2 (3 seats blind: Astra, Fable, Grok; `muse` unavailable)

[observed] Fable (`ready with minor fixes`, confidence 75) and Grok (`ready with minor fixes`, confidence 75) confirmed all five Pass 1 directions hold; Astra (`not ready` to lock spec before closing the `Ptr32` GC ownership protocol, confidence 94) isolated the **exact same single P0 seam bug** that Fable (#3) and Grok (#1) also flagged! Every Pass 2 finding is resolved in this final revision:

| # | Pass 2 Finding | Seats | Disposition in Final Draft |
|---|---|---|---|
| **1** | **`Ptr32<T, Cage>` lacked a GC ownership/safepoint & write-barrier protocol:** bounds checks do not stop stale pointers after GC movement or missing generational write barriers. | **3/3 unanimous** (Astra #1, Fable #3, Grok #1) | **Closed (§2.1 Law 3, §2.3, §5 A3):** Made `Ptr32` a lexical view confined to `no_gc`-checked scopes, invalidated at Tier 0 by any `may_gc` call or VM re-entry; reload across `may_gc` exclusively via traced `RootSlot<T>`; `cage_store_barrier` structurally emits the generational write barrier; A3 starts with `no_gc` fast-path handlers calling `may_gc` slow paths through traced roots. |
| **2** | **`HostArena` turn borrow contradicted Law 3 under resumable fuel / mid-turn promotion:** a paused fueled turn could leave the cage pointing into a recycled Laser receive buffer. | **2/3** (Fable #1, Grok #1) | **Closed (§2.1 Law 5, §2.3):** Turned `HostArena` transfer into a **linear move** returning an owned `HostArenaLease` token (legal across `yield`/fuel pauses under Law 3); bytes stay pinned until `vm.reclaim(move lease)` triggers copy-on-promotion and returns the buffer. |
| **3** | **Law 1's ban on returning views contradicted `frame.writable()` / `split()` and blocked safe user-authored containers; whole-root locking blocked simultaneous `conn.rx_buf` + `conn.tx_buf`.** | **1 seat (verified true)** (Fable #2) | **Closed (§2.1 Law 1 / Law 1a):** Added **single-root projections** (`project(root) -> View`, zero lifetime solver) and **field-path lock granularity**. |
| **4** | **Pass 1's "link-bound static capabilities" broke Target B's per-tenant OOM budgets and host allowlists.** | **1 seat (verified true)** (Fable #4) | **Closed (§2.2):** Made capabilities **first-class affine values** (Austral model) rooted in `main` (bound to OS vs. Sim platform at link time) and purely attenuable per request (`alloc.sub_budget(...)`, `net.allow_hosts(...)`). |
| **5** | **Production `io(*)` could lower to blocking libc while DST used a simulator, breaking fuel/cancellation containment in production.** | **1 seat (verified true)** (Grok #2) | **Closed (§2.2, §4.2):** Unified `io(*)` to lower to Law-3 non-blocking suspensions on one scheduler in both production and DST; blocking libc I/O on fueled paths fails `laser audit` as a containment break. |
| **6** | **`llvm-objdump` `bl`-banning cannot check `preserve_none` and misfires on AArch64 veneers; Phase 2 hand-written Lean proof risked stalling Target A while emitter stays trusted; Target A Rust-side shim lines were uncounted.** | **2 seats (verified true)** (Grok #3/#4, Fable #5 + minor fixes) | **Closed (§2.3, §3.3, §4.1, §5, §6.2):** Switched `musttail` gate to **Clang LLVM-IR verification** + pinned disassembly golden (with computed-goto as first fallback); made Target A's seam gate an **executable lockstep state machine + CBMC + `IBEX_GC_STRESS=1`**, moving hash-bound Lean proof to Phase 4; fixed A2 to the `.ibc` loader/verifier with Laser-owned `@export_abi` generating Rust bindings + counting both-side shim LOC; weighted Phase 0 syntax scoring 70% structural ceiling / 30% repairability; documented recorded-trace Pilot stubs for cage/host calls. |
