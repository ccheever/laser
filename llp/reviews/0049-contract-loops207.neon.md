# LLP 0049.017.011, installing loop proofs, code review — Neon

**Family:** Neon
**Provider/runtime:** Google google/gemini-4-neon via OpenRouter
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results of the first loop installation trial. Timing was still running.
**Input:** Laser-Ibex3.M7rKdG/panel/loops207.txt, SHA-256 ea3a6cae3738014f152eb4dc46966b9fc36ca08e73e05b9b00d824e45c25c5c6

### Independent Code Review — Draft LLP 0049.017.011 Library Trial

**Material Changes**
- `Fragment.lean`: Introduces `hole := 2^32` (un-decodable), `slice`, `fits`, and transfer theorems (`present`, `found`, `runs`, `install`) lifting `Path.Reaches` from a prefix-masked fragment to a linked image.
- `batch/Body.lean`, `batch/loops.sh`, `open/loops.py`: Proves `ElmLoop`/`FirLoop` once per `replay.sh` run on unlinked quotes (`test` through `done+1`), audits imports, checks axioms, hides sources, and hashes `.olean`s.
- `batch/Install.lean`, `open/stage.py`, `open/bind.sh`, `open/audit.py`: Replaces per-link `FeedMachine` loop proofs with `Fragment.install matchesLoop (...)`, verifying SHA-256 and hard-link inode identity (`samefile`) without shadowing.
- `batch/Boundaries.lean`, `vector/controls.{py,sh}`: Adds `changed` and `boundary` negative controls.

**Soundness**
Sound. Because `decode pc hole = none`, masked prefixes cannot execute; `fits` enforces exact word equality on non-holes, and `install` transfers both `Edit.Runs` and `Exit.checked`. `Install.lean` discharges `matchesLoop` via `decide +kernel`, while per-link `Feed`/`FeedResult`/`Adapter` still verify entry (`AtEntry`), guards, loans, frames, callers, and publication. Standard axioms only; no `sorryAx`.

**Practical Value & Residual Duplication**
High value for K’s manual-schedule workflow: per-link `FeedMachine` checking drops from ~14.4–16.5 s (~1.02–1.05 GB peak) to ~0.29–0.35 s (~94–98 MB), decoupling loop proofs from placement (`front`/`back`) and carrier (`x6`/`x7`). However, `loops.sh` takes 47.95 s real, so amortization requires multiple links per schedule. Residual duplication persists: `FeedSource`/`FeedEntry`/`FeedRelation` are compiled in both `ElmLoop`/`FirLoop` and each link, and `Four.lean` remains manually assembled with high heartbeat limits (`7200000`).

**Failure Controls & Measurements**
Controls are strong: `Boundaries.lean` confirms cross-schedule rejection, all 10 single-word mutations fail `fits`, truncated/mutated `publishPC` fails `fits`, and an entry mutation passing `fits` is caught by `Wide.checkWith`. Measurement caveat: `cost.log` is truncated at `back/x7 Elm previous` (missing `back/x7 Fir`), and runs overlapped other checks.

**Challenging Rust & How K Could Beat Rust**
Trail has no shipping Rust, and K trails inlined two-step Rust by 0.8–1.6% while paying `_elm_charge`/`_elm_feed`/`_elm_fare` call boundaries. To beat optimized Rust with identical guarantees: (1) fuse `feed` and `fare` (or compute `fare` incrementally) to eliminate call/stack overhead, using `Fragment.install` on fused blocks; (2) replace branch-heavy 4-word scalar loops in `feed`/`refill` with SIMD/branchless compaction (akin to `fare`’s NEON `tbl.16b`), proved against the same edit-log contract.

**Disposition**
- **Keep**: `Fragment.lean`, `Install.lean`, `loops.sh`/`audit.py --loops`, `Boundaries.lean`.
- **Revise**: Re-run untruncated, isolated `cost.log` timings; deduplicate `FeedSource`/`FeedEntry`/`FeedRelation` across loop and link builds; cut `Four.lean` proof cost.
- **Withdraw**: None (keep Rust in production; no speed/general claim).
