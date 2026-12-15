# Publication experiment

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Interop
**Author:** Codex
**Date:** 2026-12-15

[observed] Scope is the publish group of LLP 0042. LLP 0041 §What the
ports taught us motivates keeping a refused candidate separate from
the published prefix. LLP 0041.004 §Why reopen this keeps sequences
u64 and table indices u32. The engine plan fixes the ownership boundary.

[inferred] First workload is a repeating acknowledgement cycle with
current, duplicate, wrong-session and out-of-order receipts. Compare
optimized direct Rust with the release K ABI, same trace and checksum.
Alternate order, retain raw times, control repeats and state bytes.
Use paired median elapsed ratios and their bootstrap interval. A lower
time is evidence for adoption only if the entire interval favors K and
integrated time and ownership also pass. Keep shipping Rust in place.
Astra, Fable and Neon seats remain open under the lane's no-review rule.

[observed] The publisher test starts with one acknowledged whole and
applies groups of three, two, one and two deltas. Acknowledging a
previous nonzero base can succeed again during a later flight. Looking
only at the most recent publication would lose this behavior. The
development stamp is independent of the presentation verdict.

[inferred] Keep a fixed-size loan for this state. The private arena
examples in directory.lsrk and layout_graph.lsrk demonstrate checked
reservation before mutation. Here the receipt itself needs no growth.
A lexical slice gives a simple lifetime across native and Wasm calls.
No syntax or compiler change is warranted for these fixed words.

[observed] The first timing experiment (receipt-status-only.txt)
gave a median elapsed ratio of 0.1993. It charged allocation and
formatting of refusal messages only to Rust. Reject this as a comparison.
The corrected benchmark returns and inspects the same error text on both
paths. The storage measurement covers 40 bytes of live Rust fields
including Option<u64>, and a 48-byte loan that also includes the sequence
and stamp. Both allocate error strings on failure. No snapshot, reader,
projection, session, or caller allocation is included.

[observed] The corrected first run, 15 alternating pairs after warmup,
had median K/Rust 2.2614 with paired 95% percentile bootstrap limits
[1.0996, 3.8318]. The repeat Rust/Rust limits [0.7147, 1.8436] show
substantial noise. This is a regression signal. Do not adopt. The
raw matched samples are in receipt-matched.txt. Regenerating bench
updates baseline.txt. Recheck after integration on an isolated host.
