# Route (b) proofs read ignored raw/ inputs at elaboration

**Status:** Closed
**Resolution:** showcase/lexer/regenerate-route-b.sh regenerates all 13 Lean-read inputs from tracked sources and checks tracked inputs.sha256 pins (73af4ec4)
**Systems:** Validator
**Author:** Charlie Cheever
**Date:** 2026-10-29

[observed] `validator-promote/` (merged in fb5af7bb) and `validator-clean/`
read generated files from their git-ignored `raw/` directories while they
elaborate: certificates, analyses, link and demand tables, and for
`SClean/Image.lean` the image bytes themselves. On a checkout without those
directories, `lake build` fails. To reproduce, check out main in a fresh
worktree and run `lake build` in `validator-clean/`. It fails at
`SClean/Image.lean:36` with "no such file or directory".
[observed] `validator-clean/CLEAN.md` flagged this at handoff. The promotion
gate passed only because its worktree had `raw/` copied in from the lane.

[inferred] The files total about 80 MB of JSON, too much to track. The fix
is a tracked regeneration script, starting from tracked sources, with tracked
SHA-256 pins for exactly the files Lean reads. Lane sc-replay
(2026-10-29) is doing it.
