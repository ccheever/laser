import Validator.Showcase.LexerCore.Effects

/-!
[inferred] Local scalar prefixes may update a stated subset of parameters.
All remaining parameters use the actual protected-read footprint.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — explicit mutable-parameter scalar effects.
-/
namespace Validator.Showcase.FragmentV1.Lexer
open Hoare.CoreRules

 theorem effect_of_local_except (live : LiveFrame fn before) (frame : after.frame = before.frame)
    (callers : after.callers = before.callers) (effect : LocalEffect before.frame readonly before.state after.state)
    (names : ∀ name ∈ fn.params.flatMap paramNames, name ∉ mutableParams → name ∈ readonly) :
    Effect fn before after (fun _ => False) mutableParams := by
  have afterLive := live.local frame callers effect
  rcases effect with ⟨next,mem,init,access,cells,params⟩
  refine ⟨frame,callers,by omega,afterLive.fresh,?_,?_,?_,?_,[],by simpa using access,by simp⟩
  · intro addr _; exact ⟨congrFun mem addr,congrFun init addr⟩
  · intro addr initialized; simpa only [init] using initialized
  · intro cell _ outside; exact cells cell outside
  · intro name param immutable
    rw [frame]
    exact params name (names name param immutable)

#print axioms effect_of_local_except
end Validator.Showcase.FragmentV1.Lexer
