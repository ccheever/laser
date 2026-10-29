import SShape.Split.Safety.Regions

/-!
[inferred] A small independently located CFG path is a prefix of the actual
returning source path. This connects local macro execution to the frozen
source projection without evaluating a whole computed source trace.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — compose literal local paths with arbitrary actual runs.
-/
namespace SShape.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem located_prefix (image : Image) (host : Addr) (left right : List Instr) (state : FragmentV1Machine.State)
    (small : 4*image.intentions.length < 2^64)
    (outside : ∀ i, i < image.intentions.length → state.entry.input.imageBase+BitVec.ofNat 64 (4*i) ≠ host)
    (leftLocated : Word.Located image left state) (rightLocated : Word.Located image right state)
    (returned : (Word.execute right state).machine.pc = host) : ∃ rest, right = left++rest := by
  induction left generalizing right state with
  | nil => exact ⟨right,rfl⟩
  | cons instruction tail ih =>
    cases right with
    | nil =>
      obtain ⟨i,bound,_actual,pc⟩ := leftLocated.1
      exact False.elim (outside i bound (pc.symm.trans returned))
    | cons other rest =>
      have same := SPromote.LinearUpgrade.instruction_unique image state instruction other small leftLocated.1 rightLocated.1
      subst other
      obtain ⟨suffix,equal⟩ := ih rest (Word.exec instruction state) outside leftLocated.2 rightLocated.2 returned
      exact ⟨suffix,by rw [equal]; rfl⟩

theorem source_outside (run : Run) (index : Nat) (bound : index < STune.tunedImage.intentions.length) :
    run.a.imageBase+BitVec.ofNat 64 (4*index) ≠ run.target.entry.machine.x 30 := by
  have entry := Reference.artifact run.a run.target run.entry
  have inside := Word.codePC_index lexerS3 STune.tunedImage run.a STune.tuned_placement entry.aligned
    (by rw [←entry.extent]; exact entry.noWrap) index bound
  intro equal
  rw [equal] at inside
  have host : run.target.entry.machine.x 30 = run.target.machine.x 30 := by rw [run.entry.canonical]; rfl
  rw [host] at inside
  exact entry.returnOutside inside.2.1

theorem initial_related (run : Run) : Related run 0 (Reference.state run.a run.target) run.target := by
  refine ⟨initial_heap run,⟨fun _ _ => rfl,fun _ => rfl⟩,?_,?_⟩
  · change run.target.machine.pc = _
    have pc := run.entry.pc
    simpa [shapedImage] using pc
  · rw [MacroChecks.point_start]
    have pc := run.entry.pc
    simpa [shapedImage] using pc

end SShape.Split.Safety
