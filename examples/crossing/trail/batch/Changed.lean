-- @ref LLP 0049.017.011#reusing-a-loop-before-linking
-- This second quote leaves the machine schedule unchanged. Its
-- portable loop keeps both sevens instead of cancelling them.
open Laser.Portable

def answer (d : Definition) :=
  let r := fun i => [4096,2,8192,2,0,12288][i]?.getD 0
  (run (fun _ => some 7) 100 (initial r d.params 0) d.body).answer

theorem changedSource :
    Laser.Dispatch.words = ElmLoop.Laser.Dispatch.words ∧
    ArmBlock.Fragment.fits ElmLoop.Trail.writer.words Laser.Dispatch.words = true ∧
    answer ElmLoop.Trail.writer.source = some 8589934592 ∧
    answer primary = some 8589934594 ∧
    ¬ ElmLoop.Trail.matchesBody primary Laser.Dispatch.words := by
  have intended : answer ElmLoop.Trail.writer.source = some 8589934592 := by decide +kernel
  have altered : answer primary = some 8589934594 := by decide +kernel
  refine ⟨rfl,by decide +kernel,intended,altered,?_⟩
  intro same
  rw [same.1,intended] at altered
  contradiction

#print axioms changedSource
