# LLP 0049.017.008, Resuming an edit — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/resumecode151.txt, SHA-256 5c46df42962a5bc9ed3662c74dd7e301aa5c13ecb5ebf3809b212aeadaa1fa10

**One material mismatch in the supplied artifacts.** The second Arm64 graph doubles each nonzero word, while `part.lsrk` still copies it unchanged. For `src = [0x80000000, 0]`, `cut = 1`, and sufficient capacity, both implementations commit one word, but K stores `0x80000000` and Arm stores zero. Consequently `last` disagrees and `Problem.agrees` cannot hold. Pair the changed graph with a matching wrapping-double K implementation. Also test register relocation independently of the operation change. If the experimental harness already generates that matching source, this finding is resolved.

**Regression-test weakness.** The `extra` negative case in `values.rs` does not isolate the nested-result restriction. A `u64` call destination already violates the client-wide local-type filter, so the test can pass even if the explicit `f.ret_ty != U32` rejection disappears. Test the call validator directly with an appropriately constructed IR fixture if that guard needs independent coverage.

**No other material defect found in the supplied changes.** `Client.enter` passes the current heap into fresh child state. `resume` preserves caller locals and views except for the result slot, installs the returned heap, and rejects absent, unfinished, and oversized answers. Earlier-client resolution uses function identity and emission order. The W store checks edit authority and bounds, reads the low word, writes at the old address, and advances exactly one word. The existing substitution argument remains applicable.

Permission provenance still depends on checked IR and admissible arguments. `Slot.argument` itself does not enforce it. That is consistent with the stated external ownership boundary.

Read-only review of the supplied material. I did not rerun the build or Lean proofs.
