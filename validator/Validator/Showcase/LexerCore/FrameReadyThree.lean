import Validator.Showcase.LexerCore.FrameReadyTwo

/-!
[inferred] Three copied scalar parameters in a fresh indexed frame.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — fresh scalar copies before buffer borrowing.
-/
namespace Validator.Showcase.FragmentV1.Lexer
open Hoare.CoreRules
set_option backward.isDefEq.respectTransparency false

 theorem frame_ready_three (fn : Function) (old : State) (buffers : List Buffer)
    (callers : List Caller) (todo : List Task) (n0 n1 n2 : Name) (v0 v1 v2 : Value)
    (b0 b1 b2 : Binding)
    (params : fn.params.flatMap paramNames = [n0,n1,n2])
    (lookup0 : (Frame.mk fn.name ((indexedBindings fn.locals).map (shiftBinding old.nextCell)) buffers fn.results).binding n0 = .ok b0)
    (lookup1 : (Frame.mk fn.name ((indexedBindings fn.locals).map (shiftBinding old.nextCell)) buffers fn.results).binding n1 = .ok b1)
    (lookup2 : (Frame.mk fn.name ((indexedBindings fn.locals).map (shiftBinding old.nextCell)) buffers fn.results).binding n2 = .ok b2)
    (cell0 : b0.cell = old.nextCell) (cell1 : b1.cell = old.nextCell+1) (cell2 : b2.cell = old.nextCell+2)
    (typed0 : b0.decl.ty.accepts v0 = true) (typed1 : b1.decl.ty.accepts v1 = true) (typed2 : b2.decl.ty.accepts v2 = true)
    (fresh : ∀ cell, old.nextCell ≤ cell → old.cells cell = none)
    (ranks : ∀ caller ∈ callers, callRank fn.name < callRank caller.frame.function) :
    let frame : Frame := ⟨fn.name,(indexedBindings fn.locals).map (shiftBinding old.nextCell),buffers,fn.results⟩
    let state := ((({ old with nextCell := old.nextCell+fn.locals.length }).setCell b0.cell v0).setCell b1.cell v1).setCell b2.cell v2
    FrameReady fn ⟨state,frame,todo,callers⟩ := by
  let frame : Frame := ⟨fn.name,(indexedBindings fn.locals).map (shiftBinding old.nextCell),buffers,fn.results⟩
  let state := ((({ old with nextCell := old.nextCell+fn.locals.length }).setCell b0.cell v0).setCell b1.cell v1).setCell b2.cell v2
  have distinct : CellDistinct frame := indexed_distinct fn.locals old.nextCell
  have mem0 : b0 ∈ frame.bindings := binding_member lookup0
  have mem1 : b1 ∈ frame.bindings := binding_member lookup1
  have mem2 : b2 ∈ frame.bindings := binding_member lookup2
  have name0 := binding_name lookup0
  have name1 := binding_name lookup1
  have name2 := binding_name lookup2
  have ne01 : b0.cell ≠ b1.cell := by omega
  have ne02 : b0.cell ≠ b2.cell := by omega
  have ne12 : b1.cell ≠ b2.cell := by omega
  have bound2 := shifted_bounds fn.locals old.nextCell b2 mem2
  refine ⟨rfl,rfl,shifted_declarations _ _,distinct,?_,?_,?_,?_,?_,ranks⟩
  · intro b hb
    have bound := shifted_bounds fn.locals old.nextCell b hb
    refine ⟨bound.1,bound.2.1,?_⟩
    intro v hv
    change state.cells b.cell = some v at hv
    by_cases eq2 : b.cell = b2.cell
    · have eq := cell_injective distinct hb mem2 eq2
      subst b
      have values : v2 = v := by simpa [state,State.setCell] using hv
      simpa only [←values] using typed2
    · by_cases eq1 : b.cell = b1.cell
      · have eq := cell_injective distinct hb mem1 eq1
        subst b
        have values : v1 = v := by simpa [state,State.setCell,eq2] using hv
        simpa only [←values] using typed1
      · by_cases eq0 : b.cell = b0.cell
        · have eq := cell_injective distinct hb mem0 eq0
          subst b
          have values : v0 = v := by simpa [state,State.setCell,eq1,eq2] using hv
          simpa only [←values] using typed0
        · simp [state,State.setCell,eq2,eq1,eq0,fresh b.cell bound.2.2] at hv
  · intro b hb d hd
    exact shifted_roots _ _ b d hb hd
  · intro n hn
    rw [params] at hn
    rcases List.mem_cons.mp hn with rfl | hn
    · refine ⟨v0,?_⟩
      change frame.read state n = .ok v0
      simp [frame,state,Frame.read,lookup0,State.setCell,ne01,ne02,Option.toExcept,Bind.bind,Except.bind]
    · rcases List.mem_cons.mp hn with rfl | hn
      · refine ⟨v1,?_⟩
        change frame.read state n = .ok v1
        simp [frame,state,Frame.read,lookup1,State.setCell,ne12,Option.toExcept,Bind.bind,Except.bind]
      · have eq : n = n2 := by simpa using hn
        subst n
        exact ⟨v2,read_setCell_same lookup2⟩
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
    have ne2 : b.cell ≠ b2.cell := by
      intro eq
      have same := cell_injective distinct hb mem2 eq
      apply notParam
      rw [params,←name2,←same]
      simp
    change state.cells b.cell = none
    simp [state,State.setCell,ne0,ne1,ne2,fresh b.cell bound.2.2]
  · intro cell lower
    change state.cells cell = none
    change old.nextCell+fn.locals.length ≤ cell at lower
    have ne0 : cell ≠ b0.cell := by omega
    have ne1 : cell ≠ b1.cell := by omega
    have ne2 : cell ≠ b2.cell := by omega
    simp [state,State.setCell,ne0,ne1,ne2,fresh cell (by omega)]

#print axioms frame_ready_three
end Validator.Showcase.FragmentV1.Lexer
