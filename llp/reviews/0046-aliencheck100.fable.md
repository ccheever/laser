# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/aliencheck100.txt, SHA-256 620016edf4a57e3892197dd9a63aab9d74db4691b54d799ed1ed6e3f89fd5418

**1. GO, with corrections.** Under `broad`, `live_direct_kportable` references `carried` = `solve::<true,true>` (checked, `get(b)`), and no `outside` call from it appears. But:
- `control` also calls `outside`, so control-relative rows use the outlined helper, not only flat.
- Only normal/reverse disassembly is shown, and `main` runs only `check`; the memory link and timing invocation are unevidenced here.
- "kportable" is the extracted-helper `always_inline` build, not the unmodified source (`kexact`); label it.
- `rows_portable` 1.18–1.20 is undefined in the packet; define it or cite it beside the ~4%.

**2. GO, narrowed.** Corpus `diagnose` receives `dst,dst` and covers lanes 0–1 of valid cases only. The counts therefore show source-coordinate agreement in the Python model, not destination identity. Also cite "14 ignored".

**3. GO, extended.** `rows_ordinary` and `emit_tuned_kportable` also sit inside A/A. A/A medians run below 1 (0.992–0.995), so intervals excluding 1 resolve nothing. Raw columns contradict the ratios (131771/130532 against 1.044); label or drop them.

**4. GO, with correction.** 480 center is also affected (max 1.403), so say "center", not "1024 center". Safe and neon shift by the same ×1.5 and repeat dips to 0.911, so report it as a shared-link effect, unattributed.

**K lever (untested):** K objects are plain `-O3` behind a call boundary while Rust gets fat LTO. Emitting K as `-flto` bitcode would keep the same checks.
