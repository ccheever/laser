import SClean.Split.Safety.CleanupReadSafety

/-!
[inferred] Successful ordinary target execution is scalar or an aligned
private word operation. Read/store schedule certificates tie any actual
memory event back to its genuine source instruction.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — prove private and scalar target accesses before executing an ordinary row.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Position.target Position.point Position.kept

theorem retained_store_source (index : Nat) (bound : index < 8985) (kept : Position.kept index = true)
    (store : SafetyShape.writes (Position.target (Position.point index)) = true) :
    Position.target (Position.point index) = Position.source index := by
  have checked := InstructionRows.safety index bound
  unfold SafetyShape.rowCheck at checked
  cases sourceWrites : SafetyShape.writes (Position.source index) with
  | false => simp only [sourceWrites,Bool.false_eq_true,↓reduceIte,kept,store,Bool.not_true,Bool.false_or] at checked
  | true => simpa only [sourceWrites,↓reduceIte,kept,Bool.true_and,decide_eq_true_eq] using checked

inductive OrdinaryKind (instruction : Arm64.Instr) : Prop
  | word (load : Bool) (destination : Fin 31) (slot : Fin 3238)
      (actual : instruction = .memory load .x (Recipe.reg destination) 6 (.offset (BitVec.ofNat 64 (8*slot.val))))
  | pure (eligible : SPromote.PureSound.supported instruction = true)

theorem ordinary_kind (instruction : Arm64.Instr) (values next : Nat → Term)
    (checked : Symbolic.ordinary instruction values = some next) : OrdinaryKind instruction := by
  unfold Symbolic.ordinary at checked
  split at checked
  · rename_i load rt offset
    split at checked
    · rename_i eligible
      let destination : Fin 31 := ⟨rt.toNat,eligible.2.2⟩
      let slot : Fin 3238 := ⟨offset.toNat/8,by have := eligible.2.1; omega⟩
      have numeric : 8*slot.val = offset.toNat := by dsimp [slot]; have := eligible.1; omega
      have offsetEq : BitVec.ofNat 64 (8*slot.val) = offset := by rw [numeric,BitVec.ofNat_toNat,BitVec.setWidth_eq]
      have registerEq : Recipe.reg destination = rt := by apply BitVec.eq_of_toNat_eq; rw [Recipe.reg_toNat]
      exact .word load destination slot (by rw [registerEq,offsetEq]; rfl)
    · contradiction
  · apply OrdinaryKind.pure
    unfold Symbolic.executeScalar at checked
    cases instruction <;> simp only [Scalar.compile] at checked <;> first | contradiction | rfl

theorem cleanup_pure_no_accesses (instruction : Arm64.Instr) (state : Arm64.State)
    (eligible : SPromote.PureSound.supported instruction = true) : Lower.accesses instruction state = [] := by
  cases instruction <;> first | rfl | contradiction

theorem target_option_some (index : Nat) (instruction : Arm64.Instr) (selected : targetOption index = some instruction) :
    Position.kept index = true ∧ Position.target (Position.point index) = instruction := by
  unfold targetOption at selected
  split at selected
  · rename_i kept
    exact ⟨kept,Option.some.inj selected⟩
  · contradiction

theorem cleanup_ordinary_safety (run : Run) (index : Nat) (source target : FragmentV1Machine.State)
    (heap : CleanupHeap run source target) (bound : index < 8985)
    (values next : Nat → Term) (checked : Symbolic.optional (targetOption index) values = some next)
    (sourceSafe : ∀ event ∈ Lower.accesses (Position.source index) source.machine, AccessAllowed source event) :
    OptionalSafe (targetOption index) target := by
  cases selected : targetOption index with
  | none => intro candidate member; contradiction
  | some instruction =>
    rw [selected] at checked
    have chosen := target_option_some index instruction selected
    intro candidate member
    have same : candidate = instruction := List.mem_singleton.mp member
    subst candidate
    cases ordinary_kind instruction values next checked with
    | pure eligible => intro event member; rw [cleanup_pure_no_accesses instruction target.machine eligible] at member; contradiction
    | word load destination slot actual =>
      have sourceInstruction : Position.source index = instruction := by
        cases load with
        | true =>
          have reads : ReadShape.reads (Position.target (Position.point index)) = true := by rw [chosen.2,actual]; rfl
          exact (ReadShapeSound.retained index bound chosen.1 reads).symm.trans chosen.2
        | false =>
          have writes : SafetyShape.writes (Position.target (Position.point index)) = true := by rw [chosen.2,actual]; rfl
          exact (retained_store_source index bound chosen.1 writes).symm.trans chosen.2
      rw [sourceInstruction,actual] at sourceSafe
      rw [actual]
      cases load with
      | true => exact cleanup_private_load_allowed run source target heap destination slot sourceSafe
      | false =>
        exact StoreSafety.scalar run.a run.base source target heap.sourceRegions heap.targetRegions .x destination 6 _
          (heap.sourceBase.trans heap.targetBase.symm) sourceSafe

end SClean.Split.Safety
