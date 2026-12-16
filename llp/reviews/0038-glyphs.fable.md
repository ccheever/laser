# LLP 0038, Cached glyphs — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the initial cached glyph implementation, two compiler proposals and Rust comparisons. See LLP 0038 for revisions.
**Input:** Laser-Glyphs.NwX8n8/panel/glyphs.txt, SHA-256 b70b5f653241e586976994733110b9de568e379218a451bd1529355551575ee6

## Verdicts

- **LLP 0038 extension: keep as an experiment, revise, do not adopt.** Production Rust stays.
- **.002: keep**, minor revisions.
- **.003: revise.** Keep the alias isolated.

## Critical objections

**0038**

1. No workload shows affirmative parity. The method defines separation but no equivalence margin, and "open" is not parity.
2. Walk and full gains over ship vanish against prior (0/12), so they belong to line geometry. Layout and `one` run about 5–14% slower than prior and 10–25% slower than ship on the short inputs.
3. K versus aligned is mostly open, so the loss sits in the adapter: a 256-byte window zeroed per run, a branch per `next()`, cursor round trips and duplicated boundary detection. Aligned versus prior is never reported.
4. Section's four wins are all RTL runs of 64+ glyphs against `chunk_by().rev()`; shipping's hand-written loops are never timed there. Every LTR row loses, by 52% at one glyph. Direction, length and cluster shape are aliased, and the `rtl` row is LTR.
5. `finish()` checks consumption only in debug builds, and `next()` past the end returns stale scratch. K groups by cluster key, the painter by cells; their agreement is assumed.
6. On NaN, K writes a prefix and then returns invalid, contradicting the test's name, and the adapter panics. Shipping's behaviour is not shown.
7. The unprovable outer invariant is a third compiler gap with no RFC. Its unreachable `break` would silently return a short pen.
8. Syntax: an in-band `valid` and `open: u32` in a forgeable cursor beside `Result`; `inside!=inside`.

**.002.** `f32_to_f64(16777217.0)` silently narrows a literal, and out-of-range literals reach a C cast. Pilot tests cover only −0 and that literal.

**.003.** The whitelist admits `u8`, `u64` and `f64`, so padding and alignment matter, yet only a uniform 4-byte row is tested and the host asserts size alone. The law checks parameters while `record_views` scans every local. The new `in`/Copy rule also reaches IBSL views. Re-exporting moves type ownership into generated code; a host-declared `repr(C)` type with generated offset assertions avoids that.

## Blockers

**To keep the experiment:** release-mode checks in `finish` and `next`; a NaN and ±∞ differential against shipping; the invariant gap filed; every `Err` behind `expect` named, including fuel; Pilot subnormal, NaN and infinity cases; padded-row and non-parameter view tests.

**To adopt:** every workload inside a preset equivalence margin against both controls on both links and a second architecture; a factorial section benchmark timing shipping's loops; a painter differential on adversarial cluster and cell groupings; measured stack; a host decision on type identity.

## Beating both Rust arms

- One fused export per run: detect boundaries once, return group ends and write positions into a host-owned run-length slice. This removes the window, cursor and re-detection.
- An infallible wrapper, since `&`/`&mut` already proves disjointness.
- Cross-language LTO or per-line batching for short runs.
- Vectorised widening and boundary masks, with additions kept sequential.
