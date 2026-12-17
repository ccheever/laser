# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/alienrev100.txt, SHA-256 a3c659c85e755bfe1fe8296be1a7a4c1093528c25f6f98fcc783de17b5ffb167

**Go/No-Go Decisions (Revised Trials Only; No Promotion)**

- **001 · Loan facts — GO (diagnostics only):** Sound origin/unit separation for `packed.lsrk` and `chain.lsrk`; note `carry.lsrk` lacks `validated`, and no check removal is authorized.
- **002 · Replay — GO (bounded observer):** Good inside-call second-visit fault design; must bound trace memory and ensure the observer does not share candidate argument-evaluation bugs.
- **003 · Placement — GO (byte-identity check):** Closes the exact gap in `check_programs.py`, which currently hashes `laser`’s own `graph['code']` words without independent assembly or disassembly.
- **004 · Machine calls — NO-GO (defer):** `stages.lsrm`’s `channels` is two `perm` words (`exchange` is one), and `0048.006` shows call boundaries cost up to 1.50x vs inlined Rust.
- **005 · Lengths — NO-GO (defer):** Existing `requires` preserves failure order and sentinels; complete the source-delta audit before touching the parser.
- **006 · Elements — NO-GO (defer):** `swaps.lsrk` has only three element-typed lines; audit real second clients after factoring validation before adding generics.
- **007 · Results — GO (inspection only):** Inspect linked disassembly after strongest `joined`/`hinted` LTO controls before any projection pass; no compiler changes yet.
- **008 · Specialization — GO (checked cells only):** Retained-vs-inlined checked measurement on `carry.lsrk`’s 4-word caller is sound; block discharged cells until independent proof exists.

**Material Blockers**

- **Independence of evidence:** `check_programs.py` trusts `laser`’s emitted `word` hex; `003` must independently assemble and disassemble linked object bytes. `002` shares Pilot’s runtime and needs an external oracle for argument-eval order.
- **Missing data:** The `cache_use` script truncates inside `inspect()`, omitting all disassembly and Rust timings (`007`). Surviving guard counts on `carry.lsrk` (`008`), token deltas (`005`), and second-client inventories (`006`) are absent.
- **Rust controls:** `0048.006` proves non-inlined Rust hid 1.22x–1.50x losses at 16 pixels/single tiles where inlined Rust hoists batch checks. Controls must allow optimized/shipping safe Rust full inlining, LTO, slice/chunk hoisting, and optimal store order—never force losing call boundaries.

**How K Can Beat Safe Rust (Same Guarantees)**

Safe Rust cannot elide data-dependent bounds checks (`incoming.tail(a)`, `incoming[a>>2]`, `a[pairs[j]]`) without `unsafe`. K can beat optimized, inlined Rust with identical guarantees by using caller-side `valid()` proofs to discharge inner-loop data-dependent checks, fusing/inlining proven callees to erase the `0048.006` call-boundary tax, and independently verifying linked SIMD schedules (`003`) without LLVM codegen regressions.
