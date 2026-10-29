import SShape.Split.Control.Deferred
import SShape.Split.Control.RowScalar
import SShape.Split.Control.RowLoad
import SShape.Split.Control.RowStore
import SShape.Split.Control.RowConditional
import SShape.Split.Control.RowBranch
import SShape.Split.Control.RowReturn
import SShape.Split.Control.RowADR

/-! [inferred] Exhaust the frozen ordinary instruction forms. Unsupported
forms are excluded by the independently checked per-site source constraints.
-- @ref LLP 0002.003#34-producers — assemble ordinary actual-state replay.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem ordinary_row (run : Run) (index : Nat) (source target : FragmentV1Machine.State)
    (heap : Heap run source target) (normal : Normal run index source target) (ordinary : ordinary index = true)
    (instruction : Instr) (rest : List Instr) (history : History run (instruction::rest) source)
    (actual : Certificate.source index = instruction)
    (safe : ∀ event ∈ Lower.accesses instruction source.machine, AccessAllowed source event) :
    Boundary run (Word.exec instruction source) (Word.exec (Certificate.target (point index)) target) := by
  have scalar := row_scalar run index source target heap normal ordinary
  have conditional := row_conditional run index source target heap normal ordinary
  have form := ordinary_form index normal.bound ordinary
  cases instruction with
  | branch link off => simpa only [actual] using row_branch run index source target heap normal ordinary link off actual
  | branchReg rt ret =>
    have shape : rt = 30 ∧ ret = true := by simpa only [instructionForm,actual,decide_eq_true_eq] using form
    rcases shape with ⟨rfl,rfl⟩
    simpa only [actual] using row_return run index source target heap normal ordinary actual
  | branchCond cond off => exact (by simpa only [actual] using conditional off (by rw [actual]; rfl))
  | compareBranch width nz rt off => exact (by simpa only [actual] using conditional off (by rw [actual]; rfl))
  | testBranch nz rt bit off => exact (by simpa only [actual] using conditional off (by rw [actual]; rfl))
  | adr page rd off =>
    cases page with
    | false => simpa only [actual] using row_adr run index source target heap normal ordinary rd off actual
    | true => simp [instructionForm,actual,SPromote.PureSound.supported] at form
  | memory load size rt rn mode =>
    have forms := memory_form index normal.bound ordinary load size rt rn mode actual
    have regs := STune.Split.Control.memory_registers load size rt rn mode forms.1
    let rt' : Fin 31 := ⟨rt.toNat,regs.2.1⟩
    let rn' : Fin 31 := ⟨rn.toNat,regs.2.2⟩
    have rtEq : Recipe.reg rt' = rt := by simp only [Recipe.reg,rt',BitVec.ofNat_toNat,BitVec.setWidth_eq]
    have rnEq : Recipe.reg rn' = rn := by simp only [Recipe.reg,rn',BitVec.ofNat_toNat,BitVec.setWidth_eq]
    have typed : Certificate.source index = .memory load size (Recipe.reg rt') (Recipe.reg rn') mode := by rw [rtEq,rnEq]; exact actual
    have history' : History run (Certificate.source index::rest) source := by rw [actual]; exact history
    cases load with
    | false => simpa only [actual] using row_store run index source target heap normal ordinary rest history' size rt' rn' mode typed
    | true =>
      apply Eq.mp (by rw [actual]) (row_load run index source target heap normal ordinary rest history'
        (by rw [actual]; exact safe) size rt' rn' mode typed)
  | _ =>
    first
    | simpa only [actual] using scalar (by rw [actual]; rfl)
    | simp [instructionForm,actual,SPromote.PureSound.supported] at form

 theorem ordinary_step (run : Run) (index : Nat) (source target : FragmentV1Machine.State)
    (heap : Heap run source target) (normal : Normal run index source target) (ordinary : ordinary index = true)
    (instruction : Instr) (rest : List Instr) (history : History run (instruction::rest) source)
    (actual : Certificate.source index = instruction)
    (safe : ∀ event ∈ Lower.accesses instruction source.machine, AccessAllowed source event) :
    Word.Located shapedImage (emitted index) target ∧
      Deferred (Boundary run) (Word.exec instruction source) (Word.execute (emitted index) target) := by
  have emission := (ordinary_facts index normal.bound ordinary).1
  rw [emission]
  exact ⟨ordinary_target_located run index source target heap normal ordinary,
    defer_ready _ _ _ (ordinary_row run index source target heap normal ordinary instruction rest history actual safe)⟩

end SShape.Split.Control
