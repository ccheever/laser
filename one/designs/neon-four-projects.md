# Rewriting Four Large Rust Systems in S

## 1. What changes in the design, and what stays?
**Stays:** One Typed CoreIR as the single semantic source of truth (exact widths, explicit `TrapIf`/`Drop`/`Move`, effect masks); Clang/LLVM for optimized codegen rather than a custom optimizer; and SMT-LIB2 proof emission instead of the hand-rolled Python prover that `RESULT.md` showed broke the TCB cap and produced 6 soundness bugs.

**Changes:**
- **Modular compilation & host:** Replace whole-program monomorphization in Python and flat `use`/implicit-name scoping with explicit module namespaces, separately compiled CoreIR interfaces (`.lsri`), content-hashed caching, and a compiled compiler (Rust or self-hosted S).
- **Hardware, GC, and abstraction tiers:** Extend CoreIR beyond value-only `T[+]` and `pieces_pool.h` with pluggable allocators, swappable trap hooks, a `RawMem`/MMIO effect (for the phone OS and generational GC), fat-pointer interfaces (`{data, vtable}`), explicit-capture closures, and stackless `wait` state machines that own lists.
- **Zero-copy Rust interop & debug info:** Upgrade the Door Backend to `repr(C)`-compatible layout guarantees with bidirectional `.h`/Rust shims, and add source/variable metadata (non-SSA `-g` C or direct LLVM IR for DWARF/PDB).

## 2. Missing things: easier or harder than today's S?
**Easier:**
- **C header & bidirectional calls:** CoreIR's single layout, ownership, and mangling table generates `.h` and bidirectional Rust/C shims from one source of truth instead of syncing four AST walkers.
- **Waiting for files, network, and threads:** Explicit CFG edges, explicit `Drop`s, and the `Waits` effect bit let one pass lower `wait` functions into state machines that own lists and clean up on cancellation.
- **Programs without an operating system:** `Allocs`/`Traps` effects and single-point `TrapIf`/allocator lowering let modules ban heap/OS use statically and swap bare-metal hooks instead of fighting libc/pool macros.
- **Functions that bring values along:** Captures lower into generated environment records checked by CoreIR's existing `Move`/`Drop`/borrow pass, avoiding `own.py`/`body.py` desync.
- **Values for several implementations (runtime/ABI):** Explicit layouts and effect masks make fat-pointer vtable lowering mechanical — though **harder for the prover**, which loses closed-world callees and must verify against interface contracts.

**Harder:**
- **A debugger:** `DESIGN.md`'s flat SSA C99 and mangled symbols erase local variable lifetimes and frames compared to closer-to-source C, requiring explicit debug metadata and non-SSA `-g` lowering or direct LLVM DWARF.
- **Cheap builds at 1M lines:** Python whole-program monomorphization plus C99 emission adds an upfront pass that scales worse immediately until split into separately compiled CoreIR units (though hashed CoreIR eases caching once split).

## 3. What breaks first at a million lines?
**Build time, RAM, and incremental invalidation break first:** Python-hosted whole-program monomorphization emitting huge C99 translation units into Clang `-O3` blows memory and causes multi-minute rebuilds on single-line edits once generic specialization (UI widgets, collections, closures) explodes code size. Close behind (around 50–100k lines), flat `use` scoping and implicit unresolved-name wiring collapse modularity and cache keys, followed by heavy glue friction across the S↔Rust seam where Rust's borrowed/trait graphs meet S's index-only `T[+]` world.

## 4. Migration order (usable at each step) and first standalone win
1. **Unify typechecking, borrow checking, and C codegen onto Typed CoreIR** (reusing `r/syntax.py` and keeping existing `stops`/blocks running beside it). **Worth having even if we stop here:** kills `MISTAKES.md` classes 1, 2, and 5, cuts build CPU ~35%, and creates the single layout table.
2. **Generate bidirectional C/Rust `.h` headers and `repr(C)` shims from CoreIR** so S modules can embed inside the Rust systems without hand-written C.
3. **Move `stops`/prover and `fast` blocks onto CoreIR via SMT-LIB2** (CBMC only as bounded fallback), unifying checked traps and proofs while capturing the ~25× proof speedup without a hand-rolled solver TCB.
4. **Add explicit namespaces, `.lsri` separate compilation, debug info (`-g`/LLVM IR), and port hot compiler passes off Python** before crossing ~100k lines.
5. **Add the remaining primitives on CoreIR in order of leverage:** freestanding/custom-allocator/`RawMem` (OS + GC), interfaces + closures (UI + drivers), then owning `wait` coroutines + async I/O (server).

## 5. Still build a language, or do it in Rust with better tools?
**Do it in Rust with better tools** (keeping S at most as a small verified-kernel leaf language, not expanding it to replace 2.65M+ lines). Adding freestanding/`no_std`, raw pointers for a GC and kernel drivers, trait objects, closures, async I/O, six-platform ABIs, DWARF debugging, and 1M-line incremental builds to S means spending years rebuilding most of Rust while eroding the tiny semantics that made S verifiable — all across a painful multi-year S↔Rust boundary. **Confidence: 85 / 100.** I would change my mind if (1) a disciplined Rust subset with fast-build and verification tooling (Cranelift dev backend, thin crates, banned proc-macro/trait sprawl, MIR-level law/fuzzer/SMT checking) still trails by >3× on iteration time or agent reliability, **and** (2) a modular S prototype with Rust FFI, interfaces, closures, async, freestanding mode, and debugging ships a ~200k-line slice of one system faster and cleaner than Rust without breaking S's small TCB or prover.
