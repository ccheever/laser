import Validator.Showcase.LexerCore.Contracts
import Validator.Showcase.LexerCore.Rules.FrameLayout

/-!
[inferred] Two copied scalar parameters in a fresh indexed frame. All remaining
locals are unassigned, independent of the size of the frozen declaration list.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — caller-side frame preparation.
-/
namespace Validator.Showcase.FragmentV1.Lexer
open Hoare.CoreRules
set_option backward.isDefEq.respectTransparency false

 theorem frame_ready_two (fn : Function) (old : State) (buffers : List Buffer)
    (callers : List Caller) (todo : List Task) (n0 n1 : Name) (v0 v1 : Value)
    (b0 b1 : Binding)
    (params : fn.params.flatMap paramNames = [n0,n1])
    (lookup0 : (Frame.mk fn.name ((indexedBindings fn.locals).map (shiftBinding old.nextCell))
      buffers fn.results).binding n0 = .ok b0)
    (lookup1 : (Frame.mk fn.name ((indexedBindings fn.locals).map (shiftBinding old.nextCell))
      buffers fn.results).binding n1 = .ok b1)
    (cell0 : b0.cell = old.nextCell) (cell1 : b1.cell = old.nextCell+1)
    (typed0 : b0.decl.ty.accepts v0 = true) (typed1 : b1.decl.ty.accepts v1 = true)
    (fresh : ∀ cell, old.nextCell ≤ cell → old.cells cell = none)
    (ranks : ∀ caller ∈ callers, callRank fn.name < callRank caller.frame.function) :
    let frame : Frame := ⟨fn.name,(indexedBindings fn.locals).map (shiftBinding old.nextCell),buffers,fn.results⟩
    let state := (({ old with nextCell := old.nextCell+fn.locals.length }).setCell b0.cell v0).setCell b1.cell v1
    FrameReady fn ⟨state,frame,todo,callers⟩ := by
  let frame : Frame := ⟨fn.name,(indexedBindings fn.locals).map (shiftBinding old.nextCell),buffers,fn.results⟩
  let state := (({ old with nextCell := old.nextCell+fn.locals.length }).setCell b0.cell v0).setCell b1.cell v1
  have distinct : CellDistinct frame := indexed_distinct fn.locals old.nextCell
  have mem0 : b0 ∈ frame.bindings := binding_member lookup0
  have mem1 : b1 ∈ frame.bindings := binding_member lookup1
  have name0 : b0.decl.name = n0 := binding_name lookup0
  have name1 : b1.decl.name = n1 := binding_name lookup1
  have different : b0.cell ≠ b1.cell := by omega
  have bound0 := shifted_bounds fn.locals old.nextCell b0 mem0
  have bound1 := shifted_bounds fn.locals old.nextCell b1 mem1
  refine ⟨rfl,rfl,shifted_declarations _ _,distinct,?_,?_,?_,?_,?_,ranks⟩
  · intro b hb
    have bound := shifted_bounds fn.locals old.nextCell b hb
    refine ⟨bound.1,bound.2.1,?_⟩
    intro v hv
    change state.cells b.cell = some v at hv
    by_cases eq1 : b.cell = b1.cell
    · have eq := cell_injective distinct hb mem1 eq1
      subst b
      have values : v1 = v := by simpa [state,State.setCell] using hv
      simpa only [←values] using typed1
    · by_cases eq0 : b.cell = b0.cell
      · have eq := cell_injective distinct hb mem0 eq0
        subst b
        have values : v0 = v := by simpa [state,State.setCell,eq1] using hv
        simpa only [←values] using typed0
      · simp [state,State.setCell,eq1,eq0,fresh b.cell bound.2.2] at hv
  · intro b hb d hd
    exact shifted_roots _ _ b d hb hd
  · intro n hn
    rw [params] at hn
    rcases List.mem_cons.mp hn with rfl | hn
    · refine ⟨v0,?_⟩
      change frame.read state n = .ok v0
      simp [frame,state,Frame.read,lookup0,State.setCell,different,Option.toExcept,Bind.bind,Except.bind]
    · have eq : n = n1 := by simpa using hn
      subst n
      exact ⟨v1,read_setCell_same lookup1⟩
  · intro b hb notParam
    have bound := shifted_bounds fn.locals old.nextCell b hb
    have ne0 : b.cell ≠ b0.cell := by
      intro eq
      have same := cell_injective distinct hb mem0 eq
      apply notParam
      rw [params,←name0,←same]
      simp
    have ne1 : b.cell ≠ b1.cell := by
      intro eq
      have same := cell_injective distinct hb mem1 eq
      apply notParam
      rw [params,←name1,←same]
      simp
    change state.cells b.cell = none
    simp [state,State.setCell,ne0,ne1,fresh b.cell bound.2.2]
  · intro cell lower
    change state.cells cell = none
    change old.nextCell+fn.locals.length ≤ cell at lower
    have ne0 : cell ≠ b0.cell := by omega
    have ne1 : cell ≠ b1.cell := by omega
    simp [state,State.setCell,ne0,ne1,fresh cell (by omega)]

#print axioms frame_ready_two
end Validator.Showcase.FragmentV1.Lexer
