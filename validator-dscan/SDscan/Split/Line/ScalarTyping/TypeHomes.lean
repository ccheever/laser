/- [observed] Local adaptation of the source-only descriptor monitor in the concurrent sc-dscan-helper worktree, 2026-10-31. Checked here independently; no other SDscan row module is imported. -/
import SDscan.Split.Line.ScalarTyping.TypeFacts
import SDscan.Split.Line.ScalarTyping.WriteScope

/-! [inferred] Constant descriptor and return homes survive every actual
store. Direct stores use the checked incoming type; indirect stores inherit
the compiler's frame-exclusion or named borrowed-cell provenance.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — prove private-home contents, rather than assume them from safe completion.
-/
namespace SDscan.Split.Line.ScalarTyping.Typing
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem slot_types : ∀ cell ∈ proposal.slots, slotType cell.1 = cell.2 := by
  have checked : proposal.slots.all (fun cell => slotType cell.1 == cell.2) = true := by decide +kernel
  intro cell member
  exact of_decide_eq_true (List.all_eq_true.mp checked cell member)

theorem borrowed_bounds : ∀ offset ∈ SPromote.Context.proposal.taken,
    offset%8 = 0 ∧ offset+8 ≤ 25904 := by decide +kernel

theorem classified_outside (env : Environment) (nowrap : env.input.frames.toNat+25904 ≤ 2^64)
    (cell : Nat × Nat) (member : cell ∈ proposal.slots) (i : Nat) (ib : i < 8)
    (event : Lower.Access) (scope : FrameScope.Classified env.input.frames event)
    (j : Nat) (jb : j < event.bytes) :
    env.input.frames+BitVec.ofNat 64 cell.1+BitVec.ofNat 64 i ≠ event.addr+BitVec.ofNat 64 j := by
  have facts := (metadata.2.1 cell member).1
  rcases scope with outside | borrowed
  · intro equal
    have numeric := SPromote.PrivateMemory.byte_toNat env.input.frames (cell.1+i) 25904 nowrap (by omega)
    have same : env.input.frames+BitVec.ofNat 64 cell.1+BitVec.ofNat 64 i =
        env.input.frames+BitVec.ofNat 64 (cell.1+i) := by rw [BitVec.ofNat_add,BitVec.add_assoc]
    rw [←same,equal] at numeric
    exact outside j jb (by rw [numeric]; omega)
  · obtain ⟨width,offset,offsetMember,address⟩ := borrowed
    rw [width] at jb
    have other := borrowed_bounds offset offsetMember
    let left : Fin 3238 := ⟨cell.1/8,by omega⟩
    let right : Fin 3238 := ⟨offset/8,by omega⟩
    have cellEq : 8*left.val = cell.1 := by dsimp [left]; omega
    have offsetEq : 8*right.val = offset := by dsimp [right]; omega
    have different : left ≠ right := by
      intro equal
      have same : cell.1 = offset := by rw [←cellEq,←offsetEq,equal]
      exact facts.2.2 (same ▸ offsetMember)
    rw [address,←cellEq,←offsetEq]
    simpa only [BitVec.ofNat_add,BitVec.add_assoc] using
      SPromote.PrivateMemory.slot_bytes_disjoint env.input.frames 3238 nowrap left right different i j ib jb

