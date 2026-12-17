# LLP 0049.012.008, Logical iterations — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/stepscode129.txt, SHA-256 b5b351b999fbb10a9186e637ac445cd1838a8fba1992996f5f1ea04440b2a851

**High — The proof does not cover the optimization that removes guards.** `schedule_eq` succeeds for any group count because Lean still executes every original guard. C omits those guards in the main loop. `schedule_guard` proves arithmetic separately, without connecting the generated turn, initial cursor, successive cursor values or emitted group count. Prove equivalence for a guard-free grouped turn using the resolved IR parameters. Add a mutation test that overcounts groups by one.

**High — First-failure evidence is incomplete.** `Watch` distinguishes exhaustion from failure at the logical iteration boundary, but `Option` erases the failing site and status. The supplied C returns immediately on each failed call, which looks correct. Test injected failures at every lane and cleanup position, asserting exact status, ordered calls, no retry and no subsequent access. Audit the bypassed ordinary `While` emission for invariant checks and other instrumentation.

**Medium — Native acceptance contradicts the revision.** `cycles::inspect` requires a backward edge for cleanup even at width two. Accept and report a bounded straight-line scalar tail with one reachable packet and a returning path. Preserve rejection of interior entries, skipped packets and extra copies.

**Medium — Provider binding needs stronger evidence.** `graph.rs` checks the requested caller name. The shown changes do not establish that the demanded provider supplies the scheduled turn’s selected call. Bind its packet identity to that call and test an unrelated provider with identical words.

**Performance.** The object shows four distinct row addresses, four accumulators, a 32-instruction main cycle and an 11-instruction cleanup cycle. Try deriving the cleanup cursor from the initial group count outside the hot loop and combining decrement with branch flag production. Verify linked assembly.

Compare matched scalar, ordered-four and split-four Rust alongside independently optimized and shipping Rust. Preserve checks, vector boundaries and residues. Record paired uncertainty and memory costs. The earlier scan gap establishes neither causality nor emitter performance. Keep Rust in production.
