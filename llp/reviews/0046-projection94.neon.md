# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/projection94.txt, SHA-256 7c7ed410973678e5c5391a54647f33ed86c8426ba9ffdde6cef5850c89b179a3

### Rust Comparison & Winning Path
0046.047.003 compares inlined safe Rust (where LLVM elides checks) against K carrying uneliminated helper checks and `@export_abi` overhead. K can beat shipping safe Rust with identical guarantees across non-inlined private calls, multi-pass `validated` invariants, and explicit block-strided storage units—erasing per-element checks via Lean certificates without `unsafe`, where Rust keeps runtime guards.

### Architecture Comparison
- **Dedicated argument projection schedule (recommended):** One plan maps immutable flat integer record params to scalar CheckIR slots across serialization and Pilot. Smallest trusted translation base (TTB), zero runtime ABI change, no Lean edits, fail-closed fallback.
- **Full proof-IR scalarization:** Also handles local records and `row()->Row`, but prematurely expands TTB and Pilot trace-alignment risk.
- **Private ABI specialization:** Violates no-ABI-change, couples verification to calling conventions, and erodes explicit machine layout control.

### Risks & Simple Sound Design
- **Source mapping:** `Checker.lean` requires `cf.params.length == args.length` and binds `substIneq` by `VarId`, while `CalleeMeta::len_max_by_idx` uses source parameter indices. Expanding records shifts indices—map `len_max_by_idx` to projected `VarId`s, key fields by `(LocalId, RecordId, FieldIdx)` to prevent silent field-swap TTB bugs, and extend `contract_ranges` for projected `FieldGet`.
- **Execution & tracing:** Pilot currently logs one opaque value per `RecordLit`/`FieldGet`. Share one `RecordProjPlan` so Pilot traces projected fields in declaration order, never double-evaluates trapping field args, and skips tracing forwarded immutable params.
- **Verification:** Parameter projection alone cannot clear `fetch` in `positions.lsrk` because `row()->Row` returns an opaque record and uses `>>2`/`&3`. Keep returned/unknown records opaque; allocate records all-or-nothing; no automatic production adoption.

### Two Trials
1. **Transitive `Range` + adversarial matrix:** Prove 3/3 Lean sites on `read->forward->fetch`; test swapped fields, trapping field arithmetic (lockstep Pilot trace/trap), mutation, and slot exhaustion.
2. **Non-inlined typed gather vs Rust:** Pass projected `Row`/`Word` into checked private helpers (isolating parameter projection from record returns), measuring eliminated checks, Arm64 instructions, and loop vs ABI timing against flat K, `--force-all-checks`, and non-inlined safe Rust.
