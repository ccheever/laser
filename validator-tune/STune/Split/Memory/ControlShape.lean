import STune.Split.Memory.MetadataSound

/-!
[inferred] Literal control/access certificates select only the matching
instruction families and the checked compacted displacement.
-- @ref LLP 0002.003#34-producers — extract recipe shapes before interpreting their machine effects.
-/
namespace STune.Split.Memory.ControlShape
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem kept (index : Nat) (word : Instr) (selected : Certificate.selected index = some word) :
    Certificate.kept index = true := by
  unfold Certificate.selected at selected
  cases retained : Certificate.kept index with
  | false => simp only [retained,Bool.false_eq_true,↓reduceIte] at selected; contradiction
  | true => rfl

theorem branch (index : Nat) (bound : index < 6027) (link : Bool) (offset : Addr)
    (source : Certificate.source index = .branch link offset) :
    Certificate.selected index = some (.branch link (Certificate.displacement index offset)) := by
  have checked := MetadataSound.control index bound
  unfold Checker.control at checked
  rw [source] at checked
  cases selected : Certificate.selected index with
  | none => rw [selected] at checked; try dsimp only at checked; contradiction
  | some word =>
    rw [selected] at checked; try dsimp only at checked
    cases word
    all_goals first | (change false = true at checked; contradiction) | skip
    case branch other displacement =>
      change decide (link = other ∧ displacement = Certificate.displacement index offset) = true at checked
      obtain ⟨rfl,rfl⟩ := of_decide_eq_true checked
      rfl

theorem condition (index : Nat) (bound : index < 6027) (condition : BitVec 4) (offset : Addr)
    (source : Certificate.source index = .branchCond condition offset) :
    Certificate.selected index = some (.branchCond condition (Certificate.displacement index offset)) := by
  have checked := MetadataSound.control index bound
  unfold Checker.control at checked
  rw [source] at checked
  cases selected : Certificate.selected index with
  | none => rw [selected] at checked; try dsimp only at checked; contradiction
  | some word =>
    rw [selected] at checked; try dsimp only at checked
    cases word
    all_goals first | (change false = true at checked; contradiction) | skip
    case branchCond other displacement =>
      change decide (condition = other ∧ displacement = Certificate.displacement index offset) = true at checked
      obtain ⟨rfl,rfl⟩ := of_decide_eq_true checked
      rfl

theorem returned (index : Nat) (bound : index < 6027)
    (source : Certificate.source index = .branchReg 30 true) :
    Certificate.selected index = some (.branchReg 30 true) := by
  have checked := MetadataSound.control index bound
  unfold Checker.control at checked
  rw [source] at checked
  cases selected : Certificate.selected index with
  | none => rw [selected] at checked; try dsimp only at checked; contradiction
  | some word =>
    rw [selected] at checked; try dsimp only at checked
    cases word
    all_goals first | (change false = true at checked; contradiction) | skip
    case branchReg other returned =>
      change decide ((30 : Reg) = other ∧ true = returned) = true at checked
      obtain ⟨same,ret⟩ := of_decide_eq_true checked
      subst other
      subst returned
      rfl

theorem compare (index : Nat) (bound : index < 6027) (nonzero : Bool) (register : Reg) (offset : Addr)
    (source : Certificate.source index = .compareBranch .x64 nonzero register offset) :
    (∃ r, Certificate.selected index = some (.compareBranch .x64 nonzero r (Certificate.displacement index offset))) ∨
    (∃ condition, Certificate.selected index = some (.branchCond condition (Certificate.displacement index offset))) := by
  have checked := MetadataSound.control index bound
  unfold Checker.control at checked
  rw [source] at checked
  cases selected : Certificate.selected index with
  | none => rw [selected] at checked; try dsimp only at checked; contradiction
  | some word =>
    rw [selected] at checked; try dsimp only at checked
    cases word
    all_goals first | (change false = true at checked; contradiction) | skip
    case compareBranch width other r displacement =>
      change decide (Width.x64 = width ∧ nonzero = other ∧ displacement = Certificate.displacement index offset) = true at checked
      obtain ⟨sameWidth,sameNonzero,sameOffset⟩ := of_decide_eq_true checked
      subst width
      subst other
      subst displacement
      exact Or.inl ⟨r,rfl⟩
    case branchCond condition displacement =>
      change decide (displacement = Certificate.displacement index offset) = true at checked
      have sameOffset := of_decide_eq_true checked
      subst displacement
      exact Or.inr ⟨condition,rfl⟩

theorem adr (index : Nat) (bound : index < 6027) (register : Reg) (offset : Addr)
    (source : Certificate.source index = .adr false register offset) :
    Certificate.selected index = none ∨
      ∃ destination, Certificate.selected index = some (.adr false destination (Certificate.displacement index offset)) := by
  have checked := MetadataSound.control index bound
  unfold Checker.control at checked
  rw [source] at checked
  cases selected : Certificate.selected index with
  | none => exact Or.inl rfl
  | some word =>
    rw [selected] at checked; try dsimp only at checked
    cases word
    all_goals first | (change false = true at checked; contradiction) | skip
    case adr page destination displacement =>
      cases page with
      | true => change false = true at checked; contradiction
      | false =>
        change decide (displacement = Certificate.displacement index offset) = true at checked
        have same := of_decide_eq_true checked
        subst displacement
        exact Or.inr ⟨destination,rfl⟩

def accessMode : Address → Bool
  | .offset _ | .reg .. => true
  | _ => false

theorem memory (index : Nat) (bound : index < 6027) (load : Bool) (size : Size) (rt rn : Reg) (offset : Addr)
    (source : Certificate.source index = .memory load size rt rn (.offset offset)) :
    (Certificate.selected index = none ∧ load = true) ∨
      ∃ destination base mode, Certificate.selected index = some (.memory load size destination base mode) ∧ plain mode := by
  have checked := MetadataSound.access index bound
  unfold Checker.accessShape at checked
  rw [source] at checked
  cases selected : Certificate.selected index with
  | none =>
    cases load with
    | false => rw [selected] at checked; try dsimp only at checked; contradiction
    | true => exact Or.inl ⟨rfl,rfl⟩
  | some word =>
    rw [selected] at checked; try dsimp only at checked
    cases word
    all_goals first | (change false = true at checked; contradiction) | skip
    case memory other width destination base mode =>
      change (decide (load = other ∧ size = width) &&
        accessMode mode) = true at checked
      have facts := checked
      simp only [Bool.and_eq_true,decide_eq_true_eq] at facts
      obtain ⟨sameLoad,sameSize⟩ := facts.1
      subst other
      subst width
      refine Or.inr ⟨destination,base,mode,rfl,?_⟩
      cases mode <;> first | trivial | cases facts.2

#print axioms branch
#print axioms compare
#print axioms memory
end STune.Split.Memory.ControlShape
