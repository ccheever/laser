import SShape.Split.Memory.Normal
import SShape.Split.Memory.Segments

/-! [inferred] Follow the actual admitted source list. Ordinary instructions
advance once; each changed region consumes its independently proved real
source prefix. The fixed target projection is never replaced by another run.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve complete output memory along the actual projected trace.
-/
namespace SShape.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem execute_memory (run : Run) (head remaining : List Instr) (target : FragmentV1Machine.State)
    (split : run.instructions = head++remaining) (i : Nat) (bound : i < 4419)
    (outside : Demand.interior i = false) (pair : Machine run i (Trace.stateAt run head) target) :
    Bytes.Related run.a (Word.execute remaining (Trace.stateAt run head))
      (Word.execute (SShape.project remaining (Trace.stateAt run head)) target) := by
  cases hRemaining : remaining with
  | nil => exact pair.bytes
  | cons word rest =>
    rw [hRemaining] at split
    by_cases special : Demand.special i = true
    · obtain ⟨piece⟩ := segment run head (word::rest) target split i bound outside special pair
      have sourceEq : Trace.stateAt run (head++piece.words) = Word.execute piece.words (Trace.stateAt run head) := by
        unfold Trace.stateAt
        rw [Word.execute_append]
      have nextSplit : run.instructions = (head++piece.words)++piece.suffix := by
        rw [piece.split] at split
        simpa only [List.append_assoc] using split
      have ready : Machine run piece.next (Trace.stateAt run (head++piece.words)) (Word.execute piece.emitted target) := by
        rw [sourceEq]
        exact piece.machine
      have result := execute_memory run (head++piece.words) piece.suffix (Word.execute piece.emitted target)
        nextSplit piece.next piece.bound piece.outside ready
      rw [sourceEq] at result
      rw [piece.split,Word.execute_append,SShape.project_append,Word.execute_append,piece.projected]
      exact result
    · have normal : Demand.special i = false := Bool.eq_false_of_ne_true special
      have actual := Trace.instruction run head word rest split i bound pair.sourcePC
      subst word
      have data := ordinary_data run head (Certificate.source i) rest split i bound outside normal target pair
      have emitted := (Demand.ordinary i bound outside normal).2.2
      rw [SShape.project,Trace.index run head i bound pair.sourcePC,emitted,Word.execute_append]
      change Bytes.Related run.a (Word.execute rest (Word.exec (Certificate.source i) (Trace.stateAt run head)))
        (Word.execute (SShape.project rest (Word.exec (Certificate.source i) (Trace.stateAt run head)))
          (Word.exec (Checker.relocated i) target))
      cases hRest : rest with
      | nil => exact data.1
      | cons next tail =>
        rw [hRest] at split
        obtain ⟨j,nextBound,nextPC⟩ := Trace.next_code run head (Certificate.source i) next tail split
        have advanced := ordinary_machine run head (Certificate.source i) (next::tail) split i j bound nextBound outside normal target pair nextPC
        have nextSplit : run.instructions = (head++[Certificate.source i])++next::tail := by
          simpa only [List.append_assoc,List.singleton_append] using split
        have ready : Machine run j (Trace.stateAt run (head++[Certificate.source i])) (Word.exec (Checker.relocated i) target) := by
          rw [Trace.snoc]
          exact advanced.1
        have result := execute_memory run (head++[Certificate.source i]) (next::tail) (Word.exec (Checker.relocated i) target)
          nextSplit j nextBound advanced.2 ready
        rw [Trace.snoc] at result
        exact result
termination_by remaining.length
decreasing_by
  · have current := congrArg List.length hRemaining
    have nonzero : piece.words.length ≠ 0 := fun eq => piece.positive (List.eq_nil_of_length_eq_zero eq)
    have lengths := congrArg List.length piece.split
    simp only [List.length_cons,List.length_append] at lengths current
    omega
  · have current := congrArg List.length hRemaining
    have restLength := congrArg List.length hRest
    simp only [List.length_cons] at current restLength ⊢
    omega

theorem final_memory (run : Run) : Bytes.Related run.a run.sourceFinal run.targetFinal := by
  exact execute_memory run [] run.instructions run.target rfl 0 (by decide) (by decide) (Machine.initial run)

end SShape.Split.Memory
