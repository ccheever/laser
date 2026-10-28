import SPromote.BranchSound
import SPromote.ShapeSound

/-!
[inferred] Branch predicates read precisely the checked live scalar inputs.
-- @ref LLP 0002.003#118-s4-the-route — prove source/target branch decisions agree from demanded values.
-/
namespace SPromote.BranchInputs
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

def inputs : Arm64.Instr → List Nat
  | .branchCond .. => [32]
  | .compareBranch _ _ register _ | .testBranch _ register .. => Static.register register
  | _ => []

theorem effects (instruction : Arm64.Instr) (eligible : ControlBoundary.supported instruction = true) :
    Static.effects instruction = some (Static.normalize ⟨inputs instruction,[]⟩) := by
  cases instruction with
  | branch link offset => cases link <;> first | rfl | contradiction
  | branchCond condition offset => rfl
  | compareBranch width nonzero register offset => rfl
  | testBranch nonzero register bit offset => rfl
  | _ => contradiction

theorem demand (row : Context.Row) (instruction : Arm64.Instr) (eligible : ControlBoundary.supported instruction = true) :
    Context.demandEffects row instruction = some ⟨(Static.normalize ⟨inputs instruction,[]⟩).uses.filter (· != 30),[]⟩ := by
  cases instruction with
  | branch link offset => cases link <;> first | rfl | contradiction
  | branchCond condition offset => rfl
  | compareBranch width nonzero register offset => rfl
  | testBranch nonzero register bit offset => rfl
  | _ => contradiction

theorem no_link (row : Static.Row) (instruction : Arm64.Instr)
    (eligible : ControlBoundary.supported instruction = true) (checked : SourceShape.linkUse row instruction = true) :
    30 ∉ row.uses := by
  have shape : SourceShape.linkUse row instruction = (!row.uses.contains 30 && !row.definitions.contains 30) := by
    have normalize (guard : Bool) : (if guard then true else false) = guard := by cases guard <;> rfl
    cases instruction with
    | branch link offset => cases link <;> first | exact normalize _ | contradiction
    | branchCond condition offset => exact normalize _
    | compareBranch width nonzero register offset => exact normalize _
    | testBranch nonzero register bit offset => exact normalize _
    | _ => contradiction
  rw [shape] at checked
  simp only [Bool.and_eq_true] at checked
  exact ShapeSound.not_contains _ _ checked.1

theorem equal (position : Nat) (row : Context.Row) (raw : Static.Row) (instruction : Arm64.Instr)
    (eligible : ControlBoundary.supported instruction = true) (valid : Checked.RowValid position row instruction)
    (shape : Static.effects instruction = some ⟨raw.uses,raw.definitions⟩)
    (sourceShape : SourceShape.rowCheck raw instruction = true)
    (frame : Addr) (source target : Arm64.State)
    (related : Placement.Related (Context.plan row.context) row.live
      (WordView.view 3238 frame source) (WordView.view 3238 frame target)) :
    PureSound.EqualInputs raw.uses source target := by
  have rawEffects := Option.some.inj ((effects instruction eligible).symm.trans shape)
  have rawUses := congrArg Static.Effects.uses rawEffects
  dsimp only at rawUses
  have absent := no_link raw instruction eligible (ShapeSound.valid raw instruction sourceShape).linkUse
  have checked := valid.effects
  rw [demand row instruction eligible,rawUses,ContextPure.without_link raw.uses absent] at checked
  have uses := (congrArg Static.Effects.uses (Option.some.inj checked)).symm
  dsimp only at uses
  apply ContextPure.equal_inputs frame 3238 row.context raw.uses row.live source target related
  intro q member
  exact Checked.uses_live position row instruction valid q (uses ▸ member)

theorem next_equal (raw : Static.Row) (instruction : Arm64.Instr) (index : Nat)
    (eligible : ControlBoundary.supported instruction = true)
    (shape : Static.effects instruction = some ⟨raw.uses,raw.definitions⟩)
    (source target : Arm64.State) (equal : PureSound.EqualInputs raw.uses source target)
    (stack : source.sp = target.sp) : BranchSound.next index source instruction = BranchSound.next index target instruction := by
  have included := PureSound.input_subsets _ (inputs instruction) [] ((effects instruction eligible).symm.trans shape)
  cases instruction with
  | branch link offset => cases link <;> first | rfl | contradiction
  | branchCond condition offset =>
    have flags := equal.2 (included 32 (by exact List.mem_cons_self))
    simp only [BranchSound.next,flags]
  | compareBranch width nonzero register offset =>
    have read := PureSound.read_width raw.uses source target equal stack width register false included
    simp only [BranchSound.next,read]
  | testBranch nonzero register bit offset =>
    have read := PureSound.read_input raw.uses source target equal register included
    simp only [BranchSound.next,read]
  | _ => contradiction

#print axioms equal
#print axioms next_equal
end SPromote.BranchInputs
