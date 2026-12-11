<a id="llp-0012-laser-v2-prior-art-synthesis"></a>

# LLP 0012: Prior Art Synthesis for Laser v2 — What We Pull from Ten Languages

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Sunfish, Pilot, Interop, Verification, Runtime
**Author:** Antigravity, requested by ccheever
**Date:** 2026-12-11
**Related:** LLP 0011, LLP 0000, LLP 0000.000, LLP 0003

## Summary

[confirmed] ccheever, 2026-12-11: read up on the key reference languages for Laser v2 (Go, Zig/TigerBeetle, Erlang/BEAM/Gleam, Blood, Austral, Hylo, SPARK/Ada, Midori/Singularity, Pony, and Odin/Roc) and write a series of focused research LLPs plus this overall synthesis pulling **only what actually serves Laser v2** ([LLP 0011](0011-laser-v2-ibex3-systems-partner.rfc.md)).

[inferred] Unlike Laser v0's broad 48-file survey ([LLP 0003](0003-prior-art-lessons.research.md)) — which had to reconcile both Rust-class systems code and TypeScript-class browser apps — Laser v2 has one razor-sharp lens: **being the fastest, cleanest, cheapest-to-verify, agent-native systems partner for `ibex3`**. Through that lens, ten languages collapse into **one coherent architecture** with almost zero feature sprawl and clear empirical warnings about what *not* to build.

---

## 1. Master Extraction Table — What Laser v2 Pulls (and Explicitly Skips)

