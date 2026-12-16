# LLP 0035 closed outcomes review — Neon via OpenRouter (google/gemini-4-neon)

**Date:** 2026-12-13
**Method:** Independent read-only review. Independent packet with the proposed experiment, research, prior generated bindings, compiler sources and K and Rust controls. No reviewer saw a peer response.
**Input:** Laser-Outcomes.cUcEkh/panel/outcomes.txt, SHA-256 e0b8bed4ed56c8c3fb8db5b4d9fb7372c103b6b9dcc490872d8bab6330fa2d49
**Redacted:** No substantive redactions. Trailing whitespace normalized.

### Prioritized Findings

**1. Fix FFI UB, C switch fallthrough, and stale-link holes** *(Pre-experiment fix)*
Baseline `outcome.rs` fails to compile (`Outcome: Default`), marks `classify` `unsafe`, and passes `*mut Outcome` (`#[repr(u32)]`) directly to C’s `struct { uint32_t tag; }`. Any invalid tag from a stale or hostile binary is immediate Rust UB. Meanwhile, `outcome.c` emits `switch (_ms_5.tag)` without a `default:` trap or return—C UB if called with a bad tag from native C. Standalone exports (`laser_classify`) also lack ordered variant signatures in their link symbols, letting stale Rust callers link silently across reorders. Fix all three before the experiment: cross FFI as a raw `u32` (or `#[repr(C)]` single-`u32` struct), validate via `from_tag` before constructing enums on both returns and callbacks, trap on `default:` in C, and mangle ordered variant names into link symbols and bridge identities.

**2. Fieldless sums under-deliver against the Rust comparison** *(Adoption gate)*
Shipping Exact3 Rust has no foreign boundary and uses payload-carrying `Option<usize>`/`Result<T, E>` (e.g., `Directory.get`, `claim_run`). Fieldless sums only replace flat status integers like `settle`’s `0/1/2/4`; they leave sentinel values, split `(status, edit next)` out-parameters, and positional row triples untouched. Ergonomically, forbidding wildcards catches added cases in K and Rust, but TypeScript numeric enums remain structurally compatible with `number` and each other. Require the experiment to test whether fieldless sums actually prevent caller bugs beyond `settle`, and explicitly bound nominal confusion in the TS bridge (`Bindings` currently deduplicates structurally).

**3. Keep tag validation, ownership, and byte loans strictly ordered** *(Pre-experiment fix)*
Because fieldless sums are `Copy`, they sidestep payload ownership (`LSR1005`), but they do not enforce retryable state on domain refusal versus session poisoning on trap. Before running the experiment, ensure `owner.rs` checks trap/poison status before validating tags (without requiring `Default` on enums), preserves `Arc::ptr_eq` route checks, and ensures TS `Marshal::read` validates enum tags *before* borrowing `byte_view` loans so malformed JS numbers never leak or invalidate a loan.

**4. Boundary overhead widens the gap unless `no_trap` proofs optimize the ABI** *(Adoption gate)*
Baseline owner calls already trail shipping Rust by ~26–29%. Adding an `out_ret` pointer and `from_tag` check adds cost that inlined, niche-optimized Rust enums avoid. K can beat optimized Rust only by exploiting its Lean `certify no_alloc, no_trap` proofs: eliding the `LaserError` status channel on proven `no_trap` exports, returning the tag in a register, and emitting bounds-check-free C (with LTO) where Rust retains slice or panic checks. Gate adoption on whole-operation latency against both raw-`u32` K and shipping Rust.
