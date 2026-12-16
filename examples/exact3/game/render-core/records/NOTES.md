## For the lead

The root join.manifest() fails before building with
`AssertionError: game/render-core/src/faults.rs`. inventory.csv counts
238 lines there and values/coverage.csv counts 237. Please switch
inventory.csv and the 41,416 total in manifest() to physical line counts
as in BRIEF.md, or allow both conventions. The records ledger follows
the brief (3,527). The scoped driver checks records ownership and line
counts and uses GROUPS.tsv order with join.join and overlay.integrate.

The production and isolated joins omit shared/contracts/declarations.lsrk
and instance_rows.lsrk. Please include their provider closures in both
before passing RcPipelineBook and RcInstanceLook through to consumers.
