import S4Homes.Recipe.CallRows.Contracts
import S4Homes.R3.HomeTransport
import S4Homes.Recipe.CallRows.ReturnResumeRuntime
import Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume.CopyRegisters

/-!
[observed] Port of S3 copy safety, footprint and scratch proofs instantiated with
full-width writes. Only indirect pointer loads need an initialized home.
-- @ref LLP 0002.003#118-s4-the-route — first result assignments may target undefined homes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
open R3
open Showcase.FragmentV1 FragmentV1Machine Validator.Lower.FragmentV1.Recipe Simulation.Frames
open Simulation.Frames.ReturnResume
set_option backward.isDefEq.respectTransparency false

def copyResult (result : Nat) (layout : FunctionFrame) (home : Home) : List Arm64.Instr :=
  compactMemoryAt true .x 0 6 result ++ R3.writeHomeCode layout home

theorem copyResult_storeFrame (a : EntryInput) (s : FragmentV1Machine.State)
    (result : Nat) (layout : FunctionFrame) (home : Home)
    (base : s.machine.x 6 = a.frames) (scalar : home.ty ≠ .lane128) :
    StoreFrame s (Word.execute (copyResult result layout home) s) (resultTarget a s layout home) := by
  have zero (x : Addr) : x + (0 : Addr) = x := BitVec.add_zero x
  intro addr outside
  let loaded := Word.execute (compactMemoryAt true .x 0 6 result) s
  have loadedMemory : loaded.machine.mem = s.machine.mem := by
    rw [Word.execute_machine]
    exact compactMemoryAt_load_mem _ _ _ _ _ (by decide)
  have loadedInit : loaded.initialized = s.initialized := execute_no_stores _ _ (compactLoad_no_stores 0 6 result)
  have loadedBase : loaded.machine.x 6 = a.frames := by
    rw [Word.execute_machine]
    exact (compactMemoryAt_load_other _ _ _ _ _ _ (by decide) (by decide) (by decide)).trans base
  rw [copyResult, Word.execute_append]
  change (Word.execute (R3.writeHomeCode layout home) loaded).machine.mem addr = _ ∧
    (Word.execute (R3.writeHomeCode layout home) loaded).initialized addr = _
  unfold R3.writeHomeCode
  cases indirect : home.indirect with
  | false =>
    simp only [indirect, Bool.false_eq_true, ite_false]
    cases register : home.register with
    | some r =>
      have memory : (Word.execute [move r 0] loaded).machine.mem = loaded.machine.mem := by
        rw [Word.execute_machine]
        simp [Lower.execList, move_correct]
      have init := execute_no_stores [move r 0] loaded (by
        intro instruction member state
        have same := List.mem_singleton.mp member
        subst instruction
        rfl)
      refine ⟨?_, ?_⟩
      · exact congrFun (memory.trans loadedMemory) addr
      · exact congrFun (init.trans loadedInit) addr
    | none =>
      have framed := compactStore_narrow_outside loaded .x 0 6
        (layout.offset + home.offset) (by decide) (by decide)
        (by decide) (by decide) addr (fun j hj => by
          simpa only [resultTarget, indirect, Bool.false_eq_true, ite_false, homeAddress, loadedBase] using outside j hj)
      exact ⟨framed.1.trans (congrFun loadedMemory addr), framed.2.trans (congrFun loadedInit addr)⟩
  | true =>
    simp only [indirect, ite_true, Word.execute_append]
    let pointed := Word.execute (compactMemoryAt true .x 16 6 (layout.offset + home.offset)) loaded
    have pointedMemory : pointed.machine.mem = s.machine.mem := by
      rw [Word.execute_machine, compactMemoryAt_load_mem _ _ _ _ _ (by decide), loadedMemory]
    have pointedInit : pointed.initialized = s.initialized :=
      (execute_no_stores _ _ (compactLoad_no_stores 16 6 _)).trans loadedInit
    have target : pointed.machine.x 16 = resultTarget a s layout home := by
      rw [Word.execute_machine, compactMemoryAt_load _ _ _ _ _ (by decide) (by decide), loadedMemory, loadedBase]
      simp only [resultTarget, indirect, ite_true, homeAddress, Arm64.Size.bytes, BitVec.setWidth_eq]
    have framed := compactStore_narrow_outside pointed .x 0 16 0
      (by decide) (by decide) (by decide) (by decide) addr
      (fun j hj => by
        rw [target]
        change addr ≠ (resultTarget a s layout home + (0#64)) + BitVec.ofNat 64 j
        rw [BitVec.add_zero]
        exact outside j hj)
    exact ⟨framed.1.trans (congrFun pointedMemory addr), framed.2.trans (congrFun pointedInit addr)⟩

theorem copyResult_other (s : Arm64.State) (result : Nat) (layout : FunctionFrame) (home : Home)
    (q : Fin 31) (scalar : home.ty ≠ .lane128) (nonzero : q ≠ 0) (nonpointer : q ≠ 16) (nonscratch : q ≠ 17)
    (nondestination : home.indirect = false → home.register ≠ some q) :
    (Lower.execList (copyResult result layout home) s).x q = s.x q := by
  unfold copyResult
  rw [Lower.execList_append]
  let loaded := Lower.execList (compactMemoryAt true .x 0 6 result) s
  have loadOther : loaded.x q = s.x q := compactMemoryAt_load_other _ _ _ _ _ _ (by decide) nonzero nonscratch
  change (Lower.execList (R3.writeHomeCode layout home) loaded).x q = _
  unfold R3.writeHomeCode
  cases indirect : home.indirect with
  | true =>
    simp only [ite_true, Lower.execList_append]
    rw [compactMemoryAt_store_other _ _ _ _ _ _ (by decide) nonscratch,
      compactMemoryAt_load_other _ _ _ _ _ _ (by decide) nonpointer nonscratch]
    exact loadOther
  | false =>
    simp only [Bool.false_eq_true, ite_false]
    cases register : home.register with
    | none =>
      rw [compactMemoryAt_store_other _ _ _ _ _ _ (by decide) nonscratch]
      exact loadOther
    | some r =>
      have different : q ≠ r := by
        intro equal
        exact nondestination indirect (by simpa only [equal] using register)
      simpa only [Lower.execList, List.foldl_cons, List.foldl_nil, move_correct, write_reg_other _ _ _ _ different] using loadOther

theorem copyResult_register_initialized (result : Nat) (layout : FunctionFrame) (home : Home)
    (s : FragmentV1Machine.State) (r : Fin 31) (direct : home.indirect = false)
    (register : home.register = some r) :
    (Word.execute (copyResult result layout home) s).initialized = s.initialized := by
  apply execute_no_stores
  intro instruction member state
  simp only [copyResult, R3.writeHomeCode, direct, Bool.false_eq_true, ite_false, register,
    List.mem_append, List.mem_singleton] at member
  rcases member with loaded | moved
  · exact compactLoad_no_stores 0 6 result instruction loaded state
  · subst instruction
    rfl

theorem writeHome_safe (p : Program) (a : EntryInput) (s : FragmentV1Machine.State)
    (layout : FunctionFrame) (home : Home) (base : s.machine.x 6 = a.frames)
    (region : frameRegion p a ∈ s.entry.regions)
    (noWrap : a.frames.toNat + p.entry.frameBytes ≤ 2^64)
    (bound : layout.offset + home.offset + 8 ≤ p.entry.frameBytes)
    (initialized : home.indirect = true → SlotInitialized s (homeAddress a layout home))
    (target : home.indirect = true → AccessAllowed s
      ⟨false, s.machine.mem.readLE (homeAddress a layout home) 8, 8⟩) :
    Word.Safe (R3.writeHomeCode layout home) s := by
  unfold R3.writeHomeCode
  split
  · rename_i indirect
    apply (Word.safe_append _ _ s).mpr
    refine ⟨compactSlot_safe p a s 16 _ true base region noWrap bound (fun _ => initialized indirect), ?_⟩
    apply compactMemory_safe _ false .x 0 16 0 (by decide)
      (by decide)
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
      apply compactMemory_safe s false .x 0 6 _ (by decide)
        (by decide)
      rw [base]
      exact slot_access p a s _ false base region noWrap bound (by simp)

theorem copyResult_safe (p : Program) (a : EntryInput) (s : FragmentV1Machine.State)
    (result : Nat) (layout : FunctionFrame) (home : Home)
    (base : s.machine.x 6 = a.frames) (region : frameRegion p a ∈ s.entry.regions)
    (noWrap : a.frames.toNat + p.entry.frameBytes ≤ 2^64)
    (resultBound : result + 8 ≤ p.entry.frameBytes)
    (homeBound : layout.offset + home.offset + 8 ≤ p.entry.frameBytes)
    (resultInitialized : SlotInitialized s (a.frames + BitVec.ofNat 64 result))
    (homeInitialized : home.indirect = true → SlotInitialized s (homeAddress a layout home))
    (target : home.indirect = true → AccessAllowed s
      ⟨false, s.machine.mem.readLE (homeAddress a layout home) 8, 8⟩) :
    Word.Safe (copyResult result layout home) s := by
  apply (Word.safe_append _ _ s).mpr
  refine ⟨compactSlot_safe p a s 0 result true base region noWrap resultBound
    (fun _ => resultInitialized), ?_⟩
  apply writeHome_safe p a _ layout home ?_ ?_ noWrap homeBound ?_ ?_
  · rw [Word.execute_machine]
    exact (compactMemoryAt_load_other _ _ _ _ _ _ (by decide) (by decide) (by decide)).trans base
  · simpa only [Word.execute_entry] using region
  · intro indirect
    simpa only [SlotInitialized, execute_no_stores _ _ (compactLoad_no_stores 0 6 result)] using homeInitialized indirect
  · intro indirect
    rw [Word.execute_machine, compactMemoryAt_load_mem _ _ _ _ _ (by decide)]
    exact access_memory_congr s _ false _ _ (Word.execute_entry _ _)
      (execute_no_stores _ _ (compactLoad_no_stores 0 6 result)) (target indirect)


#print axioms copyResult_safe
#print axioms copyResult_storeFrame
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
