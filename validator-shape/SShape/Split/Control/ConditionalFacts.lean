import SShape.Split.Control.Address
import SShape.Split.Control.PCOnly
import SShape.Split.Control.EffectInputs
import SShape.Split.Control.CoordinateFacts

/-! [inferred] Real conditional operands are live and have equal values.
Relocation changes only the branch displacement, leaving those operands intact.
-- @ref LLP 0002.003#34-producers — select conditional branches from actual state equality.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem offset_pc_only (instruction : Instr) (off : Addr) (found : STune.Split.Control.branchOffset instruction = some off) :
    pcOnly instruction = true := by
  cases instruction <;> simp only [STune.Split.Control.branchOffset] at found <;> first | contradiction | rfl

 theorem conditional_shape (index : Nat) (bound : index < 4419) (ordinary : ordinary index = true) (off : Addr)
    (offset : STune.Split.Control.branchOffset (Certificate.source index) = some off) : destinationShape index off = true := by
  have form := ordinary_form index bound ordinary
  generalize actual : Certificate.source index = instruction at offset form
  cases instruction <;> simp only [STune.Split.Control.branchOffset] at offset <;> first | contradiction | cases offset
  all_goals simp only [instructionForm,actual,Bool.and_eq_true] at form
  all_goals first | exact form | exact form.1

 theorem relocated_offset (index : Nat) (off : Addr)
    (offset : STune.Split.Control.branchOffset (Certificate.source index) = some off) :
    STune.Split.Control.branchOffset (Checker.relocated index) = some (displacement index off) := by
  unfold Checker.relocated
  generalize actual : Certificate.source index = instruction at offset ⊢
  cases instruction <;> simp only [STune.Split.Control.branchOffset] at offset <;> first | contradiction | cases offset
  all_goals rfl

 theorem conditional_successor (index : Nat) (ordinary : ordinary index = true) (off : Addr) (value : Bool)
    (offset : STune.Split.Control.branchOffset (Certificate.source index) = some off) :
    (if value then (BitVec.ofNat 64 (4*index)+off).toNat/4 else index+1) ∈ realNext liveData.calls index := by
  rw [ordinary_next index ordinary]
  generalize actual : Certificate.source index = instruction at offset ⊢
  cases instruction <;> simp only [STune.Split.Control.branchOffset] at offset <;> first | contradiction | cases offset
  all_goals cases value <;> simp [Checker.next]

 theorem predicate_relocated (index : Nat) (state : Arm64.State) :
    STune.Split.Control.predicate (Checker.relocated index) state = STune.Split.Control.predicate (Certificate.source index) state := by
  unfold Checker.relocated
  cases Certificate.source index <;> first | rfl | skip
  rename_i page rd off
  cases page <;> rfl

 theorem predicate_inputs (instruction : Instr) (summary : SPromote.Static.Effects)
    (effect : SPromote.Static.effects instruction = some summary) (source target : Arm64.State)
    (inputs : Agree summary.uses source target) :
    STune.Split.Control.predicate instruction source = STune.Split.Control.predicate instruction target := by
  cases instruction with
  | branchCond condition off =>
    change some (SPromote.Static.normalize ⟨[32],[]⟩) = some summary at effect
    have used := SPromote.PureSound.input_subsets summary [32] [] effect 32 (List.mem_singleton_self _)
    simp only [STune.Split.Control.predicate,inputs.2 used]
  | compareBranch width nonzero rt off =>
    change some (SPromote.Static.normalize ⟨SPromote.Static.register rt,[]⟩) = some summary at effect
    have same := SPromote.PureSound.read_input summary.uses source target inputs rt
      (SPromote.PureSound.input_subsets summary _ [] effect)
    simp only [STune.Split.Control.predicate,Arm64.State.read,same]
  | testBranch nonzero rt bit off =>
    change some (SPromote.Static.normalize ⟨SPromote.Static.register rt,[]⟩) = some summary at effect
    have same := SPromote.PureSound.read_input summary.uses source target inputs rt
      (SPromote.PureSound.input_subsets summary _ [] effect)
    simp only [STune.Split.Control.predicate,same]
  | _ => rfl

 theorem conditional_keys (index : Nat) (bound : index < 4419) (ordinary : ordinary index = true) (off : Addr)
    (offset : STune.Split.Control.branchOffset (Certificate.source index) = some off)
    (summary : SPromote.Static.Effects) (effect : SPromote.Static.effects (Certificate.source index) = some summary) :
    ∀ q ∈ summary.uses, q < 30 ∨ q = 32 := by
  have form := ordinary_form index bound ordinary
  generalize actual : Certificate.source index = instruction at offset form effect
  cases instruction <;> simp only [STune.Split.Control.branchOffset] at offset <;> first | contradiction | cases offset
  case branchCond condition =>
    change some (SPromote.Static.normalize ⟨[32],[]⟩) = some summary at effect
    intro q used
    rw [←Option.some.inj effect] at used
    have same : q = 32 := List.mem_singleton.mp (by simpa only [SPromote.SummarySound.mem_normalize_uses] using used)
    exact Or.inr same
  case compareBranch width nonzero rt =>
    simp only [instructionForm,actual,Bool.and_eq_true] at form
    have bound : rt.toNat < 30 := of_decide_eq_true form.2
    change some (SPromote.Static.normalize ⟨SPromote.Static.register rt,[]⟩) = some summary at effect
    intro q used
    rw [←Option.some.inj effect] at used
    have member : q ∈ SPromote.Static.register rt := by simpa only [SPromote.SummarySound.mem_normalize_uses] using used
    exact Or.inl (register_key rt (by omega) q member)
  case testBranch nonzero rt bit =>
    simp only [instructionForm,actual,Bool.and_eq_true] at form
    have bound : rt.toNat < 30 := of_decide_eq_true form.2
    change some (SPromote.Static.normalize ⟨SPromote.Static.register rt,[]⟩) = some summary at effect
    intro q used
    rw [←Option.some.inj effect] at used
    have member : q ∈ SPromote.Static.register rt := by simpa only [SPromote.SummarySound.mem_normalize_uses] using used
    exact Or.inl (register_key rt (by omega) q member)

 theorem conditional_effect (instruction : Instr) (off : Addr)
    (offset : STune.Split.Control.branchOffset instruction = some off) :
    ∃ summary, SPromote.Static.effects instruction = some summary := by
  cases instruction <;> simp only [STune.Split.Control.branchOffset] at offset <;> first | contradiction | exact ⟨_,rfl⟩

 theorem conditional_predicate (instruction : Instr) (off : Addr) (state : Arm64.State)
    (offset : STune.Split.Control.branchOffset instruction = some off) :
    ∃ value, STune.Split.Control.predicate instruction state = some value := by
  cases instruction <;> simp only [STune.Split.Control.branchOffset] at offset <;> first | contradiction | exact ⟨_,rfl⟩

end SShape.Split.Control
