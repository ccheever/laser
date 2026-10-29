import SShape.Split.Control.NewlineGuard
import SShape.Split.Control.NewlineIncCalc

/-! [inferred] The shortened backedge preserves every live value, with the
cursor incremented on both actual machines.
-- @ref LLP 0002.003#34-producers — replay the root newline increment and backedge.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem newline_inc (run : Run) (source target : FragmentV1Machine.State)
    (heap : Heap run source target) (normal : Normal run 88 source target) :
    Word.Located shapedImage (emitted 88) target ∧
      Deferred (Boundary run) (Word.exec (Certificate.source 88) source) (Word.execute (emitted 88) target) := by
  have sourceBase : source.entry.input.imageBase = run.a.imageBase := by rw [heap.sourceEntry]; rfl
  have targetBase : target.entry.input.imageBase = run.a.imageBase := by rw [heap.targetEntry,run.entry.canonical]; rfl
  have targetPC := normal.targetPC
  rw [loop_coordinates.2.2.1] at targetPC
  have sourceFollow := inc_source_follow source.machine (run.a.imageBase+352) normal.sourcePC
  have targetFollow := inc_target_follow target.machine (run.a.imageBase+328) targetPC
  have sourceLocated : Word.Located STune.tunedImage incSource.toList source := by
    have calculated := pinned_source_located incSource 88 3 incSource_pin (by omega) [0,1,2]
      (by intro offset member; simp only [List.mem_cons,List.not_mem_nil,or_false] at member; omega)
      source _ sourceBase sourceFollow.1
    exact calculated
  have targetLocated : Word.Located shapedImage incTarget.toList target :=
    pinned_target_located incTarget 82 2 incTarget_pin (by omega) target _ targetBase targetFollow.1
  have sourceFrames := region_frames [0,13] incSource inc_source_frames
  have targetFrames := region_frames [13] incTarget inc_target_frames
  have nextHeap := framed_heap run source target heap incSource.toList incTarget.toList [0,13] [13]
    sourceLocated targetLocated sourceFrames targetFrames (by decide) (by decide)
  have data : Agree (live 76) (Word.execute incSource.toList source).machine (Word.execute incTarget.toList target).machine := by
    rw [(loop_live 76 (by simp)).1]
    constructor
    · intro q member
      by_cases cursor : q.val = 13
      · have same : q = (13 : Fin 31) := Fin.ext cursor
        subst q
        rw [execute_machine,execute_machine,sourceFollow.2.2,targetFollow.2.2]
        rw [normal.data.1 13 (by decide +kernel)]
      · have sDead : q.val ∉ [0,13] := by simp [loopLive] at member; simp; omega
        have tDead : q.val ∉ [13] := by simp; exact cursor
        rw [execute_frame_register [0,13] _ sourceFrames source q sDead,
          execute_frame_register [13] _ targetFrames target q tDead]
        exact normal.data.1 q (by rw [(loop_live 88 (by simp)).1]; exact member)
    · intro member
      exact False.elim (loop_flags_dead member)
  have sourceEnd : (Word.execute incSource.toList source).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*76) := by
    rw [execute_machine,sourceFollow.2.1]
    bv_omega
  have targetEnd : (Word.execute incTarget.toList target).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*coordinate 76) := by
    rw [execute_machine,targetFollow.2.1,loop_coordinates.1]
    bv_omega
  have endpoint : Boundary run (Word.execute incSource.toList source) (Word.execute incTarget.toList target) :=
    ⟨nextHeap,Or.inl ⟨76,by omega,(loop_live 76 (by simp)).2,sourceEnd,targetEnd,data⟩⟩
  have emission : emitted 88 = incTarget.toList := by decide +kernel
  have sourceList : incSource.toList = ([0,1,2] : List Nat).map (codeAt incSource) := by decide +kernel
  have projection : project incSource.toList source = emitted 88 := by
    rw [sourceList]
    exact pinned_source_projection incSource 88 3 incSource_pin (by omega) [1,2]
      (by intro offset member; simp only [List.mem_cons,List.not_mem_nil,or_false] at member; omega)
      source _ sourceBase sourceFollow.1
      (by intro offset member; simp only [List.mem_cons,List.not_mem_nil,or_false] at member; rcases member with rfl | rfl <;> decide +kernel)
  have head : incSource.toList = Certificate.source 88::[Certificate.source 89,Certificate.source 90] := by decide +kernel
  apply defer_segment run 88 source target [Certificate.source 89,Certificate.source 90]
    (sourceIndex_of_pc source 88 normal.bound (by rw [sourceBase]; exact normal.sourcePC))
  · rw [←head]; exact sourceLocated
  · rw [←head]; exact projection
  · rw [emission]; exact targetLocated
  · rw [emission]
    rw [head] at endpoint
    exact endpoint

end SShape.Split.Control
