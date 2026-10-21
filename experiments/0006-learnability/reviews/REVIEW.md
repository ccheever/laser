# Review provenance and disposition

Date: 2026-10-21. Experiment and LLP statuses remain Draft.

[observed] The original source revision is identified by
[code-manifest.json](code-manifest.json), SHA-256
`ff31cde70acad9b92b4f9f4f616320d57b0bc8277368105c7b0ca215faeae8a2`.
All original sources and primary trial records are preserved. Later harness
changes are identified by [final-source-manifest.json](final-source-manifest.json).

## Reviews actually received

| Reviewer | Scope | Result and disposition |
|---|---|---|
| gpt-6.1-sol, xhigh | [Frozen original instrument](sol-code.md) | No blocking ordinary-path scoring/oracle defect found. Fix aggregation after unexpected errors and mislabeled warm-check timing. |
| gpt-6.1-sol, xhigh | [First harness correction and analyses](sol-delta.md) | Found residual descendant cleanup and malformed token-usage accounting defects. Both corrected. Report wording clarified: format extraction reversed the one-task deficit, not every difference. |
| gpt-6.1-sol, xhigh | [Final narrow correction](sol-correction.md) | No remaining blockers in the two corrections or examined regressions. Independently reran all 49 offline controls successfully. |

[observed] These are one model family's reviews, not three independent families.
Original review and correction packets retain exact source hashes. The reviewer
did not read another family's findings. No review accepted an LLP for its author.

## Missing second-family review

[observed] Eight Grok 4.7 code-review requests timed out without returning a
verdict: the initial full packet, a lower-effort retry, a core packet, a delta
packet, and four smaller component packets. Raw prompts, empty final answers,
CLI events, timeouts, PIDs, effort levels and elapsed times remain in the
`grok-*` subdirectories. No tool usage or review findings are invented from
these attempts. The two-family **subject experiment** completed; the planned
two-family **code review** did not.

The applied [orchestrate skill](../../../.agents/skills/orchestrate/SKILL.md)
routes code review to “**both** grok `4.7` **and** codex `gpt-6.1-sol xhigh`.”
The unavailable Grok verdict leaves that intended review coverage incomplete.
The completed experimental evidence is delivered with this limitation rather
than calling the timeout an approval or continuing unbounded retries.

## Verification and effect on evidence

[observed] All 124 original trial outcomes replayed from the frozen source and
raw responses; 942 audit checks passed. All 49 post-cohort fault-injection
controls passed. They include a real owned child/descendant cleanup probe,
retained failure denominators, missing timing, malformed usage and invalid
cohort-integrity reporting. Original subject trials were not rerun or filtered
because of review findings. The corrected first-check label changes no warm
timing sample. Repository structural validation passed.

[observed] Repository validation also exposed a stale reference in
`experiments/0001.011-consumer-apps/data/contracts.ts`. Its comment now targets
the existing explicit-boundary section of LLP 0001.011; runtime behavior was
not changed. This was a reference repair outside the learnability experiment.
