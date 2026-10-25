import Validator.Showcase.LexerCore.LiveFrame
import Validator.Showcase.LexerCore.Rules.ReadOnly

/-!
[inferred] Compose complete contract effects, including the allocator, protected
parameters and real access deltas. The function and footprint remain arbitrary.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — compositional initialized output and write footprints.
-/
namespace Validator.Showcase.FragmentV1.Lexer
open Hoare.CoreRules
variable {fn : Function} {before middle after : Config} {writes : Addr → Prop}
  {mutableParams : List Name}

 theorem Effect.trans (first : Effect fn before middle writes mutableParams)
    (second : Effect fn middle after writes mutableParams) :
    Effect fn before after writes mutableParams := by
  rcases first with ⟨frame1,callers1,next1,fresh1,bytes1,init1,cells1,params1,
    delta1,access1,writes1⟩
  rcases second with ⟨frame2,callers2,next2,fresh2,bytes2,init2,cells2,params2,
    delta2,access2,writes2⟩
  refine ⟨frame2.trans frame1,callers2.trans callers1,by omega,fresh2,?_,?_,?_,?_,
    delta2++delta1,by simp [access2,access1,List.append_assoc],?_⟩
  · intro addr outside
    exact ⟨(bytes2 addr outside).1.trans (bytes1 addr outside).1,
      (bytes2 addr outside).2.trans (bytes1 addr outside).2⟩
  · intro addr initialized; exact init2 addr (init1 addr initialized)
  · intro cell old outside
    exact (cells2 cell (by omega) (by simpa only [frame1] using outside)).trans
      (cells1 cell old outside)
  · intro name param immutable
    exact (params2 name param immutable).trans (params1 name param immutable)
  · intro e member write j bound
    rcases List.mem_append.mp member with member | member
    · exact writes2 e member write j bound
    · exact writes1 e member write j bound

 theorem Effect.weaken (h : Effect fn before after writes mutableParams)
    (larger : ∀ addr, writes addr → allowed addr) : Effect fn before after allowed mutableParams := by
  rcases h with ⟨frame,callers,next,fresh,bytes,initialized,cells,params,delta,access,stores⟩
  refine ⟨frame,callers,next,fresh,?_,initialized,cells,params,delta,access,?_⟩
  · intro addr outside
    exact bytes addr (fun wrote => outside (larger addr wrote))
  · intro e member write j bound
    exact larger _ (stores e member write j bound)

 theorem Effect.allow_mutable (h : Effect fn before after writes mutableParams)
    (larger : ∀ name ∈ mutableParams, name ∈ allowedParams) :
    Effect fn before after writes allowedParams := by
  rcases h with ⟨frame,callers,next,fresh,bytes,initialized,cells,params,trace⟩
  refine ⟨frame,callers,next,fresh,bytes,initialized,cells,?_,trace⟩
  intro name param immutable
  exact params name param (fun mutable => immutable (larger name mutable))

 theorem effect_of_local (live : LiveFrame fn before) (frame : after.frame = before.frame)
    (callers : after.callers = before.callers)
    (effect : LocalEffect before.frame (fn.params.flatMap paramNames) before.state after.state) :
    Effect fn before after (fun _ => False) := by
  have afterLive := live.local frame callers effect
  rcases effect with ⟨next,mem,init,access,cells,params⟩
  refine ⟨frame,callers,by omega,afterLive.fresh,?_,?_,?_,?_,[],?_,by simp⟩
  · intro addr _; exact ⟨congrFun mem addr,congrFun init addr⟩
  · intro addr initialized; simpa only [init] using initialized
  · intro cell _ outside; exact cells cell outside
  · intro name param _; rw [frame]; exact params name param
  · simpa using access

 theorem effect_of_read (live : LiveFrame fn before) (frame : after.frame = before.frame)
    (callers : after.callers = before.callers)
    (effect : ReadEffect (fn.params.flatMap paramNames) before.frame before.state after.state) :
    Effect fn before after (fun _ => False) := by
  have pureEffect := effect_of_local
    (after := { after with state := { after.state with accesses := before.state.accesses } })
    live frame callers effect.1
  rcases pureEffect with ⟨frame,callers,next,fresh,bytes,init,cells,params,_⟩
  obtain ⟨delta,access,reads⟩ := effect.2
  refine ⟨frame,callers,next,fresh,bytes,init,cells,params,delta,access,?_⟩
  intro e member write j bound
  have read := reads e member
  rw [write] at read
  contradiction

#print axioms Effect.trans
#print axioms Effect.weaken
#print axioms Effect.allow_mutable
#print axioms effect_of_local
#print axioms effect_of_read
end Validator.Showcase.FragmentV1.Lexer
