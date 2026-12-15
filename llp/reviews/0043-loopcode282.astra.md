# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/loopcode282.txt, SHA-256 af71c61683d19738b29cb613ad31977869155720f62e885eddddc5694e9cab76

**Findings**

- **High — `.009` still risks losing the projection.** An early `continue` can cite `n<=len` directly. After `n+=1`, that premise becomes `n<=len+1`. The first certificate can therefore fail on a later continue despite a valid alternative proof. Add a positive test with continues before and after the increment. Try a shared certificate over common premises before dropping the candidate.
- **Medium — `output_bound` selects the first increment before checking its store.** An unrelated `stats+=1` preceding `n+=1` disables inference. Collect destination index locals once, then select the first matching increment.
- **Medium — `.008` exceeds its stated search scope.** `prove` accepts arbitrary scalar triples and unary premises. Its second `.take(4)` also precedes sign validation, allowing irrelevant triples to exhaust the budget. Filter eligible shapes first and cache candidate indices per prover.

The unchanged certificate checks are reassuring. The packet lacks demonstrated 15/15 replay, multiple-break coverage, binder reuse, and suite regression measurements.

**Rust comparison**

Compare equivalent optimized filters with identical capacity guards, skip distributions, output validation and allocation policies. Report paired uncertainty and peak memory. K could gain through certified bounds elimination and reuse of loaded elements while preserving fuel, trap order and ownership guarantees. Measure witness-generation costs separately.
