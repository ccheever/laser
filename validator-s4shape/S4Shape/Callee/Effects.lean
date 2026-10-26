import S4Shape.Callee.Entry

-- @ref LLP 0002.003#118-s4-the-route — accumulate the existing Effect footprint through replayed scalar transitions.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

theorem effect_trans (writes : Addr → Prop) (mutable : List Name)
    (first : Effect fn c t writes mutable) (second : Effect fn t u writes mutable) :
    Effect fn c u writes mutable := by
  obtain ⟨frameF,callersF,growsF,freshF,outsideF,initializedF,cellsF,paramsF,deltaF,logF,writesF⟩ := first
  obtain ⟨frameV,callersV,growsV,freshV,outsideV,initializedV,cellsV,paramsV,deltaV,logV,writesV⟩ := second
  refine ⟨frameV.trans frameF,callersV.trans callersF,Nat.le_trans growsF growsV,freshV,?_,?_,?_,?_,
    deltaV ++ deltaF,?_,?_⟩
  · intro addr outside
    obtain ⟨memF,initF⟩ := outsideF addr outside
    obtain ⟨memV,initV⟩ := outsideV addr outside
    exact ⟨memV.trans memF,initV.trans initF⟩
  · intro addr initialized
    exact initializedV addr (initializedF addr initialized)
  · intro cell bound outside
    have same := cellsV cell (Nat.lt_of_lt_of_le bound growsF) (by simpa only [frameF] using outside)
    exact same.trans (cellsF cell bound outside)
  · intro name member readonly
    exact (paramsV name member readonly).trans (paramsF name member readonly)
  · rw [logV,logF,List.append_assoc]
  · intro event member written j bound
    rcases List.mem_append.mp member with left | right
    · exact writesV event left written j bound
    · exact writesF event right written j bound

theorem assignment_effect (fn : Function) (c : Config) (name : Name) (b : Binding) (value : Value)
    (writes : Addr → Prop) (mutable : List Name)
    (distinct : CellDistinct c.frame) (binding : c.frame.binding name = .ok b)
    (bound : b.cell < c.state.nextCell)
    (fresh : ∀ cell, c.state.nextCell ≤ cell → c.state.cells cell = none)
    (allowed : name ∈ fn.params.flatMap paramNames → name ∈ mutable) :
    Effect fn c {c with state := c.state.setCell b.cell value} writes mutable := by
  refine ⟨rfl,rfl,Nat.le_refl _,?_,?_,?_,?_,?_,[],rfl,by simp⟩
  · intro cell later
    change c.state.nextCell ≤ cell at later
    have different : cell ≠ b.cell := by omega
    simpa only [State.setCell,different,ite_false] using fresh cell later
  · intro addr outside
    exact ⟨rfl,rfl⟩
  · intro addr initialized
    exact initialized
  · intro cell old outside
    have different : cell ≠ b.cell := (outside b (binding_member binding)).symm
    simp only [State.setCell,different,ite_false]
  · intro query formal readonly
    have different : query ≠ name := by
      intro same
      subst query
      exact readonly (allowed formal)
    exact read_setCell_other distinct binding different

#print axioms effect_trans
#print axioms assignment_effect
end S4Shape.Callee
