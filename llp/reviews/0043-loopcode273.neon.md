# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/loopcode273.txt, SHA-256 f5629815e54955bdd42468f7c7ba9e619dc2fec4fb41503c1ad950d5c4f8c1ce

No remaining concrete incorrect outcome found requiring a code change in .004 or .005. `transferable` restricts deferred suffixes to total scalar and length expressions, preserving trap order, original length reads, unwind atomicity, and fuel; 4,312 identical differential cases corroborate this.

Evidence: .005 drives the main win (~52% CPU and >50% RSS drop on 4,096 rows; ~16% faster on the 1-row control). .004 alone is modest (~9% nested CPU, flat neutral), yet with .005 it reaches 0.382× nested CPU and cuts call allocations from 65,560 to 24 without control regression.

Comparing Pilot's boxed `Val` interpreter to native Rust conflates interpreter overhead with K. Preserving K's guarantees, K can eliminate the O(N) `cross_record` walk using canonical `RecordId`s, packed unboxed row buffers, and compiled closed calls borrowing slices directly.
