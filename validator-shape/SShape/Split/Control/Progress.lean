import SShape.Split.Control.Ordinary
import SShape.Split.Control.NewlineByte
import SShape.Split.Control.NewlineInc

/-! [inferred] Every boundary is either an ordinary retained instruction,
a complete pure CFG entry, or one of the three real newline emission points.
-- @ref LLP 0002.003#34-producers — cover all actual returning source trace heads.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem macro_starts_checked : proposal.macros.toList.all
    (fun m => decide (m.start = 3362 ∨ m.start = 3390 ∨ m.start = 1844 ∨ m.start = 3934)) = true := by decide +kernel

 theorem macro_start (index : Nat) (present : (macroEntry index).isSome = true) :
    index = 3362 ∨ index = 3390 ∨ index = 1844 ∨ index = 3934 := by
  cases found : macroEntry index with
  | none => simp [found] at present
  | some m =>
    have member := Array.mem_of_find?_eq_some found
    have starts := of_decide_eq_true (List.all_eq_true.mp macro_starts_checked m (by simpa using member))
    have current : m.start = index := by simpa only [beq_iff_eq] using Array.find?_some found
    omega

 theorem special_boundary (index : Nat) (atBoundary : boundary index = true) (ordinary : ordinary index = false) :
    index = 76 ∨ index = 80 ∨ index = 88 ∨ index = 3362 ∨ index = 3390 ∨ index = 1844 ∨ index = 3934 := by
  simp only [boundary,ordinary,Bool.false_or,Bool.or_eq_true,decide_eq_true_eq] at atBoundary
  rcases atBoundary with loop | pure
  · omega
  · have starts := macro_start index pure
    omega

 theorem progress (run : Run) (instruction : Instr) (rest : List Instr) (source target : FragmentV1Machine.State)
    (related : Boundary run source target) (history : History run (instruction::rest) source)
    (located : Word.Located STune.tunedImage (instruction::rest) source) (safe : Word.Safe (instruction::rest) source) :
    Word.Located shapedImage (emitted (sourceIndex source)) target ∧
      Deferred (Boundary run) (Word.exec instruction source) (Word.execute (emitted (sourceIndex source)) target) := by
  rcases related.route with ⟨index,normal⟩ | finished
  · have actual := source_current run source related.heap.sourceEntry index normal.bound normal.sourcePC instruction located.1
    subst instruction
    have sourceBase : source.entry.input.imageBase = run.a.imageBase := by rw [related.heap.sourceEntry]; rfl
    have indexAt := sourceIndex_of_pc source index normal.bound (by rw [sourceBase]; exact normal.sourcePC)
    rw [indexAt]
    cases ordinary : ordinary index with
    | true => exact ordinary_step run index source target related.heap normal ordinary _ rest history rfl safe.1
    | false =>
      have special := special_boundary index normal.boundary ordinary
      rcases special with rfl | rfl | rfl | rfl | rfl | rfl | rfl
      · exact newline_guard run source target related.heap normal
      · exact newline_byte run source target related.heap normal rest history located
      · exact newline_inc run source target related.heap normal
      · exact pure_step replay0 run source target related.heap normal
      · exact pure_step replay1 run source target related.heap normal
      · exact pure_step replay2 run source target related.heap normal
      · exact pure_step replay3 run source target related.heap normal
  · exact False.elim (host_unlocated run source related.heap.sourceEntry finished.1 instruction located.1)

end SShape.Split.Control
