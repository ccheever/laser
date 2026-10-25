import Validator.Showcase.LexerCore.LiveFrame

/-!
[inferred] Two distinct result destinations preserve all other old named reads.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — precise caller-local return footprint.
-/
namespace Validator.Showcase.FragmentV1.Lexer
open Hoare.CoreRules
variable {c t : Config} {target0 target1 : Binding} {dst0 dst1 name : Name}

 theorem binding_cell_ne_of_name_ne (distinct : CellDistinct f)
    (left : f.binding n = .ok b) (right : f.binding m = .ok d) (names : n ≠ m) : b.cell ≠ d.cell := by
  intro same
  have eq := cell_injective distinct (binding_member left) (binding_member right) same
  exact names ((binding_name left).symm.trans ((congrArg (·.decl.name) eq).trans (binding_name right)))

 theorem read_preserved_except_two (distinct : CellDistinct c.frame)
    (bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell)
    (destination0 : c.frame.binding dst0 = .ok target0)
    (destination1 : c.frame.binding dst1 = .ok target1) (frame : t.frame = c.frame)
    (preserved : ∀ cell, cell < c.state.nextCell → cell ≠ target0.cell → cell ≠ target1.cell →
      t.state.cells cell = c.state.cells cell) (other0 : name ≠ dst0) (other1 : name ≠ dst1) :
    t.frame.read t.state name = c.frame.read c.state name := by
  rw [frame]
  unfold Frame.read
  cases hb : c.frame.binding name with
  | error msg => rfl
  | ok b =>
    have bound := bounds b (binding_member hb)
    have ne0 := binding_cell_ne_of_name_ne distinct hb destination0 other0
    have ne1 := binding_cell_ne_of_name_ne distinct hb destination1 other1
    simp only [Bind.bind,Except.bind,preserved _ bound ne0 ne1]

#print axioms read_preserved_except_two
end Validator.Showcase.FragmentV1.Lexer
