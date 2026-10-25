import Validator.Lower.FragmentV1.Simulation.Frames.Arguments
import Validator.Lower.FragmentV1.Simulation.Frames.Canonical

/-!
[inferred] Result copies access initialized result slots and writable scalar
homes. An indirect destination is an ancestor home, established by BindingRel;
the actual compact recipe still performs the pointer load and narrow store.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — derive result-copy safety without a callee summary.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option backward.isDefEq.respectTransparency false

theorem access_narrow (s : FragmentV1Machine.State) (load : Bool) (addr : Addr) (bytes : Nat)
    (bound : bytes ≤ 8) (allowed : AccessAllowed s ⟨load, addr, 8⟩) :
    AccessAllowed s ⟨load, addr, bytes⟩ := by
  dsimp only [FragmentV1Machine.AccessAllowed] at allowed ⊢
  obtain ⟨noWrap, region, member, regionWrap, lower, upper, mode⟩ := allowed
  refine ⟨by omega, region, member, regionWrap, lower, by omega, ?_⟩
  cases load
  · exact mode
  · exact fun j hj => mode j (by omega)

theorem access_memory_congr (s t : FragmentV1Machine.State) (load : Bool) (addr : Addr) (bytes : Nat)
    (entry : t.entry = s.entry) (initialized : t.initialized = s.initialized)
    (allowed : AccessAllowed s ⟨load, addr, bytes⟩) : AccessAllowed t ⟨load, addr, bytes⟩ := by
  simpa only [FragmentV1Machine.AccessAllowed, entry, initialized] using allowed

/-- The access hypothesis names the computed address, not an instruction or
execution summary. It therefore covers direct and borrowed ancestor slots. -/
theorem compactMemory_safe (s : FragmentV1Machine.State) (load : Bool) (size : Arm64.Size)
    (rt base : Fin 31) (offset : Nat) (nonScratch : base ≠ 17) (bound : size.bytes ≤ 8)
    (allowed : AccessAllowed s ⟨load, s.machine.x base + BitVec.ofNat 64 offset, 8⟩) :
    Word.Safe (compactMemoryAt load size rt base offset) s := by
  unfold compactMemoryAt
  split
  · refine ⟨?_, trivial⟩
    intro event member
    have same : event = ⟨load, s.machine.x base + BitVec.ofNat 64 offset, size.bytes⟩ := by
      simpa [Lower.accesses, Arm64.address] using member
    exact same ▸ access_narrow s load _ _ bound allowed
  · apply (Word.safe_append _ _ s).mpr
    refine ⟨compactAddress_safe 17 base offset s, ?_⟩
    let middle := Word.execute (compactAddress 17 base offset) s
    have address : middle.machine.x 17 = s.machine.x base + BitVec.ofNat 64 offset := by
      rw [Word.execute_machine]
      exact compactAddress_value _ _ _ _ nonScratch
    have initialized : middle.initialized = s.initialized :=
      execute_no_stores _ _ (compactAddress_no_stores 17 base offset)
    refine ⟨?_, trivial⟩
    intro event member
    have same : event = ⟨load, s.machine.x base + BitVec.ofNat 64 offset, size.bytes⟩ := by
      have actual : event = ⟨load, middle.machine.x 17 + 0, size.bytes⟩ := by
        simpa only [Lower.accesses, Arm64.address, read_reg, List.mem_singleton] using member
      have zero (x : Addr) : x + (0 : Addr) = x := BitVec.add_zero x
      simpa only [address, zero] using actual
    exact same ▸ access_memory_congr s middle load _ _ (Word.execute_entry _ _) initialized
      (access_narrow s load _ _ bound allowed)

theorem scalar_sizeOf (ty : Ty) (scalar : ty ≠ .lane128) :
    Certificate.sizeOf ty = .ok (scalarSize ty) := by
  cases ty with
  | bool => rfl
  | int width sign kind => cases width <;> rfl
  | lane128 => exact False.elim (scalar rfl)

theorem writeHome_recipe (layout : FunctionFrame) (home : Home) (scalar : home.ty ≠ .lane128) :
    ActionCode (Certificate.writeHome layout home 0) (compactWriteHome layout home 0) := by
  have size : (liftM (Certificate.sizeOf home.ty) : Certificate.Build Arm64.Size) =
      pure (scalarSize home.ty) := by
    rw [scalar_sizeOf home.ty scalar]
    rfl
  unfold Certificate.writeHome compactWriteHome
  rw [size]
  simp only [pure_bind]
  split
  · have code := action_sequence _ _ _ _ (action_memoryAt true .x 16 6 (layout.offset + home.offset))
      (action_memoryAt false (scalarSize home.ty) 0 16 0)
    simpa only [Certificate.slot, show reg 0 = (0 : Arm64.Reg) by rfl,
      show reg 6 = (6 : Arm64.Reg) by rfl, show reg 16 = (16 : Arm64.Reg) by rfl] using code
  · cases register : home.register with
    | some r => exact action_move r 0
    | none =>
      simpa only [show reg 0 = (0 : Arm64.Reg) by rfl,
        show reg 6 = (6 : Arm64.Reg) by rfl] using
          action_memoryAt false (scalarSize home.ty) 0 6 (layout.offset + home.offset)

