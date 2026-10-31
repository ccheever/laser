import SDscan.Split.Line.BaselineStore
import SDscan.Split.Line.BaselineSegments

/-! [inferred] Every indirect store on the actual independently proved
shaped path protects the root descriptor, root length and saved links.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — export store provenance at every concrete predecessor prefix.
-/
namespace SDscan.Split.Line.Baseline
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SShape.Split.Memory
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem execute_stores (run : SShape.Run) (head remaining : List Instr) (target : FragmentV1Machine.State)
    (split : run.instructions = head++remaining) (i : Nat) (bound : i < 4419)
    (outside : Demand.interior i = false) (pair : Machine run i (Trace.stateAt run head) target) :
    Stores run.a (SShape.project remaining (Trace.stateAt run head)) target := by
  cases hRemaining : remaining with
  | nil => trivial
  | cons word rest =>
    rw [hRemaining] at split
    by_cases special : Demand.special i = true
    · obtain ⟨certified⟩ := segment_domain run head (word::rest) target split i bound outside special pair
      let piece := certified.segment
      have sourceEq : Trace.stateAt run (head++piece.words) = Word.execute piece.words (Trace.stateAt run head) := by
        unfold Trace.stateAt
        rw [Word.execute_append]
      have nextSplit : run.instructions = (head++piece.words)++piece.suffix := by
        rw [piece.split] at split
        simpa only [List.append_assoc] using split
      have ready : Machine run piece.next (Trace.stateAt run (head++piece.words)) (Word.execute piece.emitted target) := by
        rw [sourceEq]
        exact piece.machine
      have result := execute_stores run (head++piece.words) piece.suffix (Word.execute piece.emitted target)
        nextSplit piece.next piece.bound piece.outside ready
      rw [sourceEq] at result
      rw [piece.split,SShape.project_append,piece.projected,stores_append]
      exact ⟨certified.stores,result⟩
    · have normal : Demand.special i = false := Bool.eq_false_of_ne_true special
      have actual := Trace.instruction run head word rest split i bound pair.sourcePC
      subst word
      have first : StorePrimitive run.a (SShape.Checker.relocated i) target := by
        intro size rt rn mode actual nonframe
        exact ordinary_store_scope run head (SShape.Certificate.source i) rest split i bound outside normal target pair
          size rt rn mode actual nonframe
      have emitted := (Demand.ordinary i bound outside normal).2.2
      rw [SShape.project,Trace.index run head i bound pair.sourcePC,emitted,stores_append]
      refine ⟨⟨first,trivial⟩,?_⟩
      change Stores run.a (SShape.project rest (Word.exec (SShape.Certificate.source i) (Trace.stateAt run head)))
        (Word.exec (SShape.Checker.relocated i) target)
      cases hRest : rest with
      | nil => trivial
      | cons next tail =>
        rw [hRest] at split
        obtain ⟨j,nextBound,nextPC⟩ := Trace.next_code run head (SShape.Certificate.source i) next tail split
        have advanced := ordinary_machine run head (SShape.Certificate.source i) (next::tail) split i j bound nextBound outside normal target pair nextPC
        have nextSplit : run.instructions = (head++[SShape.Certificate.source i])++next::tail := by
          simpa only [List.append_assoc,List.singleton_append] using split
        have ready : Machine run j (Trace.stateAt run (head++[SShape.Certificate.source i]))
            (Word.exec (SShape.Checker.relocated i) target) := by
          rw [Trace.snoc]
          exact advanced.1
        have result := execute_stores run (head++[SShape.Certificate.source i]) (next::tail)
          (Word.exec (SShape.Checker.relocated i) target) nextSplit j nextBound advanced.2 ready
        rw [Trace.snoc] at result
        exact result
termination_by remaining.length
decreasing_by
  · change piece.suffix.length < remaining.length
    have current := congrArg List.length hRemaining
    have nonzero : piece.words.length ≠ 0 := fun eq => piece.positive (List.eq_nil_of_length_eq_zero eq)
    have lengths := congrArg List.length piece.split
    simp only [List.length_cons,List.length_append] at lengths current
    omega
  · have current := congrArg List.length hRemaining
    have restLength := congrArg List.length hRest
    simp only [List.length_cons] at current restLength ⊢
    omega

theorem shaped_stores (run : SShape.Run) : Stores run.a run.shaped run.target :=
  execute_stores run [] run.instructions run.target rfl 0 (by decide) (by decide) (Machine.initial run)

#print axioms shaped_stores
end SDscan.Split.Line.Baseline
