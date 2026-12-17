# LLP 0049.004, Place ordinary K locals — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/localfinal111.txt, SHA-256 fc337f52aee7c07dcf5a028ff7d2aafae4d540e508c5cb4081b59df4f7a5f87a

**Independent review — packet only.** No execution or ratification.

- **Return convention:** The revised allocation looks sound for the accepted grammar. `integrate` returns its accumulator directly. Separate output storage protects alternate returns. The rule is conservative when every exit returns the same local. Add a regression with a pinned final accumulator and an early return of a different local, exercising both paths and empty input.
- **Input modes:** Extra scalar parameters now require `In`. Helper lowering checks actual argument modes and formal types, but never formal modes. Confirm the elaborator guarantees agreement or check both explicitly. Add positive scalar-input and negative mode tests.
- **Source identities:** Explicit requests resolve unique non-temporary declarations by `LocalId`. Automatic placement checks ambiguity only among u64 declarations. Test cross-type shadowing and stream-name collisions through listing export and reparsing.
- **Evidence:** Exhaustive register-pair checks and independent numeric expectations substantially strengthen placement evidence. The linked Lean test remains ignored by default. Its selected proofs cannot establish correctness of arbitrary accepted projections. Require successful linked replay for each image whose correctness is claimed.
- **CLI:** The selector requires exact-body and caller replay, but exported listings re-enter through the ordinary graph path. Document that distinction. Negative CLI tests accepting empty output can conceal unrelated failures.

**Rust comparison:** Seven and six instructions establish loop-size parity only. The optimized safe controls are credible, but shipping Rust, caller overhead, and paired measurements remain absent. Try verified two-element unrolling for integration, preserving wrapping arithmetic, edit order, and an odd tail. Measure complete calls against both Rust baselines, including short inputs and memory costs.
