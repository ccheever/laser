# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/ownerarg409.txt, SHA-256 a979244dd23f51a31d00aef93e99550d8fc104020377f51288a484d6c473e91e

**Verdict:** Saying no plus an external Rust adapter wins today; demand is one 343-line owner (`CorePagedColumn`), already unblocked by splitting.

**Options:**
**No/adapter:** Zero compiler, Wasm schema, or Lean proof cost; a thin Rust wrapper restores named `CoreSlotId` construction over split scalars.
**Typed scalar expansion:** Only justified compiler experiment. Reusing `check_result` to flatten plain `Copy` scalar records into register args avoids exchange-pointer aliasing and keeps Lean proofs unchanged (C shims reconstruct the record). Costs: arity cap, per-field `bool`/`u8` checks, and Wasm JSON schema/hash updates.
**Packed pair:** Overfits 2×`u32`; adds bit-packing complexity without generalizing.

**Rust comparison & K speedups:** Benchmarking K's checked FFI call against an inlined Rust column conflates boundary overhead with input shape. K can get faster while preserving guarantees by eliminating redundant `core_pages_get` calls in `remove`/`insert`, returning small records in registers instead of out-pointers, and batching via slices.

**Minimum experiment:** Flatten `In` plain scalar records (≤4 fields) for `CorePagedColumn` and `GcBreakPage`. **Rust control:** Equal-policy Rust, both direct and behind a matching session FFI. **Withdraw** if the adapter matches speed within 2%, Wasm grows >5%, or any nominal-swap or private-message check fails.
