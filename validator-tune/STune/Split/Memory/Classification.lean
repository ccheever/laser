import STune.Split.Memory.ScalarStep

-- @ref LLP 0002.003#34-producers — enumerate exactly the accepted nonscalar source instruction families.
namespace STune.Split.Memory.Classification
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def Special (instruction : Instr) : Prop :=
  (∃ load size rt rn offset, instruction = .memory load size rt rn (.offset offset)) ∨
  (∃ rd offset, instruction = .adr false rd offset) ∨
  (∃ called offset, instruction = .branch called offset) ∨
  (∃ condition offset, instruction = .branchCond condition offset) ∨
  (∃ nonzero rt offset, instruction = .compareBranch .x64 nonzero rt offset) ∨
  instruction = .branchReg 30 true

theorem source (instruction : Instr) (form : Metadata.sourceForm instruction = true)
    (notPure : SPromote.PureSound.supported instruction ≠ true) : Special instruction := by
  cases instruction
  all_goals try exact False.elim (notPure (ScalarStep.supported _ form))
  case memory load size rt rn mode =>
    cases mode with
    | offset offset => exact Or.inl ⟨load,size,rt,rn,offset,rfl⟩
    | reg register extend amount =>
      have scalar : Metadata.scalar (.memory load size rt rn (.reg register extend amount)) = true := by simpa only [Metadata.sourceForm] using form
      exact False.elim (notPure (ScalarStep.supported _ scalar))
    | pre offset =>
      have scalar : Metadata.scalar (.memory load size rt rn (.pre offset)) = true := by simpa only [Metadata.sourceForm] using form
      exact False.elim (notPure (ScalarStep.supported _ scalar))
    | post offset =>
      have scalar : Metadata.scalar (.memory load size rt rn (.post offset)) = true := by simpa only [Metadata.sourceForm] using form
      exact False.elim (notPure (ScalarStep.supported _ scalar))
  case adr page rd offset =>
    cases page with
    | false => exact Or.inr (Or.inl ⟨rd,offset,rfl⟩)
    | true => exact False.elim (notPure (ScalarStep.supported _ form))
  case branch called offset => exact Or.inr (Or.inr (Or.inl ⟨called,offset,rfl⟩))
  case branchCond condition offset => exact Or.inr (Or.inr (Or.inr (Or.inl ⟨condition,offset,rfl⟩)))
  case compareBranch width nonzero rt offset =>
    cases width with
    | x64 => exact Or.inr (Or.inr (Or.inr (Or.inr (Or.inl ⟨nonzero,rt,offset,rfl⟩))))
    | w32 => exact False.elim (notPure (ScalarStep.supported _ form))
  case branchReg rt returned =>
    change decide (rt = 30 ∧ returned = true) = true at form
    obtain ⟨rfl,rfl⟩ := of_decide_eq_true form
    exact Or.inr (Or.inr (Or.inr (Or.inr (Or.inr rfl))))

end STune.Split.Memory.Classification
