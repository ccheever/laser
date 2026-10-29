import STune.Split.Memory.ControlData
import SClean.PoolValues

/-!
[inferred] The pool ADR produces the same real data pointer on both sides;
the symbolic base atom receives the actual common image base.
-- @ref LLP 0002.003#34-producers — interpret pool pointers independently of relocated code addresses.
-/
namespace STune.Split.Memory.ADR
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions SClean.Interpretation
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem link_frame (state : Arm64.State) (destination : Fin 31) (offset : Addr) (ordinary : destination.val ≠ 30) :
    (Arm64.exec (.adr false (Recipe.reg destination) offset) state).x 30 = state.x 30 :=
  SPromote.AdrBoundary.register_frame state destination 30 offset (by intro same; exact ordinary (congrArg Fin.val same.symm))

theorem semantic (run : Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : Machine run index source target) (values result : Symbolic.Pair) (rd dest : Reg) (offset : Addr)
    (sourceShape : Certificate.source index = .adr false rd offset)
    (targetShape : Certificate.selected index = some (.adr false dest (Certificate.displacement index offset)))
    (sourceForm : Metadata.sourceForm (.adr false rd offset) = true)
    (targetForm : Metadata.targetForm (.adr false dest (Certificate.displacement index offset)) = true)
    (checked : Symbolic.step index values = some result)
    (meaning : Boundary.Meaning run.a.frames run.a.imageBase values source.machine target.machine) :
    Bytes.Related run.a (Word.exec (Certificate.source index) source) (nextState (Certificate.selected index) target) ∧
    Links.Related run (Word.exec (Certificate.source index) source) (nextState (Certificate.selected index) target) ∧
    Boundary.Meaning run.a.frames run.a.imageBase result
      (Arm64.exec (Certificate.source index) source.machine) (nextMachine (Certificate.selected index) target.machine) := by
  change (decide (rd.toNat < 31 ∧ rd.toNat ≠ 30) && _) = true at sourceForm
  change (decide (dest.toNat < 31 ∧ dest.toNat ≠ 30) && _) = true at targetForm
  simp only [Bool.and_eq_true,decide_eq_true_eq] at sourceForm targetForm
  let left : Fin 31 := ⟨rd.toNat,sourceForm.1.1⟩
  let right : Fin 31 := ⟨dest.toNat,targetForm.1.1⟩
  have rdEq : rd = Recipe.reg left := SPromote.PrivateForm.register rd sourceForm.1.1
  have destEq : dest = Recipe.reg right := SPromote.PrivateForm.register dest targetForm.1.1
  unfold Symbolic.step at checked
  rw [sourceShape,targetShape] at checked
  dsimp only at checked
  split at checked
  · contradiction
  · rename_i lower
    have pool : 24108 ≤ (BitVec.ofNat 64 (4*index)+offset).toNat := by omega
    have resultEq := (Option.some.inj checked).symm
    rw [sourceShape,targetShape,resultEq]
    obtain ⟨environment,base,sourceMeaning,targetMeaning⟩ := meaning
    let term := Symbolic.norm (.add .x64 false false) (SClean.Symbolic.atom 3 0 0)
      (.literal (BitVec.ofNat 64 (BitVec.ofNat 64 (4*index)+offset).toNat))
    have value : term.eval environment = source.machine.pc+offset := by
      simp only [term,Symbolic.norm,Term.normalize_eval,apply_eval,Term.eval,SClean.Symbolic.atom,SClean.PoolValues.add,
        base,pair.sourcePC,BitVec.ofNat_toNat,BitVec.setWidth_eq]
      bv_omega
    have equal : source.machine.pc+offset = target.machine.pc+Certificate.displacement index offset := by
      rw [pair.sourcePC,pair.targetPC,Sound.relative]
      simp only [Certificate.bytePoint,show ¬(BitVec.ofNat 64 (4*index)+offset).toNat < 24108 by omega,↓reduceIte]
      have round : BitVec.ofNat 64 (BitVec.ofNat 64 (4*index)+offset).toNat = BitVec.ofNat 64 (4*index)+offset := by rw [BitVec.ofNat_toNat,BitVec.setWidth_eq]
      rw [round]
      bv_omega
    have targetValue := value.trans equal
    have bytes := Frames.bytes run source target (.adr false rd offset) (some (.adr false dest (Certificate.displacement index offset)))
      pair.bytes rfl (by
        intro candidate member
        have same : candidate = .adr false dest (Certificate.displacement index offset) := by simpa using member
        rw [same]
        rfl)
    refine ⟨bytes,?_,?_⟩
    · rw [rdEq,destEq]
      exact Links.no_stores run source target _ _ pair.links
        (link_frame source.machine left offset sourceForm.1.2)
        (link_frame target.machine right _ targetForm.1.2) rfl rfl
    · change Boundary.Meaning run.a.frames run.a.imageBase
        ⟨SClean.Symbolic.update values.source rd.toNat term,SClean.Symbolic.update values.target dest.toNat term⟩ _ _
      rw [rdEq,destEq]
      refine ⟨environment,base,?_,?_⟩
      · simpa only [Recipe.reg_toNat,nextMachine] using SClean.AssignmentInterpretation.adr ScalarMeaning.Data values.source environment run.a.frames source.machine left offset term sourceMeaning value
      · simpa only [Recipe.reg_toNat,nextMachine] using SClean.AssignmentInterpretation.adr ScalarMeaning.Data values.target environment run.a.frames target.machine right _ term targetMeaning targetValue

end STune.Split.Memory.ADR
