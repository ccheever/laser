import SShape.Split.Control.ScalarFacts
import SShape.Split.Control.Sequential

/-! [inferred] Every ordinary scalar instruction is identical on both sides.
Its real live inputs suffice for equality of all demanded outputs; semantic
reserved-state preservation and code-origin framing complete the heap step.
-- @ref LLP 0002.003#34-producers — replay actual ordinary scalar instructions.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem supported_nonStoring (instruction : Instr) (eligible : SPromote.PureSound.supported instruction = true) :
    nonStoring instruction = true := by
  cases instruction <;> simp only [SPromote.PureSound.supported] at eligible <;> first | contradiction | rfl

 theorem row_scalar (run : Run) (index : Nat) (source target : FragmentV1Machine.State)
    (heap : Heap run source target) (normal : Normal run index source target) (ordinary : ordinary index = true)
    (eligible : SPromote.PureSound.supported (Certificate.source index) = true) :
    Boundary run (Word.exec (Certificate.source index) source) (Word.exec (Certificate.target (point index)) target) := by
  have facts := ordinary_facts index normal.bound ordinary
  have equal : Certificate.target (point index) = Certificate.source index :=
    facts.2.2.2.trans (scalar_relocated index eligible)
  rw [equal]
  obtain ⟨summary,effect,inputs,noLink⟩ := scalar_parts index normal.bound ordinary eligible
  have actualEffects := scalar_actual_effects index ordinary eligible summary effect
  have successor := scalar_successor index normal.bound ordinary eligible
  have leftLocated := source_singleton run index source target heap normal
  have rightLocated := ordinary_target_located run index source target heap normal ordinary
  rw [equal] at rightLocated
  have noStores := supported_nonStoring (Certificate.source index) eligible
  have nextHeap : Heap run (Word.exec (Certificate.source index) source) (Word.exec (Certificate.source index) target) := by
    apply no_stores_heap run source target heap [Certificate.source index] [Certificate.source index] leftLocated rightLocated
      (by intro instruction member; cases List.mem_singleton.mp member; exact noStores)
      (by intro instruction member; cases List.mem_singleton.mp member; exact noStores)
    change ReturnOrigin run ((Arm64.exec (Certificate.source index) source.machine).x 30)
      ((Arm64.exec (Certificate.source index) target.machine).x 30)
    rw [STune.Split.Control.scalar_link _ summary eligible effect noLink source.machine,
      STune.Split.Control.scalar_link _ summary eligible effect noLink target.machine]
    exact heap.link
  have data := pure_agree (Certificate.source index) summary effect eligible (live index) (live (index+1))
    source.machine target.machine normal.data heap.stack
    (by
      intro q member
      have key := inputs q member
      apply checked_inputs index normal.bound q ?_ key
      rw [actualEffects]
      exact List.mem_filter.mpr ⟨member,by simp only [decide_eq_true_eq]; omega⟩)
    (by
      intro q member absent
      apply checked_carried index normal.bound (index+1) successor.2 q member
      rw [actualEffects]
      intro written
      exact absent (List.mem_filter.mp written).1)
  have sequential := STune.Split.Control.scalar_sequential (Certificate.source index) eligible
  exact sequential_boundary run index source target _ _ normal ordinary nextHeap successor.2 facts.2.2.1
    (Recipe.sequential_pc _ source.machine sequential) (Recipe.sequential_pc _ target.machine sequential) data

end SShape.Split.Control