theorem homes_unchanged (env : Environment) (source target : FragmentV1Machine.State)
    (homes : Homes env source)
    (equal : ∀ cell ∈ proposal.slots, ∀ byte, byte < 8 →
      target.machine.mem (env.input.frames+BitVec.ofNat 64 cell.1+BitVec.ofNat 64 byte) =
        source.machine.mem (env.input.frames+BitVec.ofNat 64 cell.1+BitVec.ofNat 64 byte) ∧
      target.initialized (env.input.frames+BitVec.ofNat 64 cell.1+BitVec.ofNat 64 byte) =
        source.initialized (env.input.frames+BitVec.ofNat 64 cell.1+BitVec.ofNat 64 byte)) :
    Homes env target := by
  intro cell member initialized
  have init := (equal cell member 0 (by decide)).2
  change target.initialized (env.input.frames+BitVec.ofNat 64 cell.1+0#64) = _ at init
  rw [BitVec.add_zero] at init
  have memory : target.machine.mem.readLE (env.input.frames+BitVec.ofNat 64 cell.1) 8 =
      source.machine.mem.readLE (env.input.frames+BitVec.ofNat 64 cell.1) 8 := by
    apply Lower.readLE_congr
    intro byte bound
    exact (equal cell member byte bound).1
  rw [memory]
  exact homes cell member (init ▸ initialized)

theorem homes_no_stores (env : Environment) (s : FragmentV1Machine.State) (homes : Homes env s)
    (i : Instr) (empty : Arm64.Conformance.stores i s.machine = []) : Homes env (Word.exec i s) := by
  apply homes_unchanged env s _ homes
  intro cell member byte bound
  exact SShape.Split.Values.no_store_frame i s empty _

theorem homes_indirect (env : Environment) (s : FragmentV1Machine.State) (homes : Homes env s)
    (nowrap : env.input.frames.toNat+25904 ≤ 2^64)
    (size : Arm64.Size) (rt rn : Reg) (mode : Address) (nonframe : rn ≠ 6)
    (scope : WriteScope.Primitive env.input.frames (.memory false size rt rn mode) s) :
    Homes env (Word.exec (.memory false size rt rn mode) s) := by
  simp only [WriteScope.Primitive,nonframe,↓reduceIte] at scope
  apply homes_unchanged env s _ homes
  intro cell member byte bound
  apply SPromote.MemoryFrame.exec_frame (fun address => address =
    env.input.frames+BitVec.ofNat 64 cell.1+BitVec.ofNat 64 byte) _ s ?_ _ rfl
  intro address same base bytes stores j jb
  subst address
  have found := List.mem_singleton.mp stores
  cases found
  exact classified_outside env nowrap cell member byte bound _
    (scope _ (List.mem_singleton_self _)) j jb

theorem homes_store (env : Environment) (s : FragmentV1Machine.State) (homes : Homes env s)
    (nowrap : env.input.frames.toNat+25904 ≤ 2^64) (base : s.machine.x 6 = env.input.frames)
    (r : Row) (registers : Registers env r s.machine) (valid : ∀ pair ∈ r.regs, pair.1 < 31)
    (rt : Reg) (offset : Addr) (form : memoryForm (.memory false .x rt 6 (.offset offset)) = true)
    (checked : storeCheck (.memory false .x rt 6 (.offset offset)) r = true) :
    Homes env (Word.exec (.memory false .x rt 6 (.offset offset)) s) := by
  have form : offset.toNat%8 = 0 ∧ offset.toNat+8 ≤ 25904 := by
    change decide (.x = Size.x ∧ offset.toNat%8 = 0 ∧ offset.toNat+8 ≤ 25904) = true at form
    exact (of_decide_eq_true form).2
  intro cell member initialized
  have cellInfo := (metadata.2.1 cell member).1
  have mem : (Word.exec (.memory false .x rt 6 (.offset offset)) s).machine.mem =
      s.machine.mem.writeLE (env.input.frames+offset) 8 (s.machine.readX rt) := by
    change (Arm64.exec (.memory false .x rt 6 (.offset offset)) s.machine).mem = _
    rw [Lower.exec_memory]
    simp [Arm64.execMemory,Arm64.address,Arm64.writeback,State.readX,base,Arm64.Size.bytes,
      BitVec.setWidth_setWidth_of_le]
  by_cases same : offset.toNat = cell.1
  · have addressEq : offset = BitVec.ofNat 64 cell.1 := by rw [←same,BitVec.ofNat_toNat,BitVec.setWidth_eq]
    rw [mem,addressEq,readLE_writeLE _ _ 8 _ (by decide)]
    have tagEq : slotType offset.toNat = cell.2 := by rw [same]; exact slot_types cell member
    change (slotType offset.toNat == 0 || regType r rt.toNat == slotType offset.toNat) = true at checked
    rcases Bool.or_eq_true_iff.mp checked with unknown | typed
    · have zero : cell.2 = 0 := by simpa only [beq_iff_eq,tagEq] using unknown
      rw [zero]; trivial
    · have typed : regType r rt.toNat = cell.2 := by simpa only [beq_iff_eq,tagEq] using typed
      rw [←typed]
      exact read_register env r s.machine registers valid rt
  · let a : Fin 3238 := ⟨offset.toNat/8,by omega⟩
    let b : Fin 3238 := ⟨cell.1/8,by omega⟩
    have aEq : 8*a.val = offset.toNat := by dsimp [a]; omega
    have bEq : 8*b.val = cell.1 := by dsimp [b]; omega
    have different : a ≠ b := by intro equal; exact same (by rw [←aEq,←bEq,equal])
    have offsetEq : offset = BitVec.ofNat 64 (8*a.val) := by rw [aEq,BitVec.ofNat_toNat,BitVec.setWidth_eq]
    have frame := fun byte bound => SPromote.PrivateMemory.slot_bytes_disjoint env.input.frames
      3238 nowrap b a different.symm byte 0 bound (by decide)
    have initEq : (Word.exec (.memory false .x rt 6 (.offset offset)) s).initialized
        (env.input.frames+BitVec.ofNat 64 cell.1) = s.initialized (env.input.frames+BitVec.ofNat 64 cell.1) := by
      apply exec_initialized_outside
      intro address bytes member j jb
      have found := List.mem_singleton.mp member
      cases found
      change env.input.frames+BitVec.ofNat 64 cell.1 ≠ s.machine.x 6+offset+BitVec.ofNat 64 j
      rw [base,offsetEq,←bEq]
      simpa only [BitVec.ofNat_add,BitVec.add_assoc,BitVec.add_zero] using
        SPromote.PrivateMemory.slot_bytes_disjoint env.input.frames 3238 nowrap b a different.symm 0 j (by decide) jb
    rw [mem,offsetEq,←bEq,SPromote.PrivateMemory.read_other_slot env.input.frames 3238 s.machine.mem nowrap a b different]
    rw [bEq]
    exact homes cell member (initEq ▸ initialized)

#print axioms homes_store
#print axioms homes_indirect
end SDscan.Split.Line.ScalarTyping.Typing
