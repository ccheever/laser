import SDscan.Split.InlineIdent.Replay.MemoryFrame
import SDscan.Split.InlineIdent.Scalar.FrameMemory

/-! [inferred] Exact candidate-home stores preserve every retained byte.
-- @ref LLP 0002.003#34-producers — frame scalar spill instructions through their checked actual offsets.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def replayPrivateStoreCheck (homes : List Nat) : Instr → Bool
  | .memory false .x _ rn (.offset offset) => decide (rn.toNat = 6) && homes.contains offset.toNat
  | .memory false .. | .pair false .. => false
  | _ => true

theorem replay_private_store_outside (homes : List Nat) (instruction : Instr) (s : Arm64.State)
    (checked : replayPrivateStoreCheck homes instruction = true) (base : Addr) (baseEq : s.x 6 = base)
    (address : Addr) (outside : SPromote.PrivateMemory.Outside base homes address) :
    ∀ start bytes, (start,bytes) ∈ Arm64.Conformance.stores instruction s →
      ∀ byte, byte < bytes → address ≠ start+BitVec.ofNat 64 byte := by
  by_cases free : SShape.Split.Control.nonStoring instruction = true
  · intro start width member
    rw [SShape.Split.Control.nonStoring_stores instruction free s] at member
    contradiction
  · cases instruction with
    | memory load size rt rn mode =>
      cases load <;> try simp [SShape.Split.Control.nonStoring] at free
      cases size <;> cases mode <;> simp only [replayPrivateStoreCheck, Bool.false_eq_true] at checked <;> try contradiction
      rename_i offset
      obtain ⟨register,member⟩ := Bool.and_eq_true_iff.mp checked
      have registerEq : rn = (6 : Reg) := by
        apply BitVec.eq_of_toNat_eq
        change rn.toNat = 6
        exact of_decide_eq_true register
      subst rn
      have home : offset.toNat ∈ homes := List.contains_iff_mem.mp member
      intro start width actual byte bound
      have read6 : s.readX (6 : Reg) true = s.x 6 := by rfl
      have exactStore : (start,width) = (s.x 6+offset,8) := by
        simpa only [Arm64.Conformance.stores,Arm64.address,Arm64.Size.bytes,
          read6,List.mem_singleton] using actual
      obtain ⟨rfl,rfl⟩ := Prod.mk.inj exactStore
      have unequal := outside offset.toNat home byte bound
      rw [baseEq]
      simpa only [BitVec.ofNat_add,BitVec.ofNat_toNat,BitVec.setWidth_eq,BitVec.add_assoc] using unequal
    | pair load width rt rt2 rn mode => cases load <;> simp [replayPrivateStoreCheck,SShape.Split.Control.nonStoring] at checked free
    | _ => exact False.elim (free rfl)

theorem replay_private_path_frame (homes : List Nat) (code : List Instr) (s : FragmentV1Machine.State)
    (base : Addr) (baseEq : s.machine.x 6 = base)
    (checked : ∀ instruction ∈ code, replayPrivateStoreCheck homes instruction = true)
    (reserved : ∀ instruction ∈ code, scalarPrivateCheck instruction = true) :
    ∀ address, SPromote.PrivateMemory.Outside base homes address →
      (Word.execute code s).machine.mem address = s.machine.mem address ∧
      (Word.execute code s).initialized address = s.initialized address := by
  induction code generalizing s with
  | nil => intros; exact ⟨rfl,rfl⟩
  | cons instruction rest ih =>
    have check := checked instruction (List.mem_cons_self ..)
    have frame := SPromote.MemoryFrame.exec_frame (SPromote.PrivateMemory.Outside base homes) instruction s
      (fun address outside => replay_private_store_outside homes instruction s.machine check base baseEq address outside)
    have privateFacts := reserved instruction (List.mem_cons_self ..)
    have gpCheck := (Bool.and_eq_true_iff.mp privateFacts).2
    have nextBase : (Word.exec instruction s).machine.x 6 = base :=
      (scalar_frame_step _ instruction gpCheck s.machine 6 (by decide +kernel)).trans baseEq
    have tail := ih (Word.exec instruction s) nextBase
      (fun next member => checked next (List.mem_cons_of_mem instruction member))
      (fun next member => reserved next (List.mem_cons_of_mem instruction member))
    intro address outside
    exact ⟨(tail address outside).1.trans (frame address outside).1,
      (tail address outside).2.trans (frame address outside).2⟩

#print axioms replay_private_path_frame
end SDscan.Split.InlineIdent
