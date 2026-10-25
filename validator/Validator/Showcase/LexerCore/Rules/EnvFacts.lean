import Validator.Showcase.LexerCore.Rules.Symbolic

/-!
[inferred] Keep the unknown tail of a symbolic environment opaque. Rewriting
these equations avoids repeatedly unfolding `find?` inside execution proofs.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — explicit initialized local reads.
-/
namespace Validator.Showcase.FragmentV1.Hoare.CoreRules.Symbolic

theorem read_cons (env : Env) (n m : Name) (v : Value) :
    read ((n,v)::env) m = if n = m then .ok v else read env m := by
  by_cases eq : n = m
  · subst m; simp [read,Option.toExcept]
  · have ne : (n == m) = false := by simpa using eq
    simp [read,List.find?,eq,ne,Option.toExcept]

end Validator.Showcase.FragmentV1.Hoare.CoreRules.Symbolic
