import SClean.PureRows

/-!
[inferred] Direct private loads and stores use backwards demand only for the
copied source value when their destination is live. Saved LR words remain a
separate origin invariant, so an undemanded LR copy has no scalar obligation.
-- @ref LLP 0002.003#34-producers — derive actual private copy interpretation under live values.
-/
namespace SClean.CopyRows
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def before (row : Demand.Row) (q : Nat) : Prop := q ∈ row.live ∨ q = 33

theorem copy (row : Demand.Row) (values : Nat → Term) (environment : Environment)
    (frame : Addr) (state : Arm64.State) (operation : SPromote.CopyMachine.Copy 3238)
    (frameBase : state.x 6 = frame) (nowrap : frame.toNat+25904 ≤ 2^64)
    (holds : Represents (before row) values environment frame state)
    (carry : ∀ q ∈ row.out, q ≠ operation.pair.1 → q ∈ row.live)
    (needed : operation.pair.1 ∈ row.out → operation.pair.2 ∈ row.live)
    (sourceValid : valid operation.pair.2 = true) :
    Represents (· ∈ row.out) (Symbolic.update values operation.pair.1 (values operation.pair.2)) environment frame
      (Arm64.exec operation.instruction state) :=
  CopyInterpretation.represents (before row) (· ∈ row.out) values environment frame state operation frameBase nowrap holds
    (fun q member untouched => Or.inl (carry q member untouched)) (fun member => Or.inl (needed member)) sourceValid

theorem ordinary (row : Demand.Row) (instruction : Instr) (values next : Nat → Term)
    (environment : Environment) (frame : Addr) (state : Arm64.State)
    (frameBase : state.x 6 = frame) (nowrap : frame.toNat+25904 ≤ 2^64)
    (holds : Represents (before row) values environment frame state)
    (copies : ∀ load rt offset, instruction = .memory load .x rt 6 (.offset offset) →
      ∀ physical : rt.toNat < 31, ∀ aligned : offset.toNat%8 = 0, ∀ bounded : offset.toNat/8 < 3238,
      let destination := if load then rt.toNat else 100000+offset.toNat
      let input := if load then 100000+offset.toNat else rt.toNat
      (∀ q ∈ row.out, q ≠ destination → q ∈ row.live) ∧ (destination ∈ row.out → input ∈ row.live))
    (pureRule : ∀ summary, SPromote.Static.effects instruction = some summary → PureForms.check instruction = true →
      ∀ result, Symbolic.executeScalar instruction values = some result →
      Represents (· ∈ row.out) result environment frame (Arm64.exec instruction state))
    (pureForm : PureForms.check instruction = true)
    (checked : Symbolic.ordinary instruction values = some next) :
    Represents (· ∈ row.out) next environment frame (Arm64.exec instruction state) := by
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
      have requirements := copies load rt offset rfl eligible.2.2 eligible.1 slot.isLt
      cases load with
      | false =>
        cases checked
        have result := copy row values environment frame state (.store destination slot) frameBase nowrap holds
          (by change ∀ q ∈ row.out, q ≠ 100000+8*slot.val → q ∈ row.live; rw [numeric]; exact requirements.1)
          (by change 100000+8*slot.val ∈ row.out → rt.toNat ∈ row.live; rw [numeric]; exact requirements.2)
          (by change valid rt.toNat = true; simp [valid,SPromote.WordView.valid,eligible.2.2])
        change Represents (· ∈ row.out) (Symbolic.update values (100000+8*slot.val) (values rt.toNat)) environment frame
          (Arm64.exec (.memory false .x (Recipe.reg destination) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) state) at result
        rw [registerEq,offsetEq,numeric] at result
        exact result
      | true =>
        cases checked
        have result := copy row values environment frame state (.load destination slot) frameBase nowrap holds
          requirements.1
          (by change rt.toNat ∈ row.out → 100000+8*slot.val ∈ row.live; rw [numeric]; exact requirements.2)
          (by change valid (100000+8*slot.val) = true; simp [valid,SPromote.WordView.valid,slot.isLt])
        change Represents (· ∈ row.out) (Symbolic.update values rt.toNat (values (100000+8*slot.val))) environment frame
          (Arm64.exec (.memory true .x (Recipe.reg destination) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) state) at result
        rw [registerEq,offsetEq,numeric] at result
        exact result
    · contradiction
  · have supported : SPromote.PureSound.supported instruction = true := by
      unfold Symbolic.executeScalar at checked
      cases instruction <;> simp only [Scalar.compile] at checked <;> first | contradiction | rfl
    cases effect : SPromote.Static.effects instruction with
    | none => cases instruction <;> simp [SPromote.PureSound.supported,SPromote.Static.effects] at supported effect
    | some summary => exact pureRule summary effect pureForm next checked

#print axioms copy
#print axioms ordinary
end SClean.CopyRows
