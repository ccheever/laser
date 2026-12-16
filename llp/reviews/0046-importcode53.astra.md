# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/importcode53.txt, SHA-256 a538ed25d1b4bbea1e8e61f0609bea2943cd2c5b4af6e6ed6a2aecf971c7c052

## Independent review — 0046.022

**High — Deferred verification verdict is discarded.** `build_k_with_deferred_objects` returns `(None, replay.mask)` without checking `replay.certify_ok`. The CLI requires certification only for ordinary objects. Preserve and enforce the verdict for every module before publication. Test a deferred importer with a failed strict certificate on cold and warm builds. The packet omits `check_replay`’s implementation, so whether a false verdict is reachable under this policy remains unresolved.

**Medium — Selection exceeds the requested scope.** `select` searches all ABI exports by spelling before resolving actual imported calls. `sites` also rejects any tail call anywhere in a module importing that spelling, even in an unrelated function. Resolve candidates from actual typed call edges, then validate the selected closure. Test an unused import, unrelated tail recursion and eight imported calls alongside arbitrarily many provider-local calls.

**Medium — Public helpers slip through.** `visit` excludes helpers using `export_abi`, while the restriction requires private helpers. A public function without ABI export passes this predicate. Test `pub fn helper` without `@export_abi` and reject it explicitly.

**Medium — Publication can replace an existing directory.** The initial existence check and final `fs::rename` are separate. On Unix, an intervening empty destination directory can be replaced. Use atomic no-replace publication. Test concurrent creation immediately before commit.

**Medium — Fragment limit is enforced too late.** `emit` constructs the complete copied body and duplicates it into `text` before checking the byte budget. Bound emission incrementally. Test a huge byte literal with few locals and multiple importers.

### Wrong-code and linkage checks

The packet establishes no definite silent miscompile. Test opposite provider/caller mask decisions at identical local site IDs, forced checks, provider-only body and ROM edits under unchanged interfaces, and alternating specialized and ordinary warm builds. Compare executable behavior against freshly compiled published C. Verify one external provider symbol and no externally visible copies across two importers with `K` and `Z` prefixes.

### Rust comparison

Give optimized Rust equivalent cross-module inlining, table representation and error semantics. Measure shipping Rust separately. Try a verified 256-bit membership bitmap and eliminate redundant width checks only through proved decoder postconditions. Measure both applications, repeated streams, late errors, paired uncertainty, code size and scratch costs. Call removal alone establishes no performance advantage.
