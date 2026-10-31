import SDscan.Split.HelperIdent.PrivateStores

/-! [inferred] Distinct aligned private words retain both payload and
initialization through local call machinery, including stale private heaps.
-- @ref LLP 0002.003#34-producers — prove each protected private home separately.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def slotKeeps (slot : Nat) : Instr → Bool
  | .memory false .x _ rn (.offset off) => decide (rn = 6 ∧ off.toNat%8 = 0 ∧ off.toNat+8 ≤ 25904 ∧ off.toNat ≠ slot)
  | .memory false .. | .pair false .. => false
  | _ => true

 theorem slot_one (frame : Addr) (slot : Nat) (aligned : slot%8 = 0) (bounded : slot+8 ≤ 25904)
    (s : FragmentV1Machine.State) (base : s.machine.x 6 = frame) (nowrap : frame.toNat+25904 ≤ 2^64)
    (i : Instr) (checked : slotKeeps slot i = true) :
    ∀ byte, byte < 8 →
      (Word.exec i s).machine.mem (frame+BitVec.ofNat 64 slot+BitVec.ofNat 64 byte) =
        s.machine.mem (frame+BitVec.ofNat 64 slot+BitVec.ofNat 64 byte) ∧
      (Word.exec i s).initialized (frame+BitVec.ofNat 64 slot+BitVec.ofNat 64 byte) =
        s.initialized (frame+BitVec.ofNat 64 slot+BitVec.ofNat 64 byte) := by
  intro byte bound
  apply SPromote.MemoryFrame.exec_frame (fun address => address = frame+BitVec.ofNat 64 slot+BitVec.ofNat 64 byte) i s ?_ _ rfl
  intro address equal target bytes member j jb
  subst address
  cases i <;> simp only [Arm64.Conformance.stores,List.not_mem_nil] at member <;> try contradiction
  case memory load size rt rn mode =>
    cases load with
    | true => simp [Arm64.Conformance.stores] at member
    | false =>
      cases size <;> cases mode <;> simp only [slotKeeps] at checked <;> try contradiction
      rename_i offset
      obtain ⟨rfl,oa,ob,different⟩ := of_decide_eq_true checked
      have found := List.mem_singleton.mp member
      cases found
      let left : Fin 3238 := ⟨slot/8,by omega⟩
      let right : Fin 3238 := ⟨offset.toNat/8,by omega⟩
      have l : 8*left.val = slot := by dsimp [left]; omega
      have r : 8*right.val = offset.toNat := by dsimp [right]; omega
      have ne : left ≠ right := by intro same; exact different (by rw [←l,←r,same])
      have disjoint := SPromote.PrivateMemory.slot_bytes_disjoint frame 3238 nowrap left right ne byte j bound jb
      rw [l,r] at disjoint
      change frame+BitVec.ofNat 64 slot+BitVec.ofNat 64 byte ≠ s.machine.x 6+offset+BitVec.ofNat 64 j
      rw [base]
      simpa only [BitVec.ofNat_add,BitVec.ofNat_toNat,BitVec.setWidth_eq,BitVec.add_assoc] using disjoint
  case pair load width rt rt2 rn mode =>
    cases load with
    | true => simp [Arm64.Conformance.stores] at member
    | false => contradiction

 theorem slot_code (frame : Addr) (slot : Nat) (aligned : slot%8 = 0) (bounded : slot+8 ≤ 25904)
    (code : List Instr) (s : FragmentV1Machine.State) (base : s.machine.x 6 = frame)
    (nowrap : frame.toNat+25904 ≤ 2^64) (checked : code.all (slotKeeps slot) = true)
    (reserved : ∀ i ∈ code, ReservedInstruction i) :
    ∀ byte, byte < 8 →
      (Word.execute code s).machine.mem (frame+BitVec.ofNat 64 slot+BitVec.ofNat 64 byte) =
        s.machine.mem (frame+BitVec.ofNat 64 slot+BitVec.ofNat 64 byte) ∧
      (Word.execute code s).initialized (frame+BitVec.ofNat 64 slot+BitVec.ofNat 64 byte) =
        s.initialized (frame+BitVec.ofNat 64 slot+BitVec.ofNat 64 byte) := by
  induction code generalizing s with
  | nil => intro _ _; exact ⟨rfl,rfl⟩
  | cons i rest ih =>
    simp only [List.all_cons,Bool.and_eq_true] at checked
    have first := slot_one frame slot aligned bounded s base nowrap i checked.1
    have fields := reserved i (List.mem_cons_self) s.machine
    have tail := ih (Word.exec i s) (fields.2.1.trans base) checked.2
      (fun j member => reserved j (List.mem_cons_of_mem _ member))
    intro byte bound
    exact ⟨(tail byte bound).1.trans (first byte bound).1,(tail byte bound).2.trans (first byte bound).2⟩

 theorem slot_read (frame : Addr) (slot : Nat) (aligned : slot%8 = 0) (bounded : slot+8 ≤ 25904)
    (code : List Instr) (s : FragmentV1Machine.State) (base : s.machine.x 6 = frame)
    (nowrap : frame.toNat+25904 ≤ 2^64) (checked : code.all (slotKeeps slot) = true)
    (reserved : ∀ i ∈ code, ReservedInstruction i) :
    (Word.execute code s).machine.mem.readLE (frame+BitVec.ofNat 64 slot) 8 =
      s.machine.mem.readLE (frame+BitVec.ofNat 64 slot) 8 := by
  apply Lower.readLE_congr
  intro byte bound
  exact (slot_code frame slot aligned bounded code s base nowrap checked reserved byte bound).1

#print axioms slot_read
end SDscan.Split.HelperIdent
