# LLP 0049.017.013, Checking callers — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/flowcode236.txt, SHA-256 3a33428e5043f342d9c37ebfe848a813ff2309c02ae22e1a5df9f535f8075467

## Blockers for experimental integration

1. **Reusable theorem binding remains incomplete.** `prepare` checks textual declarations, while `library` projects `.2.2` from each theorem. The packet does not establish that `machineRun` consumes precisely the linked words or that `sourceRun` denotes the imported source under the authorized pass scope. Require explicit checked equalities connecting these definitions to the selection, plus negative tests substituting a valid theorem for another implementation or grant.

2. **The bridge discriminator misses dispatch errors.** `Visit` records the requested `ID`, independently of which symbol `target` selects. The mutation changes the requested ID itself. Swap actual targets while preserving IDs and proof inputs. Establish resolved call destinations independently for each image. Keep emitted caller correctness explicitly trusted.

3. **Freeze evidence is insufficient for transfer.** The snapshot omits the extractor, graph checker, emitter, proof generator and Rust harness. Record their identities before writing caller two and verify them during replay.

## Advice and distinctions

- `simulate` gives a convincing shared-continuation argument conditional on `Leaf.checked`. Reachability and definite assignment remain Python obligations. `valid` alone permits matching dead blocks.
- The diamond count measures structural paths. `brighten` returns its bias, so entering the zero arm forces every subsequent zero arm. Report feasible histories separately.
- The driver never invokes `--time`. Record paired confidence intervals, peak memory, actual placements and repeated leaf-proof costs. Repeated linked selection may obscure reuse.
- Both Rust controls share the generated dispatcher. Add independently written idiomatic Rust with ordinary structured branches, native optimization and inlining. Distinguish observable event guarantees from final-state equivalence. No shipping comparison exists here.
- K could specialize validated continuations into direct branches, eliminate temporary copies, and vectorize authorized independent edits within their pass. Preserve exact sweep ordering, call boundaries, ownership and status. Measure integrated gains against equally optimized Rust.
