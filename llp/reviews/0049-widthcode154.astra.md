# LLP 0049.019.002, Authored register widths — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/widthcode154.txt, SHA-256 177bae6c60098d833cfa4101c210ae54be2cc4104143932c7cfa95069cc85088

**No demonstrated false acceptance in the width decoder or projection proof.** The exact ORR alias, W-only memory/tests, register shadowing and width-sensitive replay look sound.

1. **P1 — ABI proof boundary.** `Trace.runWide` omits the output slot and return status. For `deposit`, passing `out = &cells[1]` changes a second cell while the modeled memory leaves it unchanged. Require explicit output disjointness in the exported ABI, and verify the caller enforces it. Include status and output effects in the refinement statement.

2. **P2 — Valid W copies rejected.** After the output store, `mov x0,#0; mov w0,w0; ret` correctly returns zero. `machine.ret` requires `.lit 0` and rejects `.clip (.lit 0)`. Normalize proven-zero clips for status checking. Add this regression case.

3. **P2 — Pointer rejection tests are confounded.** Replacing `ldr w8,[x0]` with `mov w8,w0` removes a required read, so trace equality independently rejects it. Insert the copy immediately *before* the original load instead. The overwritten copy isolates authority enforcement.

4. **P2 — Transfer coverage.** `run words` exits before transfer, and the shown runner never selects `combine`. Wire the new fixture into the reproducible test path.

Static review only. Full-path results remain unverified.
