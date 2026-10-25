# Deduplicate LexerCore Rules against FragmentV1Rules

**Status:** Open
**Systems:** Validator, Showcase
**Author:** Charlie Cheever
**Date:** 2026-10-25

[observed] S3's lexer-composition lanes built a Hoare-rule layer under
`validator/Validator/Showcase/LexerCore/Rules/` (27 modules) alongside the
shared rules in `validator/Validator/Showcase/FragmentV1Rules/`. Several
rules (calls, loops, reads, frames, certificates) overlap.

[inferred] No trust impact: both layers are kernel-checked and the S3 audit
covers what reaches the headline. Cost: duplicated maintenance and build
time. Fix: move the general rules into `FragmentV1Rules/`, keep
lexer-specific ones in `LexerCore/Rules/`, and rerun the S3 audit
(`lake build Validator.S3.Axioms`).
