import S6.Root.Refinement
import S6.LexSpans.Closed

/-!
[observed] The root closure (`S6.Root.source_refines_of`) takes the two
`lex_spans` joints as hypotheses; both are now closed against the frozen
`LexSpansEntry`. [inferred] (orchestrator) Instantiating them leaves only the
image's own `Refines lexerS3` proof: every proved lexer image is also refined
by the checked-in Laser source, with no front-end premise.
-- @ref LLP 0002.003#4-sequence-gates-and-cost — S6 removes the front end only after source root closure.
-/
namespace S6
open Validator Validator.Showcase.FragmentV1

theorem source_refines (image : FragmentV1Machine.Artifact) (proved : Refines lexerS3 image) :
    S6.Root.SourceRefines image :=
  S6.Root.source_refines_of S6.LexSpans.lex_spans_normal_closed
    S6.LexSpans.lex_spans_trap_closed image proved

#print axioms source_refines
end S6