theorem copyResult_recipe (result : Nat) (layout : FunctionFrame) (home : Home)
    (scalar : home.ty ≠ .lane128) :
    ActionCode (do Certificate.memoryAt true .x 0 6 result; Certificate.writeHome layout home 0)
      (copyResult result layout home) :=
  action_sequence _ _ _ _ (action_memoryAt true .x 0 6 result) (writeHome_recipe layout home scalar)

theorem writeHome_safe (p : Program) (a : EntryInput) (s : FragmentV1Machine.State)
    (layout : FunctionFrame) (home : Home) (base : s.machine.x 6 = a.frames)
    (region : frameRegion p a ∈ s.entry.regions)
    (noWrap : a.frames.toNat + p.entry.frameBytes ≤ 2^64)
    (bound : layout.offset + home.offset + 8 ≤ p.entry.frameBytes)
    (initialized : SlotInitialized s (homeAddress a layout home)) (scalar : home.ty ≠ .lane128)
    (target : home.indirect = true → AccessAllowed s
      ⟨false, s.machine.mem.readLE (homeAddress a layout home) 8, 8⟩) :
    Word.Safe (compactWriteHome layout home 0) s := by
  unfold compactWriteHome
  split
  · rename_i indirect
    apply (Word.safe_append _ _ s).mpr
    refine ⟨compactSlot_safe p a s 16 _ true base region noWrap bound (fun _ => initialized), ?_⟩
    apply compactMemory_safe _ false (scalarSize home.ty) 0 16 0 (by decide)
      ((scalar_size_bytes home.ty scalar).1 ▸ (scalar_size_bytes home.ty scalar).2)
    have address : (Word.execute (compactMemoryAt true .x 16 6 (layout.offset + home.offset)) s).machine.x 16 =
        s.machine.mem.readLE (homeAddress a layout home) 8 := by
      rw [Word.execute_machine]
      simpa only [base, homeAddress, Arm64.Size.bytes, BitVec.setWidth_eq] using
        compactMemoryAt_load s.machine .x 16 6 (layout.offset + home.offset) (by decide) (by decide)
    change AccessAllowed _ ⟨false, _ + (0 : Addr), 8⟩
    have zero (x : Addr) : x + (0 : Addr) = x := BitVec.add_zero x
    rw [address, zero]
    exact access_memory_congr s _ false _ _ (Word.execute_entry _ _)
      (execute_no_stores _ _ (compactLoad_no_stores 16 6 _)) (target indirect)
  · cases register : home.register with
    | some r => exact Word.safe_of_no_access _ s (by
        intro i hi state
        have same := List.mem_singleton.mp hi
        subst i
        rfl)
    | none =>
      apply compactMemory_safe s false (scalarSize home.ty) 0 6 _ (by decide)
        ((scalar_size_bytes home.ty scalar).1 ▸ (scalar_size_bytes home.ty scalar).2)
      rw [base]
      exact slot_access p a s _ false base region noWrap bound (by simp)

theorem copyResult_safe (p : Program) (a : EntryInput) (s : FragmentV1Machine.State)
    (result : Nat) (layout : FunctionFrame) (home : Home)
    (base : s.machine.x 6 = a.frames) (region : frameRegion p a ∈ s.entry.regions)
    (noWrap : a.frames.toNat + p.entry.frameBytes ≤ 2^64)
    (resultBound : result + 8 ≤ p.entry.frameBytes)
    (homeBound : layout.offset + home.offset + 8 ≤ p.entry.frameBytes)
    (resultInitialized : SlotInitialized s (a.frames + BitVec.ofNat 64 result))
    (homeInitialized : SlotInitialized s (homeAddress a layout home)) (scalar : home.ty ≠ .lane128)
    (target : home.indirect = true → AccessAllowed s
      ⟨false, s.machine.mem.readLE (homeAddress a layout home) 8, 8⟩) :
    Word.Safe (copyResult result layout home) s := by
  apply (Word.safe_append _ _ s).mpr
  refine ⟨compactSlot_safe p a s 0 result true base region noWrap resultBound
    (fun _ => resultInitialized), ?_⟩
  apply writeHome_safe p a _ layout home ?_ ?_ noWrap homeBound ?_ scalar ?_
  · rw [Word.execute_machine]
    exact (compactMemoryAt_load_other _ _ _ _ _ _ (by decide) (by decide) (by decide)).trans base
  · simpa only [Word.execute_entry] using region
  · simpa only [SlotInitialized, execute_no_stores _ _ (compactLoad_no_stores 0 6 result)] using homeInitialized
  · intro indirect
    rw [Word.execute_machine, compactMemoryAt_load_mem _ _ _ _ _ (by decide)]
    exact access_memory_congr s _ false _ _ (Word.execute_entry _ _)
      (execute_no_stores _ _ (compactLoad_no_stores 0 6 result)) (target indirect)

#print axioms copyResult_recipe
#print axioms copyResult_safe

end Validator.Lower.FragmentV1.Simulation.Frames
