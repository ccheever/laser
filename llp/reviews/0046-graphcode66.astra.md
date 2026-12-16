# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/graphcode66.txt, SHA-256 65326a1ce3265ff7fa9d877c207ff83965290042636d6abbe32a70a21c6ade50

**Independent review — no ratification.** The reported agreement supports successful source replay on the captured inputs. It establishes neither native correctness nor general equivalence.

### High priority

1. **W bindings silently establish stronger facts than declared.** `Machine::start` zeroes upper halves, and `flow` treats every W binding as defining X. `initial` tests `w3` but decrements `x3`. With incoming `x3=0x100000001` and length one, a native caller supplying only the low word causes another iteration and an out-of-bounds load. Require explicit zero-extension in the adapter contract or emit a defining W instruction. The same issue affects `cbnz xN` deriving nonemptiness from a W length.

2. **`sweep` is partial relative to its K body.** `lo=1,hi=2` with sufficiently long slices returns unchanged state in K. `Groups` rejects it before Pilot runs. Reversed intervals and oversized cursors likewise diverge. Specify a guarded internal domain and replay the complete public adapter, including unchanged edits on rejection.

3. **Rust capture hides important branch outcomes.** `inside` excludes empty runs and invalid indexed targets. Consequently `cbz x5` taken and `b.hs common` taken receive no evidence from these captures. Scan expectations use equal lengths and zero scratch exclusively. Require explicit edge coverage assertions, unequal lengths, first/last dirty words, self-reads and partially overlapping rows.

### Query and evidence

- `ret` omits the physical X30 read. Register reports collapse W/X access widths. Defined NZCV bits cannot establish the intended producer. Replacing `subs` with `sub` after a comparison can silently branch on stale flags. Report reaching definitions and implicit ABI effects.
- Loan versions count stores dynamically. The query establishes neither version correspondence nor alignment. Separate those obligations explicitly. Matching .043 words inherits no adapter, ownership or relational proof.
- CLI inspection exits successfully despite diagnostics, and JSON replay failures produce plain stderr. Add structured failure results, an optional strict exit mode and configurable independent Pilot and instruction budgets.

### Rust comparison

The capture feature changes accumulation and instruments every row. Its expectations cover selected runs, excluding handlers and general successors. Keep uninstrumented optimized safe Rust, equivalent hand-code callers and shipping Rust separate.

K could gain through retained vector state across validated runs, amortized extent checks and independent change accumulators. Give optimized Rust equivalent placement and validation opportunities. Preserve current-edit reads, failure prefixes and fuel accounting, then measure integrated passes including adapters and validation.
