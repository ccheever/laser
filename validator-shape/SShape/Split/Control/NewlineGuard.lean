import SShape.Split.Control.NewlineFacts
import SShape.Split.Control.NewlineGuardCalc
import SShape.Split.Control.MacroReplay

/-! [inferred] The source's materialized bounds predicate and the target's
short branch select the same real loop boundary without reading any byte.
-- @ref LLP 0002.003#34-producers — replay the guarded root newline entry.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem loop_coordinates : coordinate 76 = 76 ∧ coordinate 80 = 78 ∧ coordinate 88 = 82 ∧ coordinate 91 = 84 := by decide +kernel

 theorem newline_guard (run : Run) (source target : FragmentV1Machine.State)
    (heap : Heap run source target) (normal : Normal run 76 source target) :
    Word.Located shapedImage (emitted 76) target ∧
      Deferred (Boundary run) (Word.exec (Certificate.source 76) source) (Word.execute (emitted 76) target) := by
  let tail := [1,2,3]++if guardExit source.machine then [11] else []
  let sCode := (guardPath source.machine).map (codeAt newlineSource)
  have pathShape : guardPath source.machine = 0::tail := rfl
  have bounds : ∀ offset ∈ guardPath source.machine, offset < 15 := by
    intro offset member
    have inside := guard_path_bounds source.machine offset member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at inside
    omega
  have sourceBase : source.entry.input.imageBase = run.a.imageBase := by rw [heap.sourceEntry]; rfl
  have targetBase : target.entry.input.imageBase = run.a.imageBase := by rw [heap.targetEntry,run.entry.canonical]; rfl
  have targetPC := normal.targetPC
  rw [loop_coordinates.1] at targetPC
  have sourceFollow := guard_source_follow source.machine (run.a.imageBase+304) normal.sourcePC
  have targetFollow := guard_target_follow target.machine (run.a.imageBase+304) targetPC
  have sourceLocated : Word.Located STune.tunedImage sCode source :=
    pinned_source_located newlineSource 76 15 newlineSource_pin (by omega) _ bounds source _ sourceBase sourceFollow.1
  have targetLocated : Word.Located shapedImage guardTarget.toList target :=
    pinned_target_located guardTarget 76 2 guardTarget_pin (by omega) target _ targetBase targetFollow.1
  have sourceFrames : ∀ instruction ∈ sCode, stepFrame [3] instruction = true := by
    intro instruction member
    obtain ⟨offset,inside,rfl⟩ := List.mem_map.mp member
    exact List.all_eq_true.mp guard_path_frames offset (guard_path_bounds source.machine offset inside)
  have targetFrames := region_frames [] guardTarget guard_target_frames
  have nextHeap := framed_heap run source target heap sCode guardTarget.toList [3] [] sourceLocated targetLocated
    sourceFrames targetFrames (by decide) (by simp)
  have guardSame : guardExit source.machine = guardExit target.machine := by
    unfold guardExit
    rw [normal.data.1 9 (by decide +kernel),normal.data.1 13 (by decide +kernel)]
  let next := if guardExit source.machine then 91 else 80
  have nextMember : next ∈ [76,80,88,91] := by cases h : guardExit source.machine <;> simp [next,h]
  have data := loop_data_frame run 76 next source target normal (by simp) nextMember sCode guardTarget.toList [3] []
    sourceFrames targetFrames
    (by intro q member; simp [loopLive] at member; simp; omega)
    (by simp)
  have sourceEnd : (Word.execute sCode source).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*next) := by
    rw [execute_machine]
    change (calculate ((guardPath source.machine).map (codeAt newlineSource)) source.machine).pc = _
    rw [sourceFollow.2]
    cases h : guardExit source.machine <;> simp [next,h] <;> bv_omega
  have targetEnd : (Word.execute guardTarget.toList target).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*coordinate next) := by
    rw [execute_machine,targetFollow.2,←guardSame]
    cases h : guardExit source.machine <;> simp only [next,h,Bool.false_eq_true,↓reduceIte,loop_coordinates.2.1,loop_coordinates.2.2.2] <;> bv_omega
  have endpoint : Boundary run (Word.execute sCode source) (Word.execute guardTarget.toList target) :=
    ⟨nextHeap,Or.inl ⟨next,by cases h : guardExit source.machine <;> simp [next,h],
      (loop_live next nextMember).2,sourceEnd,targetEnd,data⟩⟩
  have emission : emitted 76 = guardTarget.toList := by decide +kernel
  have silentCheck : [1,2,3,11].all (fun offset => decide (emitted (76+offset) = [])) = true := by decide +kernel
  have silent : ∀ offset ∈ tail, emitted (76+offset) = [] := by
    intro offset member
    have inside : offset ∈ [1,2,3,11] := by
      cases h : guardExit source.machine <;> simp [tail,h] at member <;> simp_all <;> omega
    exact of_decide_eq_true (List.all_eq_true.mp silentCheck offset inside)
  have projection : project sCode source = emitted 76 := by
    change project ((guardPath source.machine).map (codeAt newlineSource)) source = _
    rw [pathShape]
    exact pinned_source_projection newlineSource 76 15 newlineSource_pin (by omega) tail
      (by rw [←pathShape]; exact bounds) source _ sourceBase (by rw [←pathShape]; exact sourceFollow.1) silent
  have head : sCode = Certificate.source 76::tail.map (codeAt newlineSource) := by
    change (guardPath source.machine).map (codeAt newlineSource) = _
    rw [pathShape,List.map_cons]
    congr 1
  apply defer_segment run 76 source target (tail.map (codeAt newlineSource))
    (sourceIndex_of_pc source 76 normal.bound (by rw [sourceBase]; exact normal.sourcePC))
  · rw [←head]; exact sourceLocated
  · rw [←head]; exact projection
  · rw [emission]; exact targetLocated
  · rw [emission]
    rw [head] at endpoint
    exact endpoint

end SShape.Split.Control
