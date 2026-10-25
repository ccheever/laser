import Validator.Showcase.LexerLeaf.Scanners.TemplateCommon

/-!
[inferred] Template scalar expressions refer to both source and token descriptors.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — descriptor lengths are actual checked values.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple

def templateLengths (a : EntryInput) (name : Name) : EvalM Value :=
  if name = "toks" then .ok (u64 a.tokenCapacity) else sourceLengths a name

theorem template_lengths (source : Source a c) (tokens : Tokens a c) (name : Name) :
    Sound (templateLengths a name) (FragmentV1.eval c.frame c.state (.len name)) := by
  unfold templateLengths
  split
  next h => subst name; exact token_lengths tokens "toks"
  next h => exact source_lengths source name

end Validator.Showcase.FragmentV1.Lexer.Scanners
