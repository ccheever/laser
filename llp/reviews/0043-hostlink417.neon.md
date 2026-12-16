# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/hostlink417.txt, SHA-256 e764125c593e510867c3314e17fee3fd841af12cc19b12b6ac21fc9f97916b17

**Deployment risk vs. demand:** Blocking. Across 1,723 sampled files, zero use `extern fn`, only eight have record-only closures, and no port adopts host calls unmodified (one reproducer). Meanwhile, modifying `elaborate_sources`, adding `native_host`, and editing compiler sources changes `COMPILER_SRC_FINGERPRINT`, invalidating all standalone host bindings on rollout.

**Recheck (.000–.003):**
- **.000:** `has_host` scans raw lines, risking misrouting; parallel `lower_host` and `native_host` paths risk formatter and `SourceMap` drift.
- **.001:** `elaborate_sources` lacks target width threading, `read_source` hardcodes owner errors, and `elaborate_one` emits `LSR0202` hints for every interface, risking `$host.lsrk` leaks.
- **.002:** Hashing private records by slot order causes binding churn when reordering imports; `HostUnit::new` still rejects non-standalone units.
- **.003:** The no-LTO opaque C ABI Rust control is a handicapped strawman versus inlined shipping Rust; the scripted loop omits real shaper state and bounded progress.

**Making K faster safely:**
1. Mutate `TypesetParagraph` in place (`edit`) rather than copying 12 fields per transition.
2. Batch replies per ABI crossing to amortize FFI overhead.
3. Permit verified `no_gc` host leaves to elide GC rooting on hot polls.

No ratification.
