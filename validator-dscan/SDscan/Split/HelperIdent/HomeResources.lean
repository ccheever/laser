import SDscan.Split.HelperIdent.SourceTail
import SDscan.Split.HelperIdent.Epilogue

/-! [inferred] Actual typed source homes and defined-byte spills recover
helper descriptor/capacity values and target frame-load permissions.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — derive every entry descriptor and initialized load.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem typed_source_home (run : Run 0) (s : FragmentV1Machine.State) (homes : Typing.Homes (Typing.environment run) s)
    (offset : Nat) (member : (offset,1) ∈ Typing.proposal.slots)
    (initialized : SlotInitialized s (run.a.frames+BitVec.ofNat 64 offset)) :
    s.machine.mem.readLE (run.a.frames+BitVec.ofNat 64 offset) 8 = run.a.source := by
  have value := homes (offset,1) member (by
    change s.initialized (run.a.frames+BitVec.ofNat 64 offset) = true
    simpa only [BitVec.add_zero] using initialized 0 (by decide))
  exact value

theorem typed_capacity_home (run : Run 0) (s : FragmentV1Machine.State) (homes : Typing.Homes (Typing.environment run) s)
    (offset : Nat) (member : (offset,3) ∈ Typing.proposal.slots)
    (initialized : SlotInitialized s (run.a.frames+BitVec.ofNat 64 offset)) :
    s.machine.mem.readLE (run.a.frames+BitVec.ofNat 64 offset) 8 = BitVec.ofNat 64 (run.a.n+64) := by
  have value := homes (offset,3) member (by
    change s.initialized (run.a.frames+BitVec.ofNat 64 offset) = true
    simpa only [BitVec.add_zero] using initialized 0 (by decide))
  exact value

theorem frame_load_allowed (run : Run 0) (s : FragmentV1Machine.State) (offset : Nat)
    (base : s.machine.x 6 = run.a.frames) (region : Recipe.frameRegion lexerS3 run.a ∈ s.entry.regions)
    (bounded : offset+8 ≤ 25904) (initialized : SlotInitialized s (run.a.frames+BitVec.ofNat 64 offset)) :
    AccessAllowed s ⟨true,s.machine.x 6+BitVec.ofNat 64 offset,8⟩ := by
  have safe := SPromote.Ghost.reload_safe lexerS3 run.a s 1 offset base region run.entry.frameNoWrap bounded initialized
  exact safe _ (by simp only [Lower.accesses,List.mem_singleton]; rfl)

theorem target_reserved_path (code : List Instr) (s : FragmentV1Machine.State) (located : Word.Located localImage code s) :
    ∀ i ∈ code, ReservedInstruction i := by
  intro i member
  exact local_placement.2.2.2.2.2.2.2.2.2.2.1 i (Word.located_member localImage code s located i member)

theorem epilogue_result_initialized (a : EntryInput) (s : FragmentV1Machine.State) (base : s.machine.x 6 = a.frames) :
    SlotInitialized (Word.execute epilogue s) (a.frames+(8440#64)) := by
  have split : epilogue = epilogueCopies.map SPromote.CopyMachine.Copy.instruction++epilogue.drop 2 := by decide +kernel
  have saved := SPromote.CopySafety.spill_sequence_initializes a.frames s epilogueCopies 11 (1055 : Fin 3238)
    (by decide +kernel) base (by simp [epilogueCopies])
  rw [split,Word.execute_append]
  intro byte bound
  exact Word.execute_initialized _ _ _ (saved byte bound)

#print axioms typed_source_home
end SDscan.Split.HelperIdent
