# LLP 0049.017.010.003, Moving machine control flow — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/movefinal178.txt, SHA-256 919868775d92957da4b8fbabef310b5a81273e483eb63cb8e5abd70e85e0e54a

No material residual defects found in placement, binding, premise use, or testing within the stated partial model.

- **Placement**: `PlacedWalk` binds `Fits ws address` to each linked image's unslid address while `Protects` quantifies over runtime `e.origin` under `Fits` and `Apart`, matching the stated loader/ASLR boundary. `Apart` and `Ranges` consistently compare byte-addressed image/slot intervals against word-addressed scratch (`v 1`), verified by boundary examples in `Wrong.lean`. `Willow.transfer` enforces `target.length = words.length`, so `placed.image.2` transfers without silent envelope drift.
- **Binding**: `verify` reads instruction words directly from the linked binary at `file_offset`, checks equality with `laser query`, embeds those words in `Plans.lean`, and tests a mismatched-symbol refusal. Rust's `alternative` helper asserts identical portable definitions, signatures, and frames across Willow variants.
- **Premise use**: `Relayout.transfer` and `MoveEdit.moveEdit` recheck `frame.check` on target words rather than assuming frame inheritance; `protects` derives write bounds from `authoredLog`, `alignedRun`, `Ranges.code`, and `Apart`. All top-level theorems check clean against standard Lean axioms.
- **Testing**: `Wrong.lean`, `compare.rs` (guard-cell checks across all 14 supplied-table arms), paired forward/reverse placement runs, and Willow's `n = 65536` kernel counterexample cover the target paths.
