import Validator.Lower.FragmentV1.Simulation.Expressions.HomeCode

/-!
[inferred] Architectural and access frames for the exact compact load recipe.
Loads read one canonical initialized slot, even when its address is materialized.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive load safety from the private frame footprint.
-/
namespace Validator.Lower.FragmentV1.Simulation.Expressions
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option backward.isDefEq.respectTransparency false
attribute [-simp] Lower.exec_memory

theorem compactLoad_noStores (size : Arm64.Size) (rt base : Fin 31) (off : Nat) :
    ∀ i ∈ compactMemoryAt true size rt base off, ∀ state, Arm64.Conformance.stores i state = [] := by
  unfold compactMemoryAt compactAddress
  split
  · intro i hi state
    have he : i = .memory true size (reg rt) (reg base) (.offset (BitVec.ofNat 64 off)) :=
      List.mem_singleton.mp hi
    subst i
    rfl
  · intro i hi state
    rcases List.mem_append.mp hi with hi | hi
    · rcases List.mem_append.mp hi with hi | hi
      · exact compact_noStores _ _ i hi state
      · have he := List.mem_singleton.mp hi; subst i; rfl
    · have he := List.mem_singleton.mp hi; subst i; rfl

theorem compactLoad_sp (s : Arm64.State) (size : Arm64.Size) (rt base : Fin 31) (off : Nat)
    (hs : size ≠ .q) : (Lower.execList (compactMemoryAt true size rt base off) s).sp = s.sp := by
  unfold compactMemoryAt
  split
  · change (Arm64.exec (.memory true size (reg rt) (reg base) (.offset (BitVec.ofNat 64 off))) s).sp = _
    rw [load_offset _ size rt base _ hs, write_reg_sp]
  · rw [Lower.execList_append]
    change (Arm64.exec (.memory true size (reg rt) (reg 17) (.offset 0))
      (Lower.execList (compactAddress 17 base off) s)).sp = _
    rw [load_offset _ size rt 17 _ hs, write_reg_sp]
    simp only [compactAddress, Lower.execList_append, Lower.execList_cons, Lower.execList_nil,
      Recipe.add_correct, write_reg_sp, compact_sp]

theorem compactLoad_v (s : Arm64.State) (size : Arm64.Size) (rt base : Fin 31) (off : Nat)
    (hs : size ≠ .q) : (Lower.execList (compactMemoryAt true size rt base off) s).v = s.v := by
  have write_v (s : Arm64.State) (r : Fin 31) (v : Addr) : (s.writeX (reg r) v).v = s.v := by
    simp [Arm64.State.writeX, reg_toNat]
  unfold compactMemoryAt
  split
  · change (Arm64.exec (.memory true size (reg rt) (reg base) (.offset (BitVec.ofNat 64 off))) s).v = _
    rw [load_offset _ size rt base _ hs, write_v]
  · rw [Lower.execList_append]
    change (Arm64.exec (.memory true size (reg rt) (reg 17) (.offset 0))
      (Lower.execList (compactAddress 17 base off) s)).v = _
    rw [load_offset _ size rt 17 _ hs, write_v]
    simp only [compactAddress, Lower.execList_append, Lower.execList_cons, Lower.execList_nil,
      Recipe.add_correct, write_v, compact_v]

theorem compactLoad_linear (size : Arm64.Size) (rt base : Fin 31) (off : Nat) :
    linear (compactMemoryAt true size rt base off) = true := by
  unfold compactMemoryAt
  split
  · rfl
  · simp only [compactAddress, linear_append, compactConstant_linear]
    rfl

private theorem allowed_narrow (s : FragmentV1Machine.State) (addr : Addr) (n : Nat)
    (hn : n ≤ 8) (h : AccessAllowed s ⟨true, addr, 8⟩) : AccessAllowed s ⟨true, addr, n⟩ := by
  dsimp only [FragmentV1Machine.AccessAllowed] at h ⊢
  obtain ⟨hw, r, hr, hwrap, hlo, hhi, hi⟩ := h
  exact ⟨by omega, r, hr, hwrap, hlo, by omega, fun j hj => hi j (by omega)⟩

private theorem allowed_readOnly (s t : FragmentV1Machine.State) (addr : Addr) (n : Nat)
    (he : t.entry = s.entry) (hi : t.initialized = s.initialized)
    (h : AccessAllowed s ⟨true, addr, n⟩) : AccessAllowed t ⟨true, addr, n⟩ := by
  simpa only [FragmentV1Machine.AccessAllowed, he, hi] using h

/-- Safety needs only one initialized full-slot access at the actual address.
The address may be an indirect ancestor home, rather than a current-frame slot. -/
theorem compactLoad_safe (s : FragmentV1Machine.State) (size : Arm64.Size)
    (rt base : Fin 31) (off : Nat) (hb : base ≠ 17) (hn : size.bytes ≤ 8)
    (ha : AccessAllowed s ⟨true, s.machine.x base + BitVec.ofNat 64 off, 8⟩) :
    Word.Safe (compactMemoryAt true size rt base off) s := by
  unfold compactMemoryAt
  split
  · refine ⟨?_, trivial⟩
    intro e he
    have eq : e = ⟨true,s.machine.x base + BitVec.ofNat 64 off,size.bytes⟩ := by
      simpa [Lower.accesses, Arm64.address] using he
    subst e
    exact allowed_narrow s _ _ hn ha
  · apply (Word.safe_append _ _ s).mpr
    refine ⟨compactAddress_safe 17 base off s, ?_⟩
    let middle := Word.execute (compactAddress 17 base off) s
    have haddr : middle.machine.x 17 = s.machine.x base + BitVec.ofNat 64 off := by
      rw [Word.execute_machine]; exact compactAddress_value _ _ _ _ hb
    have hinit : middle.initialized = s.initialized := by
      apply execute_initialized_of_noStores
      intro i hi state
      rcases List.mem_append.mp hi with hi | hi
      · exact compact_noStores _ _ i hi state
      · have he := List.mem_singleton.mp hi; subst i; rfl
    refine ⟨?_, trivial⟩
    intro e he
    have eq : e = ⟨true,s.machine.x base + BitVec.ofNat 64 off,size.bytes⟩ := by
      have eq0 : e = ⟨true,middle.machine.x 17 + 0,size.bytes⟩ := by
        simpa only [Lower.accesses, Arm64.address, read_reg, List.mem_singleton] using he
      have hz (x : Addr) : x + (0 : Addr) = x := BitVec.add_zero x
      rw [haddr, hz] at eq0
      exact eq0
    subst e
    exact allowed_readOnly s middle _ _ (Word.execute_entry _ _) hinit (allowed_narrow s _ _ hn ha)

#print axioms compactLoad_safe
end Validator.Lower.FragmentV1.Simulation.Expressions
