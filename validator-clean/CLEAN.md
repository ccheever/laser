# Forwarding and dead-code cleanup

**Status:** In progress; requested headline absent
**Author:** Codex, lane sc-promote2b
**Date:** 2026-10-28 UTC

[inferred] This is the lane's working report. The full requested image remains
the target. A checked supporting library is not `SClean.lexer_clean_refines`.
No existing validator package or frozen IR file has been edited, and this lane
has not run any git mutation or commit command.

[observed] `prepare.py` reproduced the exact 6,105-word / 6,027-code-word image
from promotion-only using the existing forwarding and dead passes, without a
layout pass. SHA-256 is
`99cc5f2fad17ba8488425cc67f86d6d5e122e7917616ba141c6cd6751f43ce2c`.
`raw/clean/SHA256SUMS` covers the image and ordinary/counter bench binaries.
The five development variants passed 343 span comparisons and 32 expected
goldens each; the bounded fallback's measured cost is in DESIGN.md.
Sources: `raw/clean/reproduction.json`, `subset-measurement.log`,
`timing-1.jsonl`, `SHA256SUMS`.

[observed] The following support is kernel checked: exact decoder and complete
placement/coverage; the 8,985-to-6,027 position map; scalar compiler semantics;
proved normalization identities; actual private copies, loads, joint stores,
register assignment and branch/link PC laws; fresh reference placement and its
full input/artifact/machine entry; an actual complete reference run obtained
from `SPromote.lexer_promoted_refines`; pure IR expressions, argument preparation,
whole call preparation and returns under pool relocation; complete buffer
shape provenance. Sources: the corresponding SClean modules and the successful
entries of `raw/clean/verification-commands.tsv`.

[observed] Lean diagnostics check all 901 joint symbolic blocks and all 135
source-demand chunks (8,625 context rows), with no failed blocks or chunks.
All 901 graph diagnostics also pass. Bounded kernel reductions and their
pointwise aggregation are building serially. Diagnostics are not reported as
kernel proofs. Sources: `symbolic-result.json`, `flow-result.json`, the Demand
build log and `raw/clean/proof-logs/`.

[inferred] The main open work is the semantic lift from the local checker to a
complete scoped machine path, and source observation transport across the
changed canonical-pool address. In particular, ordinary DataSafe and the old
public scope do not by themselves identify every permitted image read as the
intended pool read. Complete descriptor provenance is being retained to close
that gap. The final no-hypothesis headline, its exact type pin and its owned
admission audit are not yet claimed.

[observed] Start: `2026-10-28T11:36:51Z`. Initial design completed at
`11:53:22Z`; measured fallback cost and full-target decision at `12:26:23Z`.
The ten-hour wall box ends at `21:36:51Z`. Other milestone completion times,
final theorem counts, final checks and revised recipe/integration estimates
will replace this working status at closeout. Sources:
`raw/clean/milestones.txt`, `verification-commands.tsv`.
