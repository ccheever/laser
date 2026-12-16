# LLP 0038, Whitespace and text cells — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-Whitespace.7y5Hni/panel/whiteflow.txt, SHA-256 b4280cea9a459cdc5698f9e4953b2b058f41c811b7103872bf1917cc8d09a9b4

**Recommendation: revise, keep experimental.** By reading alone (nothing run), I found no divergence in the scan, but the evidence credits the redesign rather than K, and this is not yet the representation to time for finals.

**Validity**
- **Scan:** CRLF (one charge, second row consumed without a style lookup, across edges), the mode-0 fault point, failed-probe charging, drop order, placeholder adjacency and the prepaid arithmetic all match the shipping loop.
- **Ownership:** this is the strongest part. K holds only a 24-byte plain job, and both loans end inside synchronous `apply`.
- **Unreviewed pieces:** `Work::uninterrupted`, `SCR_SCALAR` and the meaning of `fuel` are not in the package. If fuel is bounded per call, the uncharged `white_next` scan or `white_clean` on long input panics at `.expect`; tests stop at 513 repeats.
- **Host hazards:**
  - `assert!(!work.due_chunk(..))` hides the accounting inside an assert.
  - Atomic payloads pair by position, checked by tag only.
  - `push_cell` accepts an atomic cell without a payload.
  - Three scalar masks coexist.
  - `WS_KEEP == WS_EMPTY == 4` share one untyped namespace.
- **Inherited behaviour:** both versions keep two spaces when adjacent collapsible runs differ in mode. Confirm that is intended.

**Tests**
- **Oracle:** it shares gathering, box collapse and the Flow constructor, so only the scan is differential.
- **Exhaustive set:** it has no box edges, one style and `places=true` only. Extend it to length five with two modes.
- **Additions:** use `rust_scan` as a third oracle under fuzzing, and add a seam for the u32 dispatch, which no test executes.
- **Check counts:** split "elided or retained 559".

**Rust comparison**
- **Against aligned:** K is at parity or slower: overflow section +7.1 [+2.0, +10.0], emoji paid +5.3. Brackets is +7.8 against fused.
- **Against ship:** the roughly 20% win comes from precomputed modes, O(1) `previous` and batched charging, all available in Rust.
- **Above the kernel:** the duplicate control swings (prose public −26.3…+3.0), so nothing there is established.
- **Plain path:** it regresses against ship (emoji section +6.7), probably because both arms dropped the `b <= b' '` prefilter.
- **Buffer:** `small` beats 128 on overflow and brackets, probably from zeroing 1 KB per call.
- **Compile and prover cost:** unmeasured, so claim nothing.

**Wide fallback**
It very likely inflates the future. `small` is also 1,456 bytes, so the array is not stored. The extra 664 bytes fit the new path's locals sitting beside the 792-byte wide awaitee instead of overlapping it. Confirm with the fallback stubbed. The path is nearly unreachable, since Flow panics past u32 unless the excess collapses away. Isolate it behind a `#[cold]` `Box::pin`, or a hand-written two-variant future if it must stay heap-free.

**Friction**
- Booleans and enums are carried as `u32`.
- Decisions are packed by hand.
- Loop invariants are restated as `return bad`.
- Certified no-trap exports still return `Result`.

**Beating Rust without weakening guarantees**
1. K reads only `word`, `mode` and one source bit. Pack mode into spare bits for a 4-byte scan column and keep the payload host-side.
2. Write skip links at gather so lookahead is O(1), bounding work per charge, which ship does not.
3. Emit verbatim-span decisions for unchanged rows.
4. Pass edge indices so K does not return at every edge.
5. Add a write-only output loan to avoid the zeroing.
6. Prove a small output theorem (ends monotone, word is drop, space, first or CR-normalised) so host validation can go.

**Retests**
- Job size after isolating the fallback.
- Fuel behaviour on megabyte transparent runs and megabyte plain text.
- The length-five exhaustive set.
- Finals with K-versus-aligned section and paid pre-registered as primary endpoints, using longer samples than 0.75 ms.
