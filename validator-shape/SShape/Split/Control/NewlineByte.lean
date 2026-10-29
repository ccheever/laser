import SShape.Split.Control.NewlineGuard
import SShape.Split.Control.NewlineRead

/-! [inferred] Equal actual loaded bytes select the same exit or increment
boundary while both source and target retain their real load guard.
-- @ref LLP 0002.003#34-producers — replay the root newline byte test without another row premise.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem newline_byte (run : Run) (source target : FragmentV1Machine.State)
    (heap : Heap run source target) (normal : Normal run 80 source target)
    (rest : List Instr) (history : History run (Certificate.source 80::rest) source)
    (located : Word.Located STune.tunedImage (Certificate.source 80::rest) source) :
    Word.Located shapedImage (emitted 80) target ∧
      Deferred (Boundary run) (Word.exec (Certificate.source 80) source) (Word.execute (emitted 80) target) := by
  have sourceBase : source.entry.input.imageBase = run.a.imageBase := by rw [heap.sourceEntry]; rfl
  have targetBase : target.entry.input.imageBase = run.a.imageBase := by rw [heap.targetEntry,run.entry.canonical]; rfl
  have targetPC := normal.targetPC
  rw [loop_coordinates.2.1] at targetPC
  have sourceFollow := byte_source_follow source.machine (run.a.imageBase+320) normal.sourcePC
  have targetFollow := byte_target_follow target.machine (run.a.imageBase+312) targetPC
  have bounds : ∀ offset ∈ List.range 8, offset < 8 := fun offset member => List.mem_range.mp member
  have sourceList : byteSource.toList = (List.range 8).map (codeAt byteSource) := by decide +kernel
  have sourceLocated : Word.Located STune.tunedImage byteSource.toList source := by
    rw [sourceList]
    exact pinned_source_located byteSource 80 8 byteSource_pin (by omega) _ bounds source _ sourceBase sourceFollow.1
  have targetLocated : Word.Located shapedImage byteTarget.toList target :=
    pinned_target_located byteTarget 78 4 byteTarget_pin (by omega) target _ targetBase targetFollow.1
  have byteSame := newline_read_equal run source target heap normal rest history located sourceLocated
  have sourceFrames := region_frames [0,1,3] byteSource byte_source_frames
  have targetFrames := region_frames [0,1] byteTarget byte_target_frames
  have nextHeap := framed_heap run source target heap byteSource.toList byteTarget.toList [0,1,3] [0,1]
    sourceLocated targetLocated sourceFrames targetFrames (by decide) (by decide)
  let next := if newlineByte source.machine = 10 then 91 else 88
  have nextMember : next ∈ [76,80,88,91] := by by_cases byte : newlineByte source.machine = 10 <;> simp only [next,byte,↓reduceIte] <;> decide
  have data := loop_data_frame run 80 next source target normal (by simp) nextMember byteSource.toList byteTarget.toList [0,1,3] [0,1]
    sourceFrames targetFrames
    (by intro q member; simp [loopLive] at member; simp; omega)
    (by intro q member; simp [loopLive] at member; simp; omega)
  have sourceEnd : (Word.execute byteSource.toList source).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*next) := by
    rw [execute_machine,sourceFollow.2]
    by_cases byte : newlineByte source.machine = 10 <;> simp only [next,byte,↓reduceIte] <;> bv_omega
  have targetEnd : (Word.execute byteTarget.toList target).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*coordinate next) := by
    rw [execute_machine,targetFollow.2,←byteSame]
    by_cases byte : newlineByte source.machine = 10 <;> simp only [next,byte,↓reduceIte,loop_coordinates.2.2.1,loop_coordinates.2.2.2] <;> bv_omega
  have endpoint : Boundary run (Word.execute byteSource.toList source) (Word.execute byteTarget.toList target) :=
    ⟨nextHeap,Or.inl ⟨next,by by_cases byte : newlineByte source.machine = 10 <;> simp only [next,byte,↓reduceIte] <;> decide,
      (loop_live next nextMember).2,sourceEnd,targetEnd,data⟩⟩
  have emission : emitted 80 = byteTarget.toList := by decide +kernel
  have silentCheck : [1,2,3,4,5,6,7].all (fun offset => decide (emitted (80+offset) = [])) = true := by decide +kernel
  have projection : project byteSource.toList source = emitted 80 := by
    rw [sourceList]
    exact pinned_source_projection byteSource 80 8 byteSource_pin (by omega) [1,2,3,4,5,6,7]
      (by intro offset member; simp only [List.mem_cons,List.not_mem_nil,or_false] at member; omega)
      source _ sourceBase sourceFollow.1
      (fun offset member => of_decide_eq_true (List.all_eq_true.mp silentCheck offset member))
  have head : byteSource.toList = Certificate.source 80::[Certificate.source 81,Certificate.source 82,
      Certificate.source 83,Certificate.source 84,Certificate.source 85,Certificate.source 86,Certificate.source 87] := by decide +kernel
  apply defer_segment run 80 source target [Certificate.source 81,Certificate.source 82,
      Certificate.source 83,Certificate.source 84,Certificate.source 85,Certificate.source 86,Certificate.source 87]
    (sourceIndex_of_pc source 80 normal.bound (by rw [sourceBase]; exact normal.sourcePC))
  · rw [←head]; exact sourceLocated
  · rw [←head]; exact projection
  · rw [emission]; exact targetLocated
  · rw [emission]
    rw [head] at endpoint
    exact endpoint

end SShape.Split.Control
