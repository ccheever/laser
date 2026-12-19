# LLP 0049.017.011, Composition by contract, code review — Neon

**Family:** Neon
**Provider/runtime:** Google google/gemini-4-neon via OpenRouter
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results before revisions.
**Input:** Laser-Ibex3.M7rKdG/panel/wrapper198.txt, SHA-256 2731a314bcdcaf2b66ff201a319858f4768c37a7ffc5069257a22cce7d8fffcb

**Review (7bb3d961e, Draft 0049.017.011)**

**Blockers & Remedies**
1. **Unchecked `Layout` and return widths (`compose.lean`, `compose.rs`)**: `Compose.caller` stores `layout` as inert metadata; `finish`, `bind`, and `assign` never check value counts or 32/64-bit bounds against `layout`, and `RecordLit` does not assert `fields.len() == r.fields.len()`. *Remedy*: Enforce arity and `checked`/`checked64` bounds against `layout` in `finish`/`assign`, and assert field count in `compose.rs`.
2. **Inner-call slice aliasing (`compose.lean`)**: `compatible` preserves `.read`/`.edit` modes, but `Compose.call` does not forbid passing the same `.edit` slice twice (or alongside `.read`) to a callee. *Remedy*: Guard `Compose.call` with pairwise distinctness of editable slice slots against all other slice arguments.
3. **Unbound CLI fragment (`inspect.rs`)**: `--compose --proof-input` typechecks `portable.lean + compose.lean + data` with empty axiom output, then prints only `data` without a source digest or semantics version pin. *Remedy*: Emit `.lsrk` and semantics digests in the fragment and check them in `ImageCheck.lean`.

**Semantics, Control Flow, Vacuity & Overclaims**
- **Control flow & unsupported forms**: `Compose.sequence` correctly propagates early `finish` out of `branch` (matching `settle`). `has_call` ignores loops, but `portable.rs` fails closed on `Call`, avoiding unsoundness. Callers cannot contain loops or direct slice ops; leaves cannot call.
- **Vacuity & evidence**: Non-vacuous—`Sample.lean` discharges five visits via `decide +kernel`, `refusal` instantiates rejection on empty memory, and `#print axioms` reports only standard Lean axioms (`propext`, `Classical.choice`, `Quot.sound`).
- **Overclaims**: `ImageCheck.composed` only pairs `root.invoke` (K source model) with `linked` (`charge`/`revisit` binaries) through a Lean-side `if` mux (`provider flag`). It does **not** prove native `settle` dispatch/packing, nor does it tie the `.lsrk` source to the checked binary beyond `Trial.same` (already noted as insufficient).

**Rust Comparison & How K Could Beat Rust**
Comparing this experiment against a Rust baseline using two indirect calls is invalid; shipping Rust with LTO inlines direct calls, passes `Receipt` in registers, and avoids ABI spills. To beat optimized Rust with the same guarantees, K must: (1) prove native lowering of callers (`settle`) with register-passed records instead of fixed memory cells (`12288..12296`), (2) use Lean-proved bounds and disjointness to elide runtime slice checks that safe Rust retains, and (3) benchmark against LTO-inlined, direct-call Rust under identical ABIs.
