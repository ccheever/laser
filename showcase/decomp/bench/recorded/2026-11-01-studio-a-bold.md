# B1 words on Studio A: the first held-out timing of `d-words2`

**Date:** 2026-11-01 (UTC)
**Machine:** Studio A (Apple M5 Ultra)
**Binary:** `decomp-harness-bold`, SHA-256 `0164cc2bebd51315f74cc89bd0a8ab3e8e1ae799e6afe91eb9b04e096c36e403`
([freeze](2026-11-01-bold-freeze.json))
**Bar:** the bold version of [LLP 0002.003.003 §5](../../../../llp/0002.003.003-decompressor-record.research.md#5-the-registered-bar):
at most 1.00× raw `LZ4_decompress_safe` in each set/level cell.

[observed] `d-words2` ([decode2.s](../../proto/decode2.s), [BOLD.md](../../proto/BOLD.md))
is **unproved**. This run decides whether to fund its re-proof. It is not an
official result for the proved words; that is
[2026-10-31-studio-a.md](2026-10-31-studio-a.md).

## Protocol

[observed] The script is in [sessions](2026-11-01-studio-a-bold-sessions.txt),
with the start, middle and end load and top processes.
- The binary was frozen at 15:38:55 UTC, before any held-out timing of `d-words2`.
- Every run record in both sessions names the frozen `binary_sha256`.
- Each session ran `bench/run.mjs --rounds 9 --iters 3 --warmup 1` with the
  arms `b-safe`, `b-strict`, `d-words` and `d-words2`: 1,728 timed runs.

[inferred] The orchestrating agent pre-registered the rule in the script's
header before starting it:
- start only when the five-minute load is below 6, and abort if it never is
  within 8 h;
- a session counts if its median one-minute load over run records is at most 8;
- two sessions;
- every session is reported.

| Session | Start (UTC) | Median load | Range | Status |
|---|---|---:|---|---|
| 1 | 2026-11-01 15:46 | 2.79 | 2.58–3.19 | **valid** |
| 2 | 2026-11-01 15:48 | 2.63 | 2.45–2.74 | **valid** |

## Result

[observed] These are the time ratios to raw safe, as geometric means. The
`all` rows come from `bench/analyze.mjs`
([1](2026-11-01-studio-a-bold-1.jsonl.analysis.json),
[2](2026-11-01-studio-a-bold-2.jsonl.analysis.json)). The block rows come
from the same analyzer with its `block === 'all'` output filter removed
([blocks](2026-11-01-studio-a-bold-blocks.jsonl)). The proved `d-words`
ran in the same sessions.

| Set | Level | Block | `d-words2` S1 | `d-words2` S2 | `d-words` S1 | `d-words` S2 |
|---|---|---|---:|---:|---:|---:|
| parity | fast | all | **0.993** | **0.994** | 1.003 | 1.000 |
| parity | fast | 64k | 0.990 | 0.994 | 1.004 | 0.997 |
| parity | fast | whole | 0.997 | 0.994 | 1.003 | 1.003 |
| parity | HC9 | all | **0.990** | **0.994** | 1.008 | 1.001 |
| parity | HC9 | 64k | 0.987 | 0.998 | 1.005 | 1.007 |
| parity | HC9 | whole | 0.993 | 0.990 | 1.011 | 0.995 |
| held-out | fast | all | **1.008** | **1.009** | 1.010 | 1.011 |
| held-out | fast | 64k | 1.001 | 1.006 | 1.000 | 1.003 |
| held-out | fast | whole | 1.015 | 1.011 | 1.020 | 1.020 |
| held-out | HC9 | all | **1.001** | **0.998** | 1.004 | 1.004 |
| held-out | HC9 | 64k | 1.010 | 1.006 | 1.008 | 1.007 |
| held-out | HC9 | whole | 0.992 | 0.991 | 1.001 | 1.001 |

- **Bold, at most 1.00× in each set/level cell: missed.**
  - Held-out fast is 1.008× and 1.009×.
  - Held-out HC9 is 1.001× in session 1.
  - Both parity cells clear, in both sessions.
- **Against the proved words in the same sessions:**
  - parity improves by 0.6–1.8%;
  - held-out by 0.2–0.6%.

  The parity gain, which was tuned on parity, mostly does not transfer
  to the held-out set.

[observed] The held-out fast whole-file inputs dominate the miss. Both
word variants are slowest there: 1.011–1.020×. [inferred] Why was not
profiled. The held-out set has now been timed against B1, so any further
tuning that looks at these numbers would no longer be held-out-blind.
