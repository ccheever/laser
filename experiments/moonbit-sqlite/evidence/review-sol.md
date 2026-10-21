**Family:** OpenAI Sol
**Runtime:** collaboration sub-agent, gpt-6.1-sol xhigh
**Date:** 2026-10-21
**Method:** Mutually blind static code review of the frozen snapshot; no runtime tests.
**Reviewed hashes:** review-hashes.json

# Independent review — Sol

Reviewed only the frozen `generated/review-input.txt`, including the supplied source hashes, implementation, fixtures, runner, results, README, and report. This was a static review; I did not execute the implementation, run independent tests, inspect the working tree, or consult other reviews.

## Findings

1. **P2 — The TypeScript boundary accepts a non-string error code and returns it as the string union.** In `web/reader.ts`, `decodeResult` checks `['invalid', 'unsupported', 'limit'].includes(String(value.error.code))`, then returns the original `value.error.code` using a type assertion. Consequently, `decodeResult('{"ok":false,"error":{"code":["invalid"],"message":"x"}}')` passes validation and returns an array in `error.code`, despite the declared `ReadFailure` contract. This does not originate from the supplied core, but it breaks the adapter's exported validation boundary and its stated purpose of checking returned envelopes. Require `typeof value.error.code === 'string'` before checking membership and returning it. This reproduction follows directly from JavaScript coercion; I did not run it.

2. **P2 — The documented independent SQLite rejection cross-check is absent from the reproducible evidence.** `README.md`, “Boundary and measurements,” says selected corruptions are independently rejected by SQLite. In the supplied revision, `fixtures.py::create` and `fixtures.py::oracle` run `PRAGMA integrity_check` only on the original valid files; `mutations::emit` writes modified files and assigns the expected `malformed` category without querying SQLite. `run.mjs::checkResult` then checks the experimental reader against those assigned categories. The supplied `evidence/results.json` records no SQLite observations for the corrupted files. Therefore `npm test` does not reproduce this particular empirical claim, and the frozen evidence does not substantiate it. Retain a small explicit SQLite rejection check and its observations for the selected corruptions, or qualify/remove the claim. This is an evidence/reproduction gap, not a claim that every deliberately rejected mutation must also fail SQLite integrity checking; the invalid-UTF-8 exception is already documented correctly.

## Assessment

I found no actionable core-parser correctness or bounds/trap defect within the documented physical-record scope by static inspection. The shared page-ownership tracking, bounded payload and record reads, iterative B-tree traversal, global rowid ordering, and explicit resource caps are consistent with the bounded contract. This inspection does not establish correctness on arbitrary databases.

The recorded fixture counts and cross-target/browser results support the narrow portability and exercised-behavior conclusions. The report appropriately limits the timing observations, distinguishes boundary costs, and avoids inferring a controlled language/model advantage or a production performance ceiling. The initial-run measurements and development-history claims refer to artifacts outside the supplied snapshot, so I did not independently verify them. The independent malformed-file-oracle statement needs the evidence correction above.
