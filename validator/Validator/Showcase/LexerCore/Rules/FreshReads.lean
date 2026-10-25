import Validator.Showcase.LexerCore.Rules.Locals

/-!
[inferred] Copied scalar arguments use fresh cells and cannot affect later
caller reads, regardless of the allocator metadata in the intermediate state.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — left-to-right argument snapshots.
-/
namespace Validator.Showcase.FragmentV1.Hoare.CoreRules

 theorem read_cell_above (f : Frame) (base : Nat)
    (bounds : ∀ b ∈ f.bindings, b.cell < base) (s : State) (cell : Nat) (value : Value)
    (name : Name) (lower : base ≤ cell) : f.read (s.setCell cell value) name = f.read s name := by
  unfold Frame.read
  cases hb : f.binding name with
  | error msg => rfl
  | ok b =>
    have bound := bounds b (binding_member hb)
    simp [Bind.bind,Except.bind,State.setCell,show b.cell ≠ cell from by omega]

#print axioms read_cell_above
end Validator.Showcase.FragmentV1.Hoare.CoreRules
