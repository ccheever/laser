# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode355.txt, SHA-256 48c6b6d0366533e116bd8091b06bc0a5d1d9f58dc71a79b8a7f061d1ff8fdd0c

**Defects:** No concrete blocking defect appears in this diff. Provenance hashing, layout/type asserts, `try_finish` checks, and input/name rejections are sound. Minor fragility: `local_records` raw token matching breaks if record headers add qualifiers.

**Disposition:** Keeping named outputs is justified: simpler callers, zero per-call heap use, preserved guarantees, and parity with packed K. Withdrawing direct returns is justified: microbenchmark gains (−8% to −19%) vanish on snapshot (+0.18%) and drains (−3.74%), missing the gate.

**Rust comparison & faster K:** Comparisons are skewed: K pays an uninlined FFI barrier per call (no cross-language LTO), uses different layouts (`BTreeMap` vs snapshot), and races synthetic `Checked Rust` under noisy contention. Faster K with identical guarantees:
1. Checked batch/slice drains amortizing FFI crossings.
2. Cross-language ThinLTO inlining C wrappers.
3. Combined state checks plus `MaybeUninit` out-buffers assumed initialized only on `LASER_OK`.
