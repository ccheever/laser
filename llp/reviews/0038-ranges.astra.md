# LLP 0038, Cached source ranges — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the initial cached source ranges port, research and Rust comparisons. See LLP 0038 for revisions.
**Input:** Laser-Ranges.8Acny9/panel/ranges.txt, SHA-256 4a3ad15aba35953977cea8d6f8c7906b27844b12d0f5643b8408d9780a0e3f44

## Recommendation

**Keep the experimental section with revisions. Do not adopt.** Continue to the next experimental section after closing the contract and test gaps. Retain Rust in production and carry the performance deficits into the integrated optimization pass.

## Correctness and ownership

The next-greater-key interpretation agrees with the supplied shipping loops, including omitted leading scalars, RTL traversal, clipping and independently mapped endpoints. The exhaustive subset oracle is particularly valuable.

**Blocking contract correction.** Explicit mappings require exactly one row per Unicode scalar in the clipped segment. Document this as an entry assumption alongside UTF-8 validity, aligned endpoints and cursor provenance. For example, `éa` with three source rows takes the ASCII shortcut and maps key 2 through row 2 instead of scalar row 1. The current Flow construction appears to exclude this counterexample. The exported function cannot establish that exclusion itself.

Rust retains ownership, the scratch loans are disjoint, and failed windows remain unpublished. Preserve these properties. A forged cursor with `next=0`, `stop=1`, `valid=1` bypasses initial mapping and emits its supplied span. Keep resume construction private and explicitly bind it to unchanged run inputs. The 223 approved sites establish no semantic guarantee here.

## Tests and ergonomics

- Add integrated differential cases with collapsed whitespace, discontinuous source endpoints, multiple clipped runs and empty intermediate glyph slices in both directions.
- Compare actual one-credit poll traces. `long.py` discards `Pending` events and checks resulting lines, so it cannot substantiate identical schedules. Measure worst-case poll latency for enormous clusters.
- Group immutable run arguments behind a generated named interface and centralize span packing and unpacking. Existing record loans suffice. Defer mutable-record language changes until another case establishes demand.

## Performance

K loses eight of twelve sections against inline equivalent Rust and eight against out-of-line Rust. Shipping layout loses to K on zero inputs, while K regresses on six. Four improvements over prior layout justify continued experimentation. Open comparisons establish no parity.

The section’s shipping label measures reconstructed Rust. The supplemental full capture excludes painting. Neither establishes shipping visual parity. Report stack high-water costs alongside the additional eight requested heap bytes in full layout.

Prioritize specializing identity and ASCII paths outside the glyph loop, processing cluster interiors in tight counted loops, and eliminating terminal multibyte suffix counting when the mapped endpoint is already known. Prototype compiler-supported direct initialization of Rust-owned output with checked prefix publication. Preserve floating-point addition order and failure semantics.

Give optimized Rust the same algorithmic improvements, then rerun paired section and integrated comparisons under both link layouts.
