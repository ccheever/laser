import SPromote.Names
import SPromote.ControlFrame

/-!
[inferred] Every validated control row preserves its demanded scalar values.
Branch destination and LR-origin obligations remain separate from this data
lemma; no equality of the two raw link words is assumed.
-- @ref LLP 0002.003#118-s4-the-route — compose checked live sets with relocated machine control.
-/
namespace SPromote.ContextControl
open Validator Showcase.FragmentV1 Lower.FragmentV1 Placement
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem names_out (position : Nat) (row : Context.Row) (instruction : Arm64.Instr)
    (valid : Checked.RowValid position row instruction) :
    ∀ q ∈ row.out, Context.validName q = true := by
  intro q member
  apply List.all_eq_true.mp valid.names q
  simp only [List.mem_append]
  exact Or.inl (Or.inl (Or.inr member))

theorem related (position : Nat) (row : Context.Row) (base : Addr) (words : Nat)
    (source target : Arm64.State) (instruction : Arm64.Instr)
    (valid : Checked.RowValid position row instruction)
    (eligible : ControlFrame.supported instruction = true) (index next : Nat)
    (definitions : row.definitions = [])
    (related : Related (Context.plan row.context) row.live
      (WordView.view words base source) (WordView.view words base target)) :
    Related (Context.plan row.context) row.out
      (WordView.view words base (Arm64.exec instruction source))
      (WordView.view words base (Arm64.exec (TargetCheck.relocated index next instruction) target)) := by
  apply ControlFrame.control_related words base (Context.plan row.context) row.live row.out
    source target instruction eligible index next
  · intro q member
    exact (Names.valid_name q (names_out position row instruction valid q member)).2
  · intro q member
    exact Names.no_link row.context q (names_out position row instruction valid q member)
  · intro q member
    exact Checked.carried_live position row instruction valid q member (by simp [definitions])
  · exact related

theorem call_definitions (position : Nat) (row : Context.Row) (offset : Addr)
    (valid : Checked.RowValid position row (.branch true offset)) : row.definitions = [] := by
  have effects := valid.effects
  change some (Static.Effects.mk [6] []) = some ⟨row.uses,row.definitions⟩ at effects
  exact (congrArg Static.Effects.definitions (Option.some.inj effects)).symm

theorem return_definitions (position : Nat) (row : Context.Row)
    (valid : Checked.RowValid position row (.branchReg 30 true)) : row.definitions = [] := by
  have effects := valid.effects
  change some (Static.Effects.mk [6] []) = some ⟨row.uses,row.definitions⟩ at effects
  exact (congrArg Static.Effects.definitions (Option.some.inj effects)).symm

#print axioms related
end SPromote.ContextControl
