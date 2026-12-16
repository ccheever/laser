# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode368.txt, SHA-256 94df4fad04d735770a99f933f601c4ed8c7a0439b55a32edfb3a66c920d91a0c

**Review (no adoption/ratification)**

**Existing tests:** `outcomes/host.rs` and the 9,240 model traces verify short-circuiting, `Arena` `on_err_drops`, `tag8` bad replies, reentry, and stale bindings. Missing coverage: Wasm `status32` errors (`2n<<32n`) and malformed replies, `publish` refusal (`return 9` is dead in the 9,240 traces), pure trapping LHS before a host-call RHS (`put(1/d, tick(n))`), `ensures`/`fail_sum` rejection, and independent `no_gc`/`fuel` helpers.

**Concrete defects & risks:**
- **Silent answers (Wasm):** JS `ToInt32` coerces `undefined`, `NaN`, or `2**32` passed to `bool`/`u8` exports into valid `0`, and truncates fractional `tag8` import returns (e.g., `65536.9`) to `65536`.
- **ABI/namespace (Native):** A K `pub fn` named `__k_hook0` collides with generated trampolines in `pub mod host`. PID-only scratch dirs in `host_cmd.rs` risk concurrent-build collisions.
- **Ownership/overhead (`frame.rs.in`):** `RefCell` on `error`/`panic` duplicates the `active` guard; storing `*mut H` avoids `UnsafeCell<&mut H>`.

**Rust comparisons & speedups:**
Native 4.5 vs 2.57 ns pits an un-inlined C ABI, two-level vtable (`h->ops->f{i}`), `RefCell` frame, and per-callback `catch_unwind` against fully inlined Rust. Preserving guarantees, K can close this via cross-language ThinLTO (inlining `__k_enter`, devirtualizing `ops`), replacing `RefCell` with `UnsafeCell`, single-indirection tables, and `cfg(panic="abort")` skipping `catch_unwind`. Wasm `+0.46%` already matches tagged Rust; Wasm multi-value could later eliminate `status32` `BigInt` packing.
