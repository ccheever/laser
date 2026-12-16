# LLP 0038, Single-line whitespace — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-SingleLine.M8btD9/panel/singleline.txt, SHA-256 1d77de32eff248230e74986684d4863cee95042de66ed5b429f8048c0f82ad56

# LLP 0038 single-line whitespace review

**Recommendation: revise.** Keep the general K port as an experimental overlay, defer the tuned specialization, and keep Rust shipping. This is from reading the supplied text only; nothing was run.

## Challenges
- **Rust comparisons:** no arm is the natural safe-Rust optimum (an `as_bytes()` scan, inline lead-byte classification, `push_str` of unchanged spans). Stock double-decodes through `peekable`, `aligned` transliterates K's design, and `fused` uses `chars()`. Without that arm, wins cannot be attributed to K.
- **Pilot noise:** identical binaries differ by up to 8% median (ranges to ±20%), and forced checks "beat" ordinary K by 22% on long section. Only effects above roughly 20% are readable, so the value of check elision is undemonstrated.
- **Tuned versus stock (derived from the ratios):** about 70% faster on long clean and 50% on short, but still 17–33% slower on controls, zero, runs and wide. Nav dilutes nearly everything.
- **Verification:** Lean proves no-trap, not meaning. The `Cow::Borrowed` decision and the `0xd8`/`0xe2` prefilter rest on tests alone.
- **UTF-8 and costs:** the dirty path rescans from zero, zero-fills the buffer and revalidates output that is valid by construction. Certified no-trap exports still return through a status code and out-pointer.
- **Fallback:** given `no_trap` and equal-length output, it looks unreachable below 4 GiB, unless `fuel` can exhaust (I can't see its semantics). It is silent and keeps both implementations in the binary; count or debug-assert it.
- **Ownership:** the consumer calls `into_owned()` and then `join`, making 7–9 allocations per nav call. An append-into-buffer API would likely outweigh any scanner gain.
- **Ergonomics and syntax:** the prover rejected index+width loops and the `result.count` contract, so verification dictated the `until` latch shape. Grouped parameters (`i, b: u32`) misread easily.

## Counterexamples
- **Arabic:** `0xd8` leads U+0600–063F, so general K calls `decode` for about half of Arabic letters. No pure-Arabic workload exists.
- **Typographic punctuation:** `’ … – •` are all `E2 80 xx`, common in real titles and absent from the workloads.
- **CJK:** three loop iterations per character; tuned does not fix the wide regression.

## High-value tests
- **Lead-byte neighbours:** all 4,160 scalars under `D8`/`E2` across templates such as `"a {c}"`, `"a\n{c}b"`, `"a{c}\n b"`. Today a false-positive classification is invisible: the every-scalar string exits `normal_clean` at byte 2, and its runs sit far from the specials.
- **Tuned equivalence:** exhaustive byte triples of tuned `normal_special` against `decode` plus `white_text_tag`. By my reading they agree on all bytes, including invalid ones.
- **Shared tag pin:** `white_text_tag(cp)==WS_BIDI` iff `is_bidi_control`, over every scalar.
- **Fallback boundaries:** the fuel limit and inputs over `u32::MAX`.

## How K could beat Rust without losing guarantees
- Return the first dirty offset from `normal_clean`, so the writer copies the prefix and resumes there.
- Prove that output is scalar-aligned spans plus ASCII, given a validated-input type, and drop `from_utf8`.
- Accept write-only output to remove the zero-fill.
- Scan ASCII in chunks with proven bounds.
- Return in registers from certified no-trap exports.

## Does the specialization earn its complexity?
Not yet. Its proof cost is small (four extra sites), but it adds a third hand-encoded copy of the control set, with untested negatives, for wins on 6 ns calls. If K ever ships, tuned should be the version, gated on the equivalence test and a fair Rust arm.

## Sub-RFC
The specialization merits none. The `result.count` rejection and stride certification are frontend and verifier issues. A validated-UTF-8 slice with write-only output does merit a separate sub-RFC, since two ports have now hit that wall.
