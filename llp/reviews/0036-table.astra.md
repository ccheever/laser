# LLP 0036 grapheme boundaries — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the grapheme research, RFCs, comparison and source excerpts. Dispositions are in LLP 0036.
**Input:** Laser-Text.d2IiQh/panel/table.txt, SHA-256 7cf88be09fe1d2651983b26e999929638d3d3678e7ec5316d4af7b48d4a86a60

**Proceed with the second experiment. Defer adoption and compiler-wide inlining changes.** Both RFCs address genuine obstacles without expanding the trusted ABI.

### 0036.000 — Visibility

Approve the proposed direction. `pub` is a reasonable explicit script boundary. However, it couples K module sharing to script compatibility. Document that limitation and the breaking change for existing ABI-only exports. Verify that hidden functions retain their original certification obligations after export selection, including unreachable functions. Inspect actual linked symbols alongside generated metadata.

### 0036.001 — Private ROM

Approve. Reusing Beam’s immutable storage eliminates caller-controlled properties and framing costs. Reuse the existing type parser and literal decoder wherever possible. Test empty literals, embedded NULs, escape round trips, and attempts to derive editable aliases. Verify that changing one property byte invalidates cached native and Pilot artifacts.

### Correctness and ownership

Scalar count plus one is an upper bound, not exact boundary storage. Charge the counting pass to both implementations. Check capacity before every write, including the endpoint, and guard count overflow at the script ABI limit. Preserve exclusive scratch ownership and discard partial results on failure.

Test ASCII transitions involving Prepend, combining marks, CRLF and malformed trailing bytes. Include an isolated Indic linker followed by a consonant to expose the reference’s limitation.

### Performance

K remains 26–50% slower than equivalent Rust on offsets. The isolated 10–17% inlining gains are promising but insufficient. Prioritize vectorizable ASCII detection, contiguous offset filling between CRLF exceptions, and compiler-proven elimination of redundant bounds checks.

Keep validating Rust diagnostic and retain `&str` Rust as the adoption competitor. Beating shipping Rust looks plausible. Beating equally optimized Rust across all eight workloads remains unproven. Preserve the existing statistical gate.
