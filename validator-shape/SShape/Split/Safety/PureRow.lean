import SShape.Split.Safety.One

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — replay unchanged scalar instructions with their actual live dependencies.
namespace SShape.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.data Certificate.proposal STune.bundle bundle

theorem pure_fields (instruction : Instr) (supported : SPromote.PureSound.supported instruction = true)
    (form : Local.form instruction = true) :
    ∃ summary, SPromote.Static.effects instruction = some summary ∧
      ∀ q ∈ summary.uses++summary.definitions, q < 34 ∧ q ≠ 30 := by
  cases instruction <;> simp only [SPromote.PureSound.supported] at supported <;> first | contradiction | skip
  all_goals
    simp only [Local.form,SPromote.PureSound.supported,Bool.true_and] at form
    cases effect : SPromote.Static.effects _ with
    | none => rw [effect] at form; contradiction
    | some summary =>
      rw [effect] at form
      exact ⟨summary,rfl,fun q member => of_decide_eq_true (List.all_eq_true.mp form q member)⟩

theorem pure_link_frame (instruction : Instr) (supported : SPromote.PureSound.supported instruction = true)
    (form : Local.form instruction = true) (state : Arm64.State) :
    (Arm64.exec instruction state).x 30 = state.x 30 := by
  obtain ⟨summary,effect,valid⟩ := pure_fields instruction supported form
  exact STune.Split.Control.scalar_link instruction summary supported effect
    (fun member => (valid 30 (List.mem_append_right _ member)).2 rfl) state

theorem pure_relocated (i : Nat) (supported : SPromote.PureSound.supported (Certificate.source i) = true) :
    Checker.relocated i = Certificate.source i := by
  generalize actual : Certificate.source i = instruction at supported ⊢
  unfold Checker.relocated
  rw [actual]
  cases instruction <;> simp only [SPromote.PureSound.supported] at supported <;> first | contradiction | rfl

theorem one_pure (run : Run) (i : Nat) (source target : FragmentV1Machine.State)
    (bound : i < 4419) (normal : Normal i) (related : Related run i source target)
    (supported : SPromote.PureSound.supported (Certificate.source i) = true) : One run i source target := by
  have same := pure_relocated i supported
  have noStores := STune.Split.Control.scalar_no_stores (Certificate.source i) supported
  have link : ReturnOrigin run ((Word.exec (Certificate.source i) source).machine.x 30)
      ((Word.exec (Certificate.source i) target).machine.x 30) := by
    change ReturnOrigin run ((Arm64.exec (Certificate.source i) source.machine).x 30)
      ((Arm64.exec (Certificate.source i) target.machine).x 30)
    rw [pure_link_frame _ supported (Local.form_checked i bound),pure_link_frame _ supported (Local.form_checked i bound)]
    exact related.heap.link
  have heap := heap_no_stores run source target (Certificate.source i) (Certificate.source i) related.heap
    (source_reserved i bound) (source_reserved i bound) (noStores source.machine) (noStores target.machine) link
  refine ⟨?_,?_,?_⟩
  · rw [same]
    intro event member
    generalize actual : Certificate.source i = instruction at supported member
    cases instruction <;> simp only [SPromote.PureSound.supported] at supported <;> first | contradiction | (simp [Lower.accesses] at member)
  · simpa only [same] using heap
  · intro j nextBound pc
    have sourceSeq := STune.Split.Control.scalar_sequential _ supported
    have next := sequential_next run i j source target bound nextBound normal related sourceSeq (same ▸ sourceSeq) pc
    refine ⟨next.1,?_,?_,pc,next.2⟩
    · simpa only [same] using heap
    · simpa only [same,Word.exec] using pure_values run i j source target bound next.1 related supported

end SShape.Split.Safety
