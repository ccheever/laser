import SDscan.Split.InlineIdent.Scalar.FrameMemory
import SDscan.Split.InlineIdent.Scalar.PrivateWords

/-! [inferred] Scalar call paths preserve every private word they do not store.
-- @ref LLP 0002.003#34-producers — discharge spill retention from actual store offsets.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def scalarWordCheck (home : Nat) (instruction : Instr) : Bool :=
  scalarPrivateCheck instruction && match instruction with
    | .memory false .x _ _ (.offset offset) =>
        decide (offset.toNat%8 = 0 ∧ home%8 = 0 ∧ home+8 ≤ 25904 ∧ offset.toNat ≠ home)
    | _ => true

theorem scalar_store_memory (rt : Reg) (offset : Addr) (s : Arm64.State) :
    (Arm64.exec (.memory false .x rt 6 (.offset offset)) s).mem =
      s.mem.writeLE (s.x 6+offset) 8 (s.readX rt) := by
  have read6 : s.readX (6#5) true = s.x 6 := rfl
  change (Arm64.execMemory s false .x rt 6 (.offset offset)).mem = _
  simp [Arm64.execMemory,Arm64.address,Arm64.writeback,
    Arm64.Size.bytes,read6]

theorem scalar_word_step (home : Nat) (instruction : Instr) (s : Arm64.State)
    (checked : scalarWordCheck home instruction = true) (base : Addr)
    (baseEq : s.x 6 = base) (nowrap : base.toNat+25904 ≤ 2^64) :
    (Arm64.exec instruction s).mem.readLE (base+BitVec.ofNat 64 home) 8 =
      s.mem.readLE (base+BitVec.ofNat 64 home) 8 := by
  by_cases free : SShape.Split.Control.nonStoring instruction = true
  · have stores := SShape.Split.Control.nonStoring_stores instruction free s
    have memoryEq : (Arm64.exec instruction s).mem = s.mem := by
      funext address
      apply Arm64.Conformance.exec_frame
      intro address bytes member
      rw [stores] at member
      contradiction
    rw [memoryEq]
  · have parts := Bool.and_eq_true_iff.mp checked
    have privateParts := Bool.and_eq_true_iff.mp parts.1
    have privatePair := Bool.and_eq_true_iff.mp privateParts.1
    have store := privatePair.1
    have frameBase := privatePair.2
    have protectedWord := parts.2
    cases instruction with
    | memory load size rt rn mode =>
      cases load with
      | true => simp [SShape.Split.Control.nonStoring] at free
      | false =>
        cases size with
        | x =>
          cases mode with
          | offset offset =>
            have baseValue : rn = 6 := BitVec.eq_of_toNat_eq (of_decide_eq_true frameBase)
            subst rn
            have writeBound : offset.toNat+8 ≤ 25904 := of_decide_eq_true store
            have info : offset.toNat%8 = 0 ∧ home%8 = 0 ∧ home+8 ≤ 25904 ∧ offset.toNat ≠ home :=
              of_decide_eq_true protectedWord
            have small : home < 2^64 := by omega
            have encoded : (BitVec.ofNat 64 home).toNat = home := by
              rw [BitVec.toNat_ofNat,Nat.mod_eq_of_lt small]
            rw [scalar_store_memory]
            rw [baseEq,private_read_write s.mem base offset (BitVec.ofNat 64 home) _ nowrap info.1
              (by rw [encoded]; exact info.2.1) writeBound (by rw [encoded]; exact info.2.2.1)]
            have different : offset ≠ BitVec.ofNat 64 home := by
              intro equal
              have number := congrArg BitVec.toNat equal
              rw [encoded] at number
              exact info.2.2.2 number
            rw [if_neg different]
          | _ => simp [scalarPrivateStore] at store
        | _ => simp [scalarPrivateStore] at store
    | pair load width rt rt2 rn mode =>
      cases load with
      | false => simp [scalarPrivateStore] at store
      | true => simp [SShape.Split.Control.nonStoring] at free
    | _ => simp [SShape.Split.Control.nonStoring] at free

theorem scalar_word_frame (home : Nat) (code : List Instr) (s : Arm64.State)
    (checked : ∀ instruction ∈ code, scalarWordCheck home instruction = true)
    (base : Addr) (baseEq : s.x 6 = base) (nowrap : base.toNat+25904 ≤ 2^64) :
    (Lower.execList code s).mem.readLE (base+BitVec.ofNat 64 home) 8 =
      s.mem.readLE (base+BitVec.ofNat 64 home) 8 := by
  induction code generalizing s with
  | nil => rfl
  | cons instruction rest ih =>
    have current := checked instruction (List.mem_cons_self ..)
    have privateCheck : scalarPrivateCheck instruction = true := (Bool.and_eq_true_iff.mp current).1
    have definitions : scalarFrameCheck ((List.range 31).filter (· != 6)) instruction = true :=
      (Bool.and_eq_true_iff.mp privateCheck).2
    have nextBase : (Arm64.exec instruction s).x 6 = base :=
      (scalar_frame_step _ instruction definitions s 6 (by decide +kernel)).trans baseEq
    rw [Lower.execList_cons,ih (Arm64.exec instruction s)
      (fun next member => checked next (List.mem_cons_of_mem instruction member)) nextBase]
    exact scalar_word_step home instruction s current base baseEq nowrap

#print axioms scalar_word_frame
end SDscan.Split.InlineIdent
