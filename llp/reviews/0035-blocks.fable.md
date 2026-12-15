# LLP 0035 layout graph review — Fable via Claude CLI (fable, Anthropic plan)

**Date:** 2026-12-12
**Method:** Independent read-only review. Independent design review of the proposal and the prior implementation before the new experiment. No reviewer saw a peer answer.
**Input:** Laser-Blocks.qIlPzO/panel/blocks.txt, SHA-256 24affba09360583ea8254875dff30c1add95b207d438fd43677aeeb2c8541cb6
**Redacted:** No substantive redactions. Trailing whitespace normalized.

**Recommendation:** don't run the trial as drafted; run a narrower, discriminating version first. Rust stays in production.

**Is a private backend needed?** Not shown. The draft stacks three changes (per-row selection, radix directory, compacting doubly linked queue), so no result will be attributable. The radix directory isn't justified by the bound it cites: the original moves up to 4,096 × 32 B = 128 KiB, the `pages.c.in` pointer table stays under that to about 4M rows, and contiguous 16-byte cells to 8,192. It also skips 0034.005's own gate: a throughput bottleneck plus a second client.

1. **Tail-only release under a FIFO (high confidence).** It forces swap-remove: a `prev` link, about three extra load/store pairs per consume through a directory, scrambled physical order, and copy/edit/store across up to four possibly aliased records, the stale-snapshot hazard LLP 0035 already documents. A head-releasing chain of leaves needs no links, spare list or compaction: 8-byte cells against Rust's 32-byte `Release`, with most check sites gone. That is the credible route to beating Rust (one front-release operation, no grammar). *Test:* identical traces over K contiguous, contiguous plus compaction, paged plus compaction, a head-release prototype, and Rust `Pending` over scalar cells; report stores per consume, burst and spike times. Exhaustively check relinking for every layout up to six cells.

2. **Eager leaf release (high).** Freeing on the pop that empties a leaf costs a malloc/free pair per step when depth oscillates at 64, 320 and onward, and it is why the draft must defer the parent's pop. Keeping one empty leaf fixes both and bounds idle memory near 4 KiB. *Test:* ±1 and ±2 sawtooth at each boundary for 10⁶ cycles, failing every allocation in turn; require O(1) allocator calls, and unchanged holds, order and budget on refusal.

3. **Bound not restored end to end; wrong control (medium, since `payloads` isn't shown).** `storage.rs` still queues tag-6 payloads in a Rust deque. A plain `VecDeque` relocates 32-byte entries and keeps its high water. `matched.rs` uses `Vec<Cell>`, shares the defect, and cannot be the control. *Test:* payload-heavy spike; record maximum bytes moved per call and idle bytes after drain, K plus host, against shipping `Pending` and matched Rust with chunked `Jobs`.

4. **Throughput moves the wrong way (high).** K trails the same design in Rust by 20–30% on 64-key, mixed and burst, and out-of-line Rust by 14–26%. Paged access adds dependent loads; the page-loan emitter forces every check and never hoists a base, and inheriting that widens the gap. *Test:* preregistered timing of paged K against contiguous K and blocked Rust on burst and mixed, with no cross-workload offsetting.

**Experiment blockers:** defined hysteresis and refusal rules; the isolating arms and blocked-Rust control; a bytes-moved metric; combined K and host accounting.

**Adoption blockers:** parity with matched Rust; the movement guarantee living in a CLI flag, so a flagless build silently loses it; emitter-only admission rules; the handwritten tag decoder; fatal capacity handling in the adapter.
