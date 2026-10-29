import STune.Split.Vacuity
import SClean.Split.ExampleRun

/-! [inferred] Exercise all four conclusions on an explicit empty-input Run.
The source instruction list is the existing checked clean empty-input trace;
no universal tune row is assumed, and target execution is kernel-reduced.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — concrete positive check of the frozen interfaces.
-/
namespace STune.Split.ExampleRun
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem overlay_absorb (base : Addr) (memory : Mem) :
    Overlay SClean.cleanImage.toArtifact base (Overlay tunedImage.toArtifact base memory) =
      Overlay SClean.cleanImage.toArtifact base memory := by
  funext address
  unfold Overlay
  change (if base.toNat ≤ address.toNat ∧ address.toNat < base.toNat+4*SClean.cleanImage.words.length then _ else _) = _
  rw [Reference.extent_equal]
  split <;> simp_all

theorem source_same : Reference.state Vacuity.input Vacuity.target = SClean.Split.Vacuity.target := by
  dsimp only [Reference.state,Reference.raw,Vacuity.target,Vacuity.raw,FragmentV1Machine.lift,
    SClean.Split.Vacuity.target,SClean.Split.Vacuity.raw]
  rw [overlay_absorb]
  rfl

abbrev old := SClean.Split.ExampleRun.run

def instructions : List Arm64.Instr := old.cleaned

def run : Run := {
  a := Vacuity.input
  memory := Vacuity.target.machine.mem
  target := Vacuity.target
  observation := old.observation
  instructions := instructions
  contract := Vacuity.contract
  machine := Vacuity.machine
  entry := Vacuity.entry
  located := by rw [source_same]; exact SClean.Split.ExampleRun.control.1
  safe := by rw [source_same]; exact SClean.Split.ExampleRun.safety
  returned := by rw [source_same]; exact SClean.Split.ExampleRun.control.2
  observed := by
    rw [source_same]
    exact SClean.EndpointObservation.machine old.a old.base old.sourceFinal old.targetFinal
      SClean.Split.ExampleRun.values.1 SClean.Split.ExampleRun.memory.1 SClean.Split.ExampleRun.memory.2
      old.observation old.observed
  abi := by
    rw [source_same]
    exact SClean.EndpointABI.frame old.a old.base old.target old.sourceFinal old.cleaned old.entry
      SClean.Split.ExampleRun.control.1 old.abi SClean.Split.ExampleRun.values.2.2 SClean.Split.ExampleRun.values.2.1 }

private instance accessDecision (state : FragmentV1Machine.State) (event : Lower.Access) :
    Decidable (FragmentV1Machine.AccessAllowed state event) := by
  unfold FragmentV1Machine.AccessAllowed Region.NoWrap
  infer_instance

private instance safeDecision : (instructions : List Arm64.Instr) →
    (state : FragmentV1Machine.State) → Decidable (Word.Safe instructions state)
  | [], _ => isTrue trivial
  | instruction::rest, state => by
    letI := safeDecision rest (Word.exec instruction state)
    unfold Word.Safe
    infer_instance

private def locatedCheck (image : Image) : List Arm64.Instr → FragmentV1Machine.State → Bool
  | [], _ => true
  | instruction::rest, state =>
    let index := sourceIndex state
    decide (index < image.intentions.length) && decide (image.intentions[index]? = some instruction) &&
      decide (state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*index)) &&
      locatedCheck image rest (Word.exec instruction state)

private theorem located_of_check (image : Image) (instructions : List Arm64.Instr)
    (state : FragmentV1Machine.State) (checked : locatedCheck image instructions state = true) :
    Word.Located image instructions state := by
  induction instructions generalizing state with
  | nil => trivial
  | cons instruction rest ih =>
    simp only [locatedCheck,Bool.and_eq_true,decide_eq_true_eq] at checked
    exact ⟨⟨sourceIndex state,checked.1.1.1,checked.1.1.2,checked.1.2⟩,ih _ checked.2⟩

theorem control : Word.Located tunedImage run.tuned run.target ∧
    run.targetFinal.machine.pc = run.target.entry.machine.x 30 := by
  exact ⟨located_of_check _ _ _ (by decide +kernel),by decide +kernel⟩

theorem safety : Word.Safe run.tuned run.target := by decide +kernel

theorem memory : Endpoint.OutputMemory run.a run.sourceFinal run.targetFinal := by
  unfold Endpoint.OutputMemory
  decide +kernel

theorem values :
    (∀ r : Fin 31, r.val ∈ [0,1,2] → run.sourceFinal.machine.x r = run.targetFinal.machine.x r) ∧
    (∀ r : Fin 31, 19 ≤ r.val → r.val < 29 → run.sourceFinal.machine.x r = run.targetFinal.machine.x r) ∧
    run.targetFinal.machine.x 30 = run.target.entry.machine.x 30 := by decide +kernel

#print axioms run
#print axioms control
#print axioms safety
#print axioms memory
#print axioms values
end STune.Split.ExampleRun
