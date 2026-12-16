# Collections audit response

## F1 — standalone staging

I reproduced the missing `cli` import with the audited collections
tree from 03cc742837 and the lead's oracle from that same revision.
With PYTHONPATH unset, the build stopped at shared.py line 6 with
`ModuleNotFoundError: No module named 'cli'` after checking base.

Commit 4a78960da7 already put the lead's oracle directory first during
staging. The launcher now unsets PYTHONPATH on every invocation, so
an inherited path cannot conceal a missing dependency. The join also
saves and restores the caller's join, cli and parity_report modules.
It loads shared.py and runs the three staging helpers within the same
import scope. Each helper resolves the files in the selected checkout.

I reran `check.sh build` from outside the repository with PYTHONPATH,
CL_LOWER, RUST_TREE, EXACT3_BASE, LANE_ROOT and LANE unset. The build
passed. The ordinary check uses that same staging path.

## Scope of the review

F1 was the sole finding. The auditor confirmed all seven coverage
rows, rejected M1 through M8 and the Rust-answer substitution, and
reported zero differences in 2,000,074 independent comparisons.
There was no mismatching result or accepted mutation to reproduce.
The reviewed snapshot predates the checked file, scope and type work.
The current results and remaining dependencies are in REPORT.md.
