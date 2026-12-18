# LLP 0049.014.000, Modular lanes — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/areacode133.txt, SHA-256 07c66d3154dd877fe937f5e700f390213f70ee8f1f716ff0f3d742607c213dbb

### Findings

1. **High — Saturated tests miss the four-pixel carry wrap.** `check.c:saturated` tests widths 16,843,009–16,843,011. The four-pixel loops finish at 16,843,008 pixels in every case. The running sum first overflows at pixel 16,843,010, exclusively in the tail. A broken vector carry can therefore pass these tests. Extend through 16,843,016 to exercise overflow inside a group and propagation into the next group. Include these widths in the private tree replay separately.

2. **Medium — Timing order is confounded with alignment.** `time.c:main` uses `slot=(pos+trial)%count` and reverses the resulting index. For both even arm counts, pass zero always places even-numbered arms in even positions. The second pass generally does not reverse the first pass’s actual sequence. For rows, `shift=(trial/2)%4` further couples alignment to arm position. Generate balanced rotations independently of alignment and reverse each complete permutation. Rerun before interpreting small differences against natural Rust.

3. **Medium — Frozen replay evidence can be overwritten.** `build.py:replay` and `replay.py` both write `scan-extend.json` and `scan-construct.json` under the same Jade directory. Running the follow-up replaces the original compiler’s replay records. Preserve separate, immutable frozen and follow-up directories. Record compiler and checker hashes alongside each replay and validate the frozen hashes before building timing artifacts.

4. **Medium — The reported precision cannot resolve the declared threshold.** `results.py:report` rounds interval endpoints to three decimals. The reported 1920×1080 Opal/natural upper bound of `1.000` could exceed one. Evaluate the criterion against unrounded endpoints, emit the Boolean result and retain sufficient precision. Include both link orders and both K submissions in the evidence summary.

5. **Low — Timed validation permits compensating query errors.** `time.c:run` validates individual queries during warm-up but checks only their aggregate during timing. Swapped or offsetting results can escape detection. Retain individual outputs for an untimed validation pass immediately after measurement, or qualify the full-result-check claim accordingly.

I found no concrete arithmetic error in the supplied modular encoder, evaluator, or current tree schedule. `Table.lean` supports the stated conditional lane-arithmetic claim. Its theorem does not establish entry-state construction, memory behavior, loop induction, or caller correctness.
