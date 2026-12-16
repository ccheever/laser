# LLP 0038, Font coverage cache — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review of the first implementation, research draft and measurements. Each reviewer received the same packet.
**Input:** Laser-FontOwner.ezTWAr/panel/fontowner.txt, SHA-256 e5cd5ee4f6c07cebb317ed3fdd2a071efc8a2aa60176f41a5dcdf7491b936f27

**K owning lazy state — Revise.** Keep the experiment. Private construction couples derived state to retained immutable bytes, and resetting the entire map simplifies invalidation. `edit` makes mutation explicit. Separate initialization flags and implicit zero initialization are less expressive than Rust’s nested `Option`. Document the binding invariant and provide a named cold constructor. Correct the research wording. Rust remembers missing tables. K distinguishes cold order from computed zero, while only the mask records failure separately.

**Individual glyph caching — Withdraw from the default experiment.** The packed key correctly distinguishes cached misses from empty slots across Unicode. Warm queries improve 49% against uncached K, but Face grows from 216 to 344 bytes, fresh-capture peak increases 2,048 bytes, and every integrated comparison against uncached K remains open. Retain the optional benchmark. The sizing trace cannot independently validate the chosen capacity.

**Correctness and verification.** Preserve the distinct ASCII and scalar selection rules. Differential tests and stale-state controls are persuasive. The 46 approved sites establish limited portable checks. There are no functional postconditions or native verification. Exact drop counts cannot establish table identity. Test replacement through the live catalogue with equal-length tables producing different masks, order bits and glyphs.

**Performance.** Shipping Rust lacks equivalent indexing. Even the isolated 7.5% capture win combines several changes. Against equivalent Rust, uncached K loses 22.55% on warm queries and 120.28% on warm masks. Cached K loses 18.85% on queries. Integrated uncertainty establishes no parity. Rust’s indexed lookup already avoids rereading the selected range end. Give K the same optimization using the validated ordering invariant, retain checked loads, and profile ABI overhead on warm hits.

**Most important retest.** Independently rebuild and rerun the paired four-arm comparison on held-out multilingual workloads with fresh and reused faces, recording actual hits, memory and integrated timings. Include real byte-access costs.

**Language change — None justified.** Improve verifier reasoning about masked indices before proposing syntax or weakening checks. Keep shipping Rust.
