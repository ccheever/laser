# LLP 0038, Publishing inline rectangles — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the proposed publication port and preliminary measurements. LLP 0038 records subsequent changes, tests and decisions.
**Input:** Laser-Rectangles.7g4x0W/panel/rectangles.txt, SHA-256 174fbd34ce92fffd9796bb8ff0cd35a77ba24b81b1dd98243403f75557d02481

## Disposition

**Accept as an experimental port with revisions. Block adoption.** Keep shipping Rust. The preliminary results establish neither parity nor a publication-specific regression. Continue to the next experimental section once correctness, ownership and baseline measurement gaps close.

## Adoption blockers

1. **Removed-member semantics differ structurally.** Prior Rust skips any removed, runless culled member before accessing its interval. K constructs the border first and rejects a removed member with `final_position != 0`. Establish that such members cannot have fragments, or preserve the reference skip unconditionally. Test a removed member with multiple fragments and unusable geometry.

2. **Dense keys need an integrated identity test.** Construct a child observed before its parent, with paragraph indices different from member indices. Force vector reallocations, duplicate descendant observations, equal sort keys and reversed visual fragments. Put child part zero at parent position two, with different final ordinals. Assert stable order, deduplication, parent node, child extent, physical edges, style, baseline and every cursor transition against prior Rust.

3. **Credit equivalence leaves latency unresolved.** The iterative skip preserves the reference charge but can execute 32,768 native calls within one step. Measure worst-case poll duration for leading, intervening, trailing and exclusively removed members. Compare suspension traces through cleanup, including cancellation and line retirement. Verify no member key escapes its originating line.

4. **The supplied benchmark is incomplete as written.** `run` declares `_name` but uses `name`. `section` expects one borrowed row and returns `InlineRect`, while the timing loop supplies a vector and expects `usize`. Publish the actual generated harness, consume every result, and verify equal replay counts and checksums. Zero-call corpus workloads are regression controls only.

## Correctness and authoring

The floating-point subtraction is exact for these integer endpoints and subsequent saturation appears equivalent. Add adjacent representable values around both saturation thresholds and ±1/64, opposite extrema, reversed endpoints and NaN rejection for matched atomics. Compare forced, optimized and native outputs independently against prior semantics.

The one-row read-only view and named records are reasonable. `+%` obscures the proven nonoverflowing successor. Prefer ordinary checked addition where certification permits. Shared constants still leave numeric range assumptions and magic numbers in matched Rust. Generate validation and symbolic tags together. No language extension is justified yet.

## Performance

The preview shows single layout **17.9% slower than shipping**, yet 1.5% faster than prior at the median. Attribution remains open. Require direct, mapped, inline, out-of-line and ABI comparisons under both link orders. Define an explicit noninferiority bound for parity and report uncertainty, stack usage and temporary traffic alongside allocations.

Profile scalar replacement of the 104-byte query, specialize common own rectangles, and lower proven nonnegative saturated subtraction directly to integer operations. Preserve NaN rejection, ownership, certification and exact credit boundaries. Give optimized Rust the same algorithmic opportunities and rerun isolated and integrated comparisons.
