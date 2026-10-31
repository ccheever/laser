import SDscan.Split.HelperIdent.AllLocalEquivalence
import SDscan.Split.HelperIdent.PrologueFields
import SDscan.Split.HelperIdent.HomeResources
import SDscan.Split.HelperIdent.CommonWords

/-! [inferred] Recover the changed scan's complete entry interface from the
actual helper prologue, initialized caller homes and proved source typing.
-- @ref LLP 0002.003#34-producers — derive descriptor, capacity, cursor, bound and saved LR before substitution.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase ScanSpec Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine SPromote.CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1500000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

def helperInputs : List Nat := [8384,8392,8424,8432]
def prologueOut : List Nat := [6,10,11,108424,108432,108960]
def prologueRoots : List Nat := [6,30,108384,108392,108424,108432]

theorem prologue_needs : (Contextual.copyNeeds helperPrologue prologueOut).all prologueRoots.contains = true := by decide +kernel

theorem prologue_loads : Contextual.copyLoads helperPrologue = [8384,8392] := by decide +kernel

structure HelperEntryResult (run : Run 0) (code : List Arm64.Instr) (source target left right : FragmentV1Machine.State) (rest : List Arm64.Instr) : Prop where
  executedSource : Word.execute (helperPrologue.map Copy.instruction) source = left
  executedTarget : Word.execute (helperPrologue.map Copy.instruction) target = right
  split : code = helperPrologue.map Copy.instruction++rest
  sourceTail : Tail run rest left
  sourceLocated : Word.Located SShape.shapedImage (helperPrologue.map Copy.instruction) source
  targetLocated : Word.Located localImage (helperPrologue.map Copy.instruction) target
  targetSafe : Word.Safe (helperPrologue.map Copy.instruction) target
  sourceBase : left.machine.x 6 = run.a.frames
  targetBase : right.machine.x 6 = run.a.frames
  sourcePC : left.machine.pc = source.entry.input.imageBase+(7328#64)
  targetPC : right.machine.pc = target.entry.input.imageBase+(7328#64)
  sourceDescriptor : left.machine.mem.readLE (run.a.frames+(8424#64)) 8 = run.a.source
  sourceCapacity : left.machine.mem.readLE (run.a.frames+(8432#64)) 8 = BitVec.ofNat 64 (run.a.n+64)
  targetDescriptor : Descriptor run.a right
  available : SourceAvailable run.a right
  cursor : left.machine.x 11 = right.machine.x 11
  limit : left.machine.x 10 = right.machine.x 10
  bound : (left.machine.x 11).toNat ≤ run.a.n
  memory : SPromote.MemoryFrame.EqualOn (Contextual.Common run.a) left right
  sourceLR : left.machine.mem.readLE (run.a.frames+(8960#64)) 8 = source.machine.x 30
  targetLR : right.machine.mem.readLE (run.a.frames+(8960#64)) 8 = source.machine.x 30
  initializedLR : SlotInitialized right (run.a.frames+(8960#64))

theorem helper_entry_aux (run : Run 0) (code : List Arm64.Instr) (source target left right : FragmentV1Machine.State)
    (executedSource : Word.execute (helperPrologue.map Copy.instruction) source = left)
    (executedTarget : Word.execute (helperPrologue.map Copy.instruction) target = right)
    (tail : Tail run code source) (sourceBase : source.machine.x 6 = run.a.frames) (targetBase : target.machine.x 6 = run.a.frames)
    (targetEntry : target.entry = run.target.entry)
    (sourcePC : source.machine.pc = source.entry.input.imageBase+(7312#64)) (targetPC : target.machine.pc = target.entry.input.imageBase+(7312#64))
    (memory : SPromote.MemoryFrame.EqualOn (Contextual.Common run.a) source target)
    (cells : ∀ offset ∈ helperInputs, Contextual.CellPair run.a offset source target)
    (initialized : ∀ offset ∈ helperInputs, SlotInitialized source (run.a.frames+BitVec.ofNat 64 offset))
    (lr : source.machine.x 30 = target.machine.x 30)
    (bound : (source.machine.mem.readLE (run.a.frames+(8384#64)) 8).toNat ≤ run.a.n) :
    ∃ rest, HelperEntryResult run code source target left right rest := by
  have sourceLocated : Word.Located SShape.shapedImage (helperPrologue.map Copy.instruction) source := by
    rw [prologue_code]
    exact source_slice_located 0 4 (by decide) source (by decide +kernel) sourcePC
  have targetLocated : Word.Located localImage (helperPrologue.map Copy.instruction) target := by
    rw [prologue_in_target]
    exact slice_located 0 4 (by decide) target (by decide +kernel) targetPC
  obtain ⟨rest,split,next,_safe⟩ := Tail.consume run code (helperPrologue.map Copy.instruction) source tail sourceLocated
  rw [executedSource] at next
  have sourceRaw : Lower.execList (helperPrologue.map Copy.instruction) source.machine = left.machine :=
    (Word.execute_machine _ source).symm.trans (congrArg FragmentV1Machine.State.machine executedSource)
  have targetRaw : Lower.execList (helperPrologue.map Copy.instruction) target.machine = right.machine :=
    (Word.execute_machine _ target).symm.trans (congrArg FragmentV1Machine.State.machine executedTarget)
  have initTarget (offset : Nat) (member : offset ∈ helperInputs) : SlotInitialized target (run.a.frames+BitVec.ofNat 64 offset) := by
    intro byte bounded
    rw [←(cells offset member).2 byte bounded]
    exact initialized offset member byte bounded
  have region : Recipe.frameRegion lexerS3 run.a ∈ target.entry.regions := by
    rw [targetEntry,run.entry.canonical]
    exact privateFrameRegion_mem lexerS3 run.a
  have targetSafe := SPromote.CopySafety.execute_safe lexerS3 run.a target helperPrologue targetBase region run.entry.frameNoWrap
    (by decide) (by decide +kernel) (Contextual.copies_need run.a target helperPrologue (by
      intro offset member
      have selected : offset = 8384 ∨ offset = 8392 := by simpa only [prologue_loads,List.mem_cons,List.mem_singleton,List.not_mem_nil,or_false] using member
      rcases selected with rfl | rfl
      · exact initTarget 8384 (by simp [helperInputs])
      · exact initTarget 8392 (by simp [helperInputs])))
  have roots : ∀ q ∈ prologueRoots, SPromote.WordView.view 3238 run.a.frames source.machine q = SPromote.WordView.view 3238 run.a.frames target.machine q := by
    intro q member
    simp only [prologueRoots,List.mem_cons,List.mem_singleton,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl
    · change source.machine.x 6 = target.machine.x 6
      exact sourceBase.trans targetBase.symm
    · change source.machine.x 30 = target.machine.x 30
      exact lr
    · exact Contextual.cell_word run.a source target 8384 (by decide) (by decide) (cells 8384 (by simp [helperInputs]))
    · exact Contextual.cell_word run.a source target 8392 (by decide) (by decide) (cells 8392 (by simp [helperInputs]))
    · exact Contextual.cell_word run.a source target 8424 (by decide) (by decide) (cells 8424 (by simp [helperInputs]))
    · exact Contextual.cell_word run.a source target 8432 (by decide) (by decide) (cells 8432 (by simp [helperInputs]))
  have paired := Contextual.copies_pair run.a source target helperPrologue prologueOut sourceBase targetBase run.entry.frameNoWrap
    (by decide +kernel) memory (fun q member => roots q (List.contains_iff_mem.mp (List.all_eq_true.mp prologue_needs q member)))
  rw [executedSource,executedTarget] at paired
  have baseLeft : left.machine.x 6 = run.a.frames := by
    rw [←sourceRaw]
    exact (execute_base source.machine helperPrologue (by decide +kernel)).trans sourceBase
  have baseRight : right.machine.x 6 = run.a.frames := by
    rw [←targetRaw]
    exact (execute_base target.machine helperPrologue (by decide +kernel)).trans targetBase
  have pointer := typed_source_home run left (Tail.homes run rest left next) 8424 (by decide +kernel)
    (by rw [←executedSource]; exact fun byte bounded => Word.execute_initialized _ source _ (initialized 8424 (by simp [helperInputs]) byte bounded))
  have capacity := typed_capacity_home run left (Tail.homes run rest left next) 8432 (by decide +kernel)
    (by rw [←executedSource]; exact fun byte bounded => Word.execute_initialized _ source _ (initialized 8432 (by simp [helperInputs]) byte bounded))
  have wordSame (offset : Nat) (aligned : offset%8 = 0) (bounded : offset+8 ≤ 25904) (member : 100000+offset ∈ prologueOut) :
      left.machine.mem.readLE (run.a.frames+BitVec.ofNat 64 offset) 8 = right.machine.mem.readLE (run.a.frames+BitVec.ofNat 64 offset) 8 := by
    have value := paired.2 (100000+offset) member
    rw [Contextual.view_slot_at run.a.frames left.machine offset aligned bounded,Contextual.view_slot_at run.a.frames right.machine offset aligned bounded] at value
    exact value
  have descriptor : Descriptor run.a right := by
    refine ⟨?_,frame_load_allowed run right 8424 baseRight (by rw [←executedTarget,Word.execute_entry]; exact region) (by decide) ?_⟩
    · rw [baseRight]
      exact (wordSame 8424 (by decide) (by decide) (by simp [prologueOut])).symm.trans pointer
    · intro byte bounded
      rw [←executedTarget]
      exact Word.execute_initialized _ target _ (initTarget 8424 (by simp [helperInputs]) byte bounded)
  have regions : left.entry.regions = right.entry.regions := by
    rw [next.context.entry]
    rw [←executedTarget,Word.execute_entry,targetEntry,run.entry.canonical]
    rfl
  have fields := prologue_fields source.machine (by rw [sourceBase]; exact run.entry.frameNoWrap)
  rw [sourceRaw] at fields
  have sourceLR : left.machine.mem.readLE (run.a.frames+(8960#64)) 8 = source.machine.x 30 := by
    rw [←sourceBase]
    exact fields.2.2.2
  refine ⟨rest,executedSource,executedTarget,split,next,sourceLocated,targetLocated,targetSafe,baseLeft,baseRight,?_,?_,pointer,capacity,descriptor,
    available_pair run left right regions next.context.available paired.1,?_,?_,?_,paired.1,sourceLR,?_,?_⟩
  · have p := Recipe.linear_pc (helperPrologue.map Copy.instruction) source.machine (by decide +kernel)
    rw [sourceRaw,sourcePC] at p
    rw [p]
    change source.entry.input.imageBase+(7312#64)+(16#64) = _
    bv_omega
  · have p := Recipe.linear_pc (helperPrologue.map Copy.instruction) target.machine (by decide +kernel)
    rw [targetRaw,targetPC] at p
    rw [p]
    change target.entry.input.imageBase+(7312#64)+(16#64) = _
    bv_omega
  · exact paired.2 11 (by simp [prologueOut])
  · exact paired.2 10 (by simp [prologueOut])
  · rw [fields.2.2.1,sourceBase]
    exact bound
  · exact (wordSame 8960 (by decide) (by decide) (by simp [prologueOut])).symm.trans sourceLR
  · rw [←executedTarget]
    exact SPromote.CopySafety.spill_sequence_initializes run.a.frames target helperPrologue 30 (1120 : Fin 3238)
      (by decide +kernel) targetBase (by simp [helperPrologue])

#print axioms helper_entry_aux
end SDscan.Split.HelperIdent
