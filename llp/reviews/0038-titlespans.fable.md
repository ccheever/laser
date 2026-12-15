# LLP 0038, Reusing title text — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-TextSpans.3mTNrG/panel/titlespans.txt, SHA-256 82fd828a926f6192b41915741827034baa4a83ccc1d91a834e3a0450cd847803

**Recommendation: revise.** Continue the experiment, but fix the comparison set and tests before the full run. Don't land the LLP 0038 text as written, and no RFC yet.

**Correctness**
- I traced `normal_window` by hand and against `window.s` and found no unsound cut. Both flanks match the Lean `Before`/`After` shapes, anchors are always bytes 33–127, and cuts land on ASCII, so `text.get` cannot split a scalar.
- That rests on tests alone. `normal_window` has no `ensures` (bounds, anchor bytes), and the link from `normal_clean` to the Lean fixpoint is unproven.
- The production fallback is silent, so a bad window would go unnoticed. Count it.

**Tests that could fail**
- `long_combinations` never moves a cut: two of 15 symbols are stable, so a stable 16-byte block is about 10⁻¹⁴ likely. The per-scalar tests are under 64 bytes and skip the window.
- Add ASCII-heavy fuzz with two or more dirty sites at every length mod 16, plus arbitrary-byte properties on `normal_window`.
- Run the seven tests against Local, Spans and armwindow. The harness only compares summed output lengths across arms.
- Run a non-arm64 target. `arm.rs` refuses to compile elsewhere, so "portable" is measured on one architecture.

**Fairness and cost**
- The −62% to −96% wins are algorithmic and against scalar Rust. `matched` is out of line, and armwindow copies K's design, weaknesses included.
- The fair rival is Spans plus a stable-block skip (safe SWAR works). It resumes after each dirty site and pushes `&str` spans, so it never zero-fills or revalidates.
- K already loses to scalar Spans on spread (+279%, +220%) and threshold (+150%).
- K also loses to Ship on common short inputs: zero +64%, controls +48%, arabic +44%, blank +34%. The research names only spread and controls.
- Each dirty result pays a full-output `from_utf8` because K sees `Slice[u8]`. That is roughly Local's 40% on late.
- The backward loop carries four guard branches and a `umaxv` per 16 bytes.
- In navigation, `into_owned` and `join` copy the borrowed result anyway (8313-byte peak).

**Threshold and Local**
- 64 is unsupported: the row mixes 63/64/65 best cases. Sweep 17–128 across clean, dirty and non-ASCII edges.
- No workload has a ≥64-byte title with non-ASCII ends. If "forced" means no threshold, that column hints at a 10–20% wasted call there.
- Local is mechanistically right but unproven. `long` takes an identical path in both and reads +30.8 [+0.4, +131.3], so under your own rule its gains are open.
- Use log ratios, a quiet machine, and pre-registered pass criteria that include no regression under 64 bytes.

**Beating Rust with guarantees intact**
- Merge window and clean into one export, then retest a lower threshold.
- Unroll to 64 bytes with one reduction, deriving the neighbor from a shifted compare mask.
- Make the scanner resumable and route each dirty cluster through a ≤64-byte scratch validated alone. That fixes spread and removes full revalidation.

**RFC and friction**
- No RFC for this change. One is warranted if K gains a validated-UTF-8 slice or postcondition that lets Rust skip validation, since that moves the trust boundary.
- Friction to record: prover-driven dead guards, `for i in 0..<groups` standing in for a bounded while, `.ok()?` on certified `no_trap` exports, and indentation-sensitive `else if`.
