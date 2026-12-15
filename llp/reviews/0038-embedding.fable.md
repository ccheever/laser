# LLP 0038, Explicit embedding levels — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the port, LLP 0038 addition, draft 0038.007 and first paired comparison. LLP 0038 records the subsequent revisions and rerun.
**Input:** Laser-Embedding.HcGIHW/panel/embedding.txt, SHA-256 d35686d24c3e27fb72f4258e61d6bb26870587dd26853c7d8c2bbd58797a6ef8

**Dispositions**

- **Port: keep experimental, revise before adoption.** By reading alone, I found no reachable Exact3 output mismatch when classes come from `bidi_class`. One conditional gap: `pack` gates brackets on `c == ON`, Exact3 looks up every scalar, and no test asserts brackets are ON.
- **Research: revise.** Withdraw the cancellation claim, publish the noise floors, and defer the run-sequence port until this baseline resolves.
- **RFC 0038.007: revise, then trial.**

**Defects**

- **Charge:** packing and scatter spend one credit per 256 scalars on bracket lookups and checkpoint pushes that Exact3 charged per scalar, so one poll can cover 65,536 lookups. `sequence_room` is not in the packet, so K-loop charging is unverified.
- **Lifetime:** the 756-byte stack sits in the future across awaits. Failure is an in-band zero state caught only by adapter asserts, which panic instead of falling back.
- **Tests:** the cancellation test asserts an immutably borrowed input is unchanged, which proves nothing. `alias.c` never aliases the return slot.

**Comparisons**

- **Shipping:** the section win comes from the redesign (four allocations, packed links), and the Rust transliteration matches it. The cumulative K stack is slower than ship on 8 of 12 public and 5 of 12 prepare inputs, by up to 50%. Against prior, this port resolves nothing at prepare or full.
- **Optimized:** `aligned` inherits pack and scatter marshalling that native Rust would not need, and no fused Rust control exists. K trails `aligned` on 10 of 12 section medians but trails `forced`, its own checked build, equally, so the effect sits within layout noise. The repeat column and noise.csv are missing, so "open" cannot be audited.

**Faster K, same guarantees**

- Route ordinary classes with one mask test before the eleven-comparison chain.
- Clamp budget to remaining length and validate state once at entry, replacing per-tick defensive exits with loop invariants.
- Write level and class bytes directly to output slices, removing scatter.

**Authoring and diagnostics**

- Keep the naming rule: `status` and `c` are both `u32`, the swap it prevents. Emit one diagnostic per call with the complete fix.
- `EMB_RESTART` and `EMB_RLO` are both 128 in different formats; distinct types would catch mixing.
- The RFC contradicts itself: the text reporter's location function is `SourceMap::origin`, which has no end check. For the new array, use a checked row extent as `statement_at` does, mark unmapped spans `generated-beam`, and keep legacy `loc` text unchanged. The sample's 132..155 is the whole row, so name it a row span and add callee, parameter and file fields.

**Tests**

- Budget-partition invariance at the K ABI, and fuzz K against `matched.rs`.
- Per-poll work counts against Exact3 on a 65k-scalar punctuation paragraph.
- Bracket implies ON; `BC_*` equals `C` discriminants.
- Return-slot aliasing.
- RFC: a diagnostic in a generated gap, and two calls on one row.
