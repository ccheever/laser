import SDscan.Split.Quote.FramePointer.Check1

/-! [observed] Interpret the kernel-checked pointer-table cells and small
home-layout facts. No execution invariant is asserted by these getters.
-- @ref LLP 0002.003#34-producers — expose only validated edges and physical memory forms.
-/
namespace SDscan.Split.Quote.FramePointer
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

theorem checked (chunk : Fin 69) : checkChunk chunk.val = true := by
  by_cases first : chunk.val < 35
  · exact checked_first ⟨chunk.val,first⟩
  · simpa only [Nat.add_sub_of_le (by omega : 35 ≤ chunk.val)] using checked_last ⟨chunk.val-35,by have := chunk.isLt; omega⟩

theorem point_checked (i : Nat) (bound : i < 4359) :
    (∀ j ∈ Dead.next i, setupEdge i j = true ∧ reg16Edge i j = true) ∧ storeCheck i = true ∧ callbackCheck i = true := by
  have chunks := checked ⟨i/64,by omega⟩
  have offsetBound : i%64 < min 64 (4359-64*(i/64)) := by omega
  have cell := List.all_eq_true.mp chunks (i%64) (List.mem_range.mpr offsetBound)
  have restore : 64*(i/64)+i%64 = i := by omega
  simp only [restore,pointCheck,Bool.and_eq_true] at cell
  exact ⟨fun j member => Bool.and_eq_true_iff.mp (List.all_eq_true.mp cell.1.1 j member),cell.1.2,cell.2⟩

theorem homes_metadata : homes.all (fun h => decide (h.offset%8 = 0 ∧ h.offset+8 ≤ 25904 ∧
    h.target < 65536 ∧ h.store < 4359)) = true := by decide +kernel
theorem home_bounds (h : Home) (member : h ∈ homes) :
    h.offset%8 = 0 ∧ h.offset+8 ≤ 25904 ∧ h.target < 65536 ∧ h.store < 4359 :=
  of_decide_eq_true (List.all_eq_true.mp homes_metadata h member)

theorem homes_unique_checked : homes.all (fun h => homes.all (fun other => decide (h.offset = other.offset → h = other))) = true := by decide +kernel
theorem home_unique (h other : Home) (member : h ∈ homes) (otherMember : other ∈ homes) (equal : h.offset = other.offset) : h = other :=
  of_decide_eq_true (List.all_eq_true.mp (List.all_eq_true.mp homes_unique_checked h member) other otherMember) equal

theorem protected_bounds : ∀ offset ∈ protectedSlots, offset%8 = 0 ∧ offset+8 ≤ 25904 := by decide +kernel
theorem setup_initial : setup 0 = none := by decide +kernel
theorem frame16_initial : frame16 0 = none := by decide +kernel

theorem find_home_sound (offset : Nat) (h : Home) (found : findHome offset = some h) : h ∈ homes ∧ h.offset = offset := by
  have literal : homes.find? (fun value => value.offset == offset) = some h := found
  have predicate : (h.offset == offset) = true := List.find?_some (p := fun value : Home => value.offset == offset) literal
  exact ⟨List.mem_of_find?_eq_some literal,beq_iff_eq.mp predicate⟩

theorem no_home (offset : Nat) (found : findHome offset = none) : offset ∉ slots := by
  intro member
  obtain ⟨h,inHomes,equal⟩ := List.mem_map.mp member
  have absent := List.find?_eq_none.mp found h inHomes
  have present : (h.offset == offset) = true := beq_iff_eq.mpr equal
  exact absent present

theorem load16_form (instruction : Instr) (target : Addr) (checked : load16 instruction target = true) :
    ∃ h ∈ homes, instruction = .memory true .x 16 6 (.offset (BitVec.ofNat 64 h.offset)) ∧ target = BitVec.ofNat 64 h.target := by
  cases instruction <;> simp only [load16] at checked <;> try contradiction
  case memory load size rt base mode =>
    cases load <;> cases size <;> cases mode <;> simp only [load16] at checked <;> try contradiction
    rename_i off
    obtain ⟨registers,value⟩ := Bool.and_eq_true_iff.mp checked
    obtain ⟨rtEqual,baseEqual⟩ := Bool.and_eq_true_iff.mp registers
    have rtEq : rt = 16 := beq_iff_eq.mp rtEqual
    have baseEq : base = 6 := beq_iff_eq.mp baseEqual
    subst rt; subst base
    cases found : findHome off.toNat with
    | none => simp [found] at value
    | some h =>
      have details := find_home_sound off.toNat h found
      have targetEq : BitVec.ofNat 64 h.target = target := beq_iff_eq.mp (by simpa only [found] using value)
      have offsetEq : BitVec.ofNat 64 h.offset = off := by rw [details.2,BitVec.ofNat_toNat,BitVec.setWidth_eq]
      exact ⟨h,details.1,by rw [offsetEq],targetEq.symm⟩

theorem callback_form (i : Nat) (yes : callback i = true) : ∃ load size rt off start,
    Dead.code i = .memory load size rt 16 (.offset off) ∧ frame16 i = some start := by
  unfold callback at yes
  generalize actual : Dead.code i = instruction at yes ⊢
  cases instruction <;> (try simp only at yes) <;> try contradiction
  case memory load size rt base mode =>
    cases mode <;> (try simp only at yes) <;> try contradiction
    rename_i off
    obtain ⟨baseEq,known⟩ := Bool.and_eq_true_iff.mp yes
    have baseEq : base = 16 := beq_iff_eq.mp baseEq
    subst base
    cases found : frame16 i with
    | none => simp [found] at known
    | some start => exact ⟨load,size,rt,off,start,rfl,rfl⟩

#print axioms point_checked
end SDscan.Split.Quote.FramePointer
