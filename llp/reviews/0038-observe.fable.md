# LLP 0038, Observing inline boxes — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the proposed observation port and preview timings. LLP 0038 records subsequent changes and tests.
**Input:** Laser-Observation.SF0vIK/panel/observe.txt, SHA-256 c5229608e1af7c99a1909c12af367a85e033d6d03371243432cea393e70f59d1

**Disposition: revise; keep shipping Rust.** This is from reading only: nothing was run and `paths.txt` was unseen. I traced each action bit, edge reversal, opening and step charge against the removed Rust and found no divergence, but the evidence does not support adoption.

**Evidence and Rust comparison**
1. K is slower than ship on 11 of 12 preview layouts (+2% deep to +31% nested). The rtl lead (−6%) sits inside K's own 9% repeat spread. K tracks prior within 5% except rtl, so the gap mostly predates this change and totals cannot attribute it.
2. `controls.py` builds matched inline and `call` only. The ABI variant in method.md is missing, and nothing repoints `chosen` in `steps.rs`, so the isolated section has no Rust side. Unknown arguments silently build matched inline.
3. Matched Rust is K-shaped (pack rows, unpack actions), so it prices only the boundary. Link caching is language-neutral: add a direct Rust batch with cached links and no rows, and judge parity against that.
4. method.md never defines parity, only how a difference resolves.
5. `removed` is 0 in every coverage row, and 17 of 21 capture/boxes rows make no calls. Add a timed trimmed-space workload and treat zero-call rows as noise checks.

**Correctness, ownership, resumption**
6. The seeded duplicate-observation tests go through `step` (`&mut 0`), so they replay one-row windows only. Replay a full window.
7. Parent links moved from attachment to observation, but `trace member` omits `parent`. Print it at Attach.
8. "Discard a partially installed batch on panic" overstates: only the cursor is poisoned. `insert_member` can unwind between `indices.insert` and `members.push`. Reserve first, or correct the comment and test drop after that panic.
9. Ancestry is checked twice (Rust assert, K loop), and K cannot see across a yield. Name Rust as the owner.

**K syntax**
10. `r.index` is read twice (check, then store) and `r.begin` up to five times, though `r.end` needed a guarded local. Bind `index` and `begin` once so the validated value is the stored one.
11. `zero` is unnecessary: `var child: u64=0` matches `var action: u32=0`, and `stop>0` already takes a literal.

**Beating Rust without an extension**
12. Hoist the per-call mode and branch on `forced` outside the loop. 5,158 of 5,894 rows are already seen and need only prior bits plus the open test.
13. Precompute "end advance nonzero" as a visit flag. This drops two fields and the float conversions.
14. Keep static box facts in a per-paragraph read-only slab and move member state into edit columns beside `adjacent`. That removes packing, unpacking and the eight-row zero-init that one-row windows pay; allocation stays in Rust.
15. 1,483 visits still hash, including every cell's innermost box. Try a dense key column and measure heap separately, since it will change.
16. Confirm fuel is charged once per window rather than per row.

The typed view is ergonomic, but flag packing is the cost. Items 12–14 remove it with existing forms, so no language machinery is justified yet.