| Sub-LLP | Language(s) | Exactly What We Pull into Laser v2 | Where It Lands in LLP 0011 | What We Deliberately Leave Behind |
|---|---|---|---|---|
| **[0012.000](0012.000-go.research.md)** | **Go** | Acyclic module graph; unused-import errors; single compact binary `.lsri` export read per import; layout-shared single compilation for Tier-2 containers; zero proc-macros; one zero-knob formatter; integrated single-binary CLI | §3.1, §3.2, §3.4 | Tracing GC; `nil`; missing sum types; `cgo` stack-switch FFI tax; slow early self-hosting |
| **[0012.001](0012.001-zig-and-tigerbeetle.research.md)** | **Zig & TigerBeetle** | Explicit `AllocCap`/`Io` parameters; zero hidden control flow; lightweight dev error return traces on `fail<E>`; SoA containers (`Soa<T>`/`TypedSlab<T>`); paired caller/callee airlock contracts; single-seed VOPR-style DST; **warning:** custom CPU backends take 5+ years | §2.2, §2.4, §3.3, §5 | Manual `defer` memory safety (UAF/leaks); globally disabling checks in `ReleaseFast`; duck-typed `anytype` `comptime` |
| **[0012.002](0012.002-erlang-beam-and-gleam.research.md)** | **Erlang, BEAM & Gleam** | Isolated per-tenant/per-request failure domains (`ibex3` realms + Laser arenas) with clean abandonment + supervisor recovery; preemptive reduction/fuel budgeting unified across JS and I/O; explicit admission caps/backpressure; Gleam's explicit `@export_abi` | §2.2, §5 | Deep-copying every message; per-process tracing GC; location-transparent clustering; dynamic hot-code reload inside native binaries |
| **[0012.003](0012.003-blood.research.md)** | **Blood** | BLAKE3 content-addressed build cache (**avoiding Blood `GAP-11`'s DefId bug** by hashing callees via `.lsri` interface hash!); generational handles *only* on explicit `Pool<T>`/`OpaqueHandle`; signature-level authority visibility; executable claim-hygiene & builtin-parity CI gates (`health.sh`) | §2.1, §3.4, §4.2 | 128-bit default generational fat pointers (cache bloat + global registry + `GAP-1` false-positive panics); TLS evidence-vector algebraic effect handlers; Julia-style multiple dispatch |
| **[0012.004](0012.004-austral.research.md)** | **Austral** | **First-class affine capabilities rooted in `main` and attenuable per tenant/request** (`alloc.sub_budget`, `net.allow_hosts`); tiny `<1,000`-LOC lexical borrow checker (`with` locks); trap-on-overflow vs. explicit wrap split; required parens across mixed precedence; zero globals/shadowing | §2.1 Law 1, §2.2, §2.4, §6 | Pure linearity with zero deterministic `Drop`/`using`; zero local type inference; explicit `generic [R: Region]` noise in every signature |
| **[0012.005](0012.005-hylo.research.md)** | **Hylo (Val)** | Four parameter modes (`in`/`out`/`inout`/`move` = `let`/`set`/`inout`/`sink`); **Law of Exclusivity**; **Single-Root Lexical Projections** (`project(root) -> View`) so user containers stay safe without `raw` or lifetime annotations; sound `restrict`/`noalias` | §2.1 Law 1 & Law 1a, §2.4 | Stored projections (`[inout T]` inside structs — reintroduces lifetime tracking); multi-root coroutine subscripts |
| **[0012.006](0012.006-spark-ada.research.md)** | **SPARK / Ada** | **Silver-by-default check deletion** (automatically prove 95–98% of bounds/overflow/div-zero checks and delete them in `-O3` codegen for C-identical assembly — powered by `< 20 ms` DBM/Farkas instead of hours of SMT); Bronze-level syntactic frames (`in`/`out`/`inout` + `caps`); per-item assurance grading in `laser audit`; `Ranged<Lo, Hi>` | §2.4, §4.1, §4.2 | Hours-long blocking SMT inside the edit loop; Ada syntax and certification-only tooling |
| **[0012.007](0012.007-midori-and-singularity.research.md)** | **Midori & Singularity** | Crisp split between typed recoverable `fail<E>` and unrecoverable `trap` **abandonment** (zero unwinding through corrupted state); linear exchange-heap zero-copy ownership transfer (`FrameBuffer.publish()`, `HostArenaLease`); **whole-activity flat state machines** (pack connection state in `Pool<Conn>`, never per-`await` heap frames); honest TCB/hardware threat boundary | §2.1 Laws 3–5, §2.2, §4.1 | Managed tracing GC in native systems code; full session-type channel verifiers in Phase 1 |
| **[0012.008](0012.008-pony.research.md)** | **Pony** | **The 2-point `iso` + `val` concurrency core:** linear `move` (= `iso`, zero-copy `Send`) + immutable Tier-3 `Shared*` (= `val`, zero-lock `Sync`) + explicit linear freeze (`FrameBuffer.publish()` replacing `trn`) + recursive `Send`/`Sync` derivation; strict separation of alias modes from security capabilities | §2.1 Law 6 | Full 6-capability matrix (`trn`/`ref`/`box`/`tag`), viewpoint adaptation, recovery blocks; ORCA per-actor GC (up to 21% message-tracing CPU) |
| **[0012.009](0012.009-odin-and-roc.research.md)** | **Odin & Roc** | **Odin:** *"CTTI is Exponential, RTTI is Linear"* (validating 2-regime generics), first-class `#soa`, generational handles, no macros, **warning against implicit `context`** (hides allocation) and premature custom backends (Tilde removed 2026). **Roc:** **swappable Platform boundary (`std::platform::{os, sim}`)**, **wildcard-import ban** for parallel name resolution, arena/SoA compiler validation | §2.2, §3.1, §3.2, §3.3 | Odin's unsafe nullable pointers / no incremental builds / implicit `context`; Roc's pure-functional restriction & opportunistic RC |

---

## 2. Six Cross-Cutting Themes That Lock Laser v2 Together

[inferred] Reading these ten languages together reveals **six convergent engineering laws** — every time we checked an independent language family, the same pattern emerged:

### Theme 1: Safe Systems Without Rust's Borrow-Graph Solver (Hylo + Austral + Pony + Blood)
- **Hylo** gives lexical exclusivity + single-root projections (`in`/`out`/`inout`/`move` + `with` blocks).
- **Austral** proves the linear + lexical-borrow checker fits in **~780 lines of code** (no NLL/Polonius lifetime solver).
- **Pony** shows that `move` (`iso`) + immutable `Shared*` (`val`) gives race-free zero-copy thread-per-core concurrency with zero viewpoint adaptation.
- **Blood** proves empirically why **128-bit default generational pointers fail for cache-sensitive systems code** (global gen registry + false-positive `GAP-1` stale-ref panics + `GAP-6` snapshot checks on every `perform`), confirming Laser v2's choice to keep generational `Handle<T>` strictly on explicit `Pool<T>` / `OpaqueHandle<Tag>` and ban views across suspension points (Law 3).

### Theme 2: Fast Builds & Tiny Disk Space Are Structural, Not Accidental (Go + Odin + Roc + Blood + Zig)
- **Go + Roc:** Strict acyclic module graph, unused-import errors, **no wildcard imports**, single compact binary `.lsri` interface read per import, zero proc-macros.
- **Go + Odin:** Monomorphizing everything scales $O(N^K)$ and stalls LLVM (~70–90% of compile time in Zig and Odin). Compiling Tier-2 containers once with layout descriptors while monomorphizing only hot Tier-1 kernels beats both Rust's compile time and Go's hot-loop dictionary tax.
- **Blood:** BLAKE3 content-addressed caching works across worktrees **only if** callee references hash the callee's public interface hash — never compiler-internal DefIds (`GAP-11`).
- **Zig + Odin:** Both projects spent years trying to replace LLVM with custom backends (`aarch64` still blocked in Zig 0.17; Odin deleted Tilde in 2026) and still rely on Clang/LLVM for optimized release code. Laser v2 rides C11/Clang + Sunfish caching first, with an explicit measured trigger before ever writing a custom dev backend.

### Theme 3: Security & Determinism Come from Explicit Capabilities + One Swappable Platform (Austral + Roc + Zig + TigerBeetle)
- **Austral:** First-class affine capabilities rooted in `main` and attenuable per tenant/request (`alloc.sub_budget`, `net.allow_hosts`) eliminate supply-chain ambient authority and require zero runtime effect-handler machinery.
- **Odin (counterexample):** Implicit `context` pointers hid allocations so badly users demanded `-vet explicit-allocators`. Keep capabilities explicit in signatures!
- **Roc + Zig 0.16 + TigerBeetle:** Swapping one linked Platform (`std::platform::os` vs. `std::platform::sim`) over a unified non-blocking `io(*)` suspension protocol turns production code into a single-seed deterministic simulator (`1,000×` faster fuzzing, bit-identical replay).

### Theme 4: Verification That Pays for Speed (SPARK + `.ibx.ts` + Blood)
- **SPARK** proved industrially (NVIDIA GPU firmware) that **Silver-level automatic check deletion** (95–98% of bounds/overflow/div-zero checks proved and stripped) yields C-identical assembly without requiring PhDs to write full functional proofs.
- **`.ibx.ts` + FDAVS** cut SPARK's hours-long SMT Silver pass down to **`< 20 ms`** pure-Rust DBM/Octagons + Farkas.
- **Blood's `KNOWN_LIMITATIONS.md`** reinforces honest TCB engineering: core-calculus proofs disconnected from the compiler artifact don't prove the binary, and automated parity gates (`health.sh`, `builtin-parity.sh`) prevent doc/compiler drift.

### Theme 5: Isolation, Supervision, and Abandonment Match `ibex3` Naturally (BEAM + Midori + Singularity)
- **Midori** cleanly separates typed recoverable errors (`fail<E>`) from unrecoverable bugs/traps (**abandonment**, no unwinding through corrupted state).
- **BEAM** pairs isolated heaps + off-heap refcounted binaries + reduction budgets with supervision trees and admission backpressure — which maps 1-to-1 onto `ibex3` `RealmTemplate` resets (`33 µs`), `SharedBytes`, deterministic fuel, and Laser request arenas.
- **Midori's *Asynchronous Everything*** confirms packing whole connection state machines into flat `Pool<Conn>` slots (Law 3 `machine`/`yield`) instead of allocating per-`await` heap futures.

### Theme 6: Data-Oriented Defaults & Zero-Copy Seams (Zig + Odin + Singularity + `ibex3`)
- First-class `Soa<T>` / `TypedSlab<T>` (`IBSL v1`), portable `v128` SIMD, linear exchange-heap transfer (`FrameBuffer.publish()`, `HostArenaLease`), and zero-copy `SharedBytes` make the fast layout the default layout across Laser and `ibex3`.

---

## 3. Sub-LLP Index

| Number | Focus | File |
|---|---|---|
| `0012.000` | Go — acyclic binary exports, stenciling tradeoff, toolchain uniformity | [0012.000-go.research.md](0012.000-go.research.md) |
| `0012.001` | Zig & TigerBeetle — explicit `Alloc`/`Io`, error traces, SoA, VOPR DST, backend warning | [0012.001-zig-and-tigerbeetle.research.md](0012.001-zig-and-tigerbeetle.research.md) |
| `0012.002` | Erlang, BEAM & Gleam — isolated realms, fuel reductions, abandonment/supervision | [0012.002-erlang-beam-and-gleam.research.md](0012.002-erlang-beam-and-gleam.research.md) |
| `0012.003` | Blood — empirical lessons on 128b gen-refs, TLS effects, BLAKE3 `GAP-11`, `health.sh` | [0012.003-blood.research.md](0012.003-blood.research.md) |
| `0012.004` | Austral — 778-LOC linear checker, affine attenuable capabilities, lexical borrows | [0012.004-austral.research.md](0012.004-austral.research.md) |
| `0012.005` | Hylo (Val) — mutable value semantics, Law of Exclusivity, single-root projections | [0012.005-hylo.research.md](0012.005-hylo.research.md) |
| `0012.006` | SPARK / Ada — Silver check-deletion ROI, Bronze frames, honest assurance grading | [0012.006-spark-ada.research.md](0012.006-spark-ada.research.md) |
| `0012.007` | Midori & Singularity — fail vs. abandon, exchange-heap transfer, whole-activity async | [0012.007-midori-and-singularity.research.md](0012.007-midori-and-singularity.research.md) |
| `0012.008` | Pony — 2-point `iso`/`val` concurrency core without 6-mode or ORCA complexity | [0012.008-pony.research.md](0012.008-pony.research.md) |
| `0012.009` | Odin & Roc — linear-vs-exponential generics, `#soa`, Platforms, wildcard-import ban | [0012.009-odin-and-roc.research.md](0012.009-odin-and-roc.research.md) |
