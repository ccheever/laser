# Review repair round 1

[observed] The root's independent Codex review established a material source
shadowing defect: an inner `let mut lo = prefix.to_list()` changed the model's
outer `lo`, although the actual outer binding stayed unchanged. The source could
fail actual range membership while both routes claimed success. The code and
measurements under `raw/final` are pre-review evidence and are superseded.
Pre-repair implementations are preserved under `before/` with the root's review
packet providing the independent probe and review provenance.

[observed] The typed AST bridge now checks all parameter and pattern binder names
with a function-global seen set. Duplicate/shadow names in nested blocks, tuple
and variant patterns, match arms and loops reject. This narrows the admitted
fragment: valid shadowing and repeated independent loop binder names are not
claimed. Direct-name let initializers also reject as unsupported alias
introduction. Name-to-name list assignment consumes the modeled source place;
subsequent reads of that place reject rather than silently retaining an alias.
Every accepted method remains identified by its checked builtin identity.

[observed] Self-review identified two further material accepted-source risks.
After common-prefix cancellation, comparing an empty residual against an
arbitrary suffix treated that suffix as necessarily nonempty. The model now
uses its exact symbolic residual length. Also, `&&` evaluated both operands,
which could execute a source write on a false left operand. The model now
splits true/false paths and skips the right operand on the false path. Ordinary
comparisons preserve left-before-right evaluation. Standalone early returns
still work; nested returns in arguments/conditions reject at typed AST
validation, avoiding continuation after an unmodeled return.

[observed] Actual source regressions cover inner shadowing, an additional
empty-suffix condition, and a false short-circuit write. Pilot fails all three.
Shadowing rejects typed extraction; the two semantic changes produce caller
counterexamples in both proof routes. The first scratch empty-suffix probe used
an invalid view/list comparison and was discarded. Its corrected probe clones
the prefix before comparing two lists; it typechecks, extracts, fails Pilot,
and yields the intended membership counterexamples. All probe commands,
outputs and reports are preserved in this directory.

[observed] Baseline and legitimate early-empty-return source still pass Pilot
and both all-input caller proof routes after the repair. The complete paired
maintenance matrix must be rerun under `raw/final-reviewed`; earlier timings
cannot be relabeled as this revised implementation's results.

[observed] The repair round's prospective wall timing started at
`2026-10-23T22:01:55Z`. Model tokens, human hours, and per-route authoring/repair
labor were not separately measured. The root records independent review costs.
