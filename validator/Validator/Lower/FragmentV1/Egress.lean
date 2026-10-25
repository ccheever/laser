import Validator.Lower.FragmentV1.Ingress

/-!
[inferred] Host header saves/restores concern all ten registers, independent
of allocation or whether a function actually uses a particular register.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — restore actual entry x19 through x28 before external return.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
open FragmentV1Machine
namespace Recipe
set_option backward.isDefEq.respectTransparency false
attribute [-simp] Lower.exec_memory

def restoreSlots (slots : List RegisterSlot) : List Arm64.Instr :=
  slots.map fun (r, offset) => .memory true .x (reg r) (reg 6) (.offset (BitVec.ofNat 64 offset))

theorem restoreSlots_cons (slot : RegisterSlot) (tail : List RegisterSlot) :
    restoreSlots (slot :: tail) =
      .memory true .x (reg slot.1) (reg 6) (.offset (BitVec.ofNat 64 slot.2)) :: restoreSlots tail := rfl

theorem restoreSlots_other (slots : List RegisterSlot) (s : Arm64.State) (r : Fin 31)
    (hn : ∀ slot ∈ slots, r ≠ slot.1) :
    (Lower.execList (restoreSlots slots) s).x r = s.x r := by
  induction slots generalizing s with
  | nil => rfl
  | cons slot slots ih =>
    rw [restoreSlots_cons, Lower.execList_cons, ih _ (fun slot h => hn slot (by simp [h]))]
    simp [load_offset, write_reg_other, hn slot (by simp)]

theorem restoreSlots_mem (slots : List RegisterSlot) (s : Arm64.State) :
    (Lower.execList (restoreSlots slots) s).mem = s.mem := by
  induction slots generalizing s with
  | nil => rfl
  | cons slot slots ih =>
    rw [restoreSlots_cons, Lower.execList_cons, ih]
    simp [load_offset]

theorem restoreSlots_value (slots : List RegisterSlot) (s : Arm64.State) (base : Addr)
    (hb : s.x 6 = base) (hn : ∀ slot ∈ slots, slot.1 ≠ 6)
    (hd : slots.Pairwise (fun x y => x.1 ≠ y.1))
    (slot : RegisterSlot) (hslot : slot ∈ slots) :
    (Lower.execList (restoreSlots slots) s).x slot.1 =
      s.mem.readLE (base+BitVec.ofNat 64 slot.2) 8 := by
  induction slots generalizing s with
  | nil => simp at hslot
  | cons head tail ih =>
    have hp := List.pairwise_cons.mp hd
    rcases List.mem_cons.mp hslot with he | hm
    · subst slot
      rw [restoreSlots_cons, Lower.execList_cons,
        restoreSlots_other _ _ head.1 (fun slot hslot => hp.1 slot hslot)]
      simp [load_offset, hb, Arm64.Size.bytes]
    · rw [restoreSlots_cons, Lower.execList_cons]
      rw [ih _ (by simp [load_offset, write_reg_other, Ne.symm (hn head (by simp)), hb])
        (fun slot hs => hn slot (by simp [hs])) hp.2 hm]
      simp [load_offset]

def hostSlots : List RegisterSlot :=
  (List.finRange 10).map fun j => (⟨19+j.val, by omega⟩, 8*j.val)

def saveHost : List Arm64.Instr := saveSlots hostSlots

def restoreHost : List Arm64.Instr := restoreSlots hostSlots

theorem hostSlots_nonbase : ∀ slot ∈ hostSlots, slot.1 ≠ (6 : Fin 31) := by decide

theorem hostSlots_distinct : hostSlots.Pairwise (fun x y => x.1 ≠ y.1) := by decide

theorem hostSlots_disjoint (base : Addr) (hn : base.toNat+80 ≤ 2^64) :
    SlotsDisjoint base hostSlots := by
  apply List.pairwise_map.mpr
  apply (List.pairwise_lt_finRange 10).imp
  intro x y hxy i hi j hj he
  have hx := x.isLt
  have hy := y.isLt
  have hlt : x.val < y.val := hxy
  have hl : (base+BitVec.ofNat 64 (8*x.val)+BitVec.ofNat 64 i).toNat =
      base.toNat+(8*x.val+i) := by
    rw [BitVec.add_assoc, ← BitVec.ofNat_add, Lower.add_toNat base _ (by omega)]
  have hr : (base+BitVec.ofNat 64 (8*y.val)+BitVec.ofNat 64 j).toNat =
      base.toNat+(8*y.val+j) := by
    rw [BitVec.add_assoc, ← BitVec.ofNat_add, Lower.add_toNat base _ (by omega)]
  have h := congrArg BitVec.toNat he
  change (base+BitVec.ofNat 64 (8*x.val)+BitVec.ofNat 64 i).toNat =
    (base+BitVec.ofNat 64 (8*y.val)+BitVec.ofNat 64 j).toNat at h
  rw [hl, hr] at h
  omega

theorem saveHost_value (s : Arm64.State) (j : Fin 10) (hn : (s.x 6).toNat+80 ≤ 2^64) :
    (Lower.execList saveHost s).mem.readLE (s.x 6+BitVec.ofNat 64 (8*j.val)) 8 =
      s.x ⟨19+j.val, by omega⟩ := by
  apply saveSlots_value hostSlots s _ rfl (hostSlots_disjoint _ hn) (⟨19+j.val, by omega⟩, 8*j.val)
  exact List.mem_map.mpr ⟨j, List.mem_finRange j, rfl⟩

theorem restoreHost_value (s : Arm64.State) (j : Fin 10) :
    (Lower.execList restoreHost s).x ⟨19+j.val, by omega⟩ =
      s.mem.readLE (s.x 6+BitVec.ofNat 64 (8*j.val)) 8 := by
  apply restoreSlots_value hostSlots s _ rfl hostSlots_nonbase hostSlots_distinct
    (⟨19+j.val, by omega⟩, 8*j.val)
  exact List.mem_map.mpr ⟨j, List.mem_finRange j, rfl⟩

theorem encoded_restoreHost (s : FragmentV1Machine.State)
    (hd : Word.Decodes restoreHost s)
    (hhost : ∀ j : Fin 10, s.machine.mem.readLE (s.machine.x 6+BitVec.ofNat 64 (8*j.val)) 8 =
      s.entry.machine.x ⟨19+j.val, by omega⟩) :
    ∃ t, FragmentV1Machine.run 10 s = some t ∧
      (∀ j : Fin 10, t.machine.x ⟨19+j.val, by omega⟩ = s.entry.machine.x ⟨19+j.val, by omega⟩) ∧
      t.machine.mem = s.machine.mem ∧ t.machine.x 6 = s.machine.x 6 := by
  refine ⟨Word.execute restoreHost s, ?_, ?_, ?_, ?_⟩
  · have hl : restoreHost.length = 10 := by simp [restoreHost, restoreSlots, hostSlots]
    simpa [hl] using Word.run_of_decodes restoreHost s hd
  · intro j
    rw [Word.execute_machine, restoreHost_value]
    exact hhost j
  · rw [Word.execute_machine]
    exact restoreSlots_mem hostSlots s.machine
  · rw [Word.execute_machine]
    exact restoreSlots_other hostSlots s.machine 6
      (fun slot hs => Ne.symm (hostSlots_nonbase slot hs))

#print axioms saveHost_value
#print axioms restoreHost_value
#print axioms encoded_restoreHost
end Recipe
end Validator.Lower.FragmentV1
