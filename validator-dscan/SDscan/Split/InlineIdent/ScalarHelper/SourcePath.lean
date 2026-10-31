import SDscan.Split.InlineIdent.ScalarHelper.Scan
import SDscan.Split.InlineIdent.Origins.AtHelper
import SShape.Split.Safety.Prefix

/-! [inferred] A constructed scalar scan is a literal prefix of the actual shaped execution.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — reuse the source's real safety only after identifying this same path.
-/
namespace SDscan.Split.InlineIdent.ScalarHelper
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem scalar_path_located (indices : List Nat) (s : FragmentV1Machine.State)
    (bounds : ∀ index ∈ indices, index < 4359)
    (follows : Follows scalarGet s.entry.input.imageBase indices s.machine) :
    Word.Located SShape.shapedImage (indices.map scalarGet) s := by
  induction indices generalizing s with
  | nil => trivial
  | cons index rest ih =>
    have bound := bounds index (List.mem_cons_self ..)
    refine ⟨⟨index,by rw [SShape.DecodeFacts.instruction_count]; exact bound,SShape.Lookup.target index bound,follows.1⟩,?_⟩
    apply ih (Word.exec (scalarGet index) s) (fun i member => bounds i (List.mem_cons_of_mem index member))
    simpa only [Word.exec] using follows.2

theorem scalar_actual_segment (old : SShape.Run) (head rest : List Instr)
    (split : old.shaped = head++rest) (indices : List Nat)
    (checked : scalarScanPathCheck indices = true)
    (followed : Follows scalarGet old.a.imageBase indices (Word.execute head old.target).machine) :
    ∃ tail, rest = indices.map scalarGet++tail ∧ Word.Safe (indices.map scalarGet) (Word.execute head old.target) := by
  let current := Word.execute head old.target
  have entryBase : current.entry.input.imageBase = old.a.imageBase := by
    dsimp only [current]
    rw [Word.execute_entry,old.entry.canonical]
    rfl
  have facts := scalar_path_facts indices checked
  have ownLocated : Word.Located SShape.shapedImage (indices.map scalarGet) current :=
    scalar_path_located indices current
      (fun index member => by rcases facts.bounds index member with first | second <;> omega)
      (by rw [entryBase]; exact followed)
  have located := (SShape.Split.Control.proof old).1
  rw [split,Word.located_append] at located
  have returned : (Word.execute rest current).machine.pc = old.target.machine.x 30 := by
    have value := (SShape.Split.Control.proof old).2
    change (Word.execute old.shaped old.target).machine.pc = old.target.entry.machine.x 30 at value
    rw [split,Word.execute_append] at value
    have snapshot : old.target.entry.machine.x 30 = old.target.machine.x 30 := by rw [old.entry.canonical]; rfl
    exact value.trans snapshot
  obtain ⟨tail,tailEq⟩ := SShape.Split.Safety.located_prefix SShape.shapedImage (old.target.machine.x 30)
    (indices.map scalarGet) rest current (by rw [SShape.DecodeFacts.instruction_count]; decide)
    (fun index bound => by
      rw [SShape.DecodeFacts.instruction_count] at bound
      rw [entryBase]
      exact origin_shaped_outside old index bound) ownLocated located.2 returned
  have safe := SShape.Split.Safety.proof old
  rw [split,Word.safe_append,tailEq,Word.safe_append] at safe
  exact ⟨tail,tailEq,safe.2.1⟩

#print axioms scalar_actual_segment
end SDscan.Split.InlineIdent.ScalarHelper
