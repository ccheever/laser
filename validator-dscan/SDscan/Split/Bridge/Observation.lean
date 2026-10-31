import SDscan.Split.Bridge.Statements
import SDscan.Split.HelperIdent.Proof
import SPromote.CompletionUnique

/-! [inferred] Helper's closed row identifies Inline's source observation.
This removes the need to construct a second image-1 shadow execution.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — compare completions only at their actual identical initial state.
-/
namespace SDscan.Split.Bridge
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false

theorem completion_observation_unique (image : Image) (a : EntryInput)
    (initial : FragmentV1Machine.State) (left right : Observation)
    (first : MachineCompletion image a initial left)
    (second : MachineCompletion image a initial right) : left = right := by
  obtain ⟨n,s,ran,_,observed,_,_,external,_⟩ := first
  obtain ⟨m,t,ran',_,observed',_,_,external',_⟩ := second
  obtain ⟨_,equal⟩ := SPromote.CompletionUnique.equal image.words initial n m s t ran ran' external external'
  subst t
  exact Option.some.inj (observed.symm.trans observed')

theorem inline_observation (run : Run 1) (observation : Observation)
    (shape : MachineCompletion (before 0) run.a
      (scalarInitial 2 run.a run.target) observation) : observation = run.observation := by
  let initial := Reference.state 1 run.a run.target
  let prior : Run 0 := {
    a := run.a
    memory := initial.machine.mem
    target := initial
    observation := observation
    contract := Reference.admitted 1 run.a run.memory run.target run.contract run.machine run.entry
    machine := Reference.machine 1 run.a run.memory run.target run.machine
    entry := Reference.artifact 1 run.a run.target run.entry
    sourceCompletion := shape }
  exact completion_observation_unique (before 1) run.a initial observation run.observation
    (HelperIdent.proof prior) run.sourceCompletion

#print axioms inline_observation
end SDscan.Split.Bridge
