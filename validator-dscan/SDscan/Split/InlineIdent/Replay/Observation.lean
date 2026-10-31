import SDscan.Split.InlineIdent.Replay.Memory
import Validator.Lower.FragmentV1.Continuations

/-! [inferred] A returning encoded shadow path has the supplied completion's observation.
This compares one actual encoded run; it does not assert data safety for the shadow path.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — distinguish an observation comparison from a full completion.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false

theorem replay_observation_unique (image : Image) (a : EntryInput) (s : FragmentV1Machine.State)
    (code : List Instr) (observation expected : Observation)
    (decoded : Word.Decodes code s) (inCode : Word.InCode image.toArtifact code s)
    (returned : (Word.execute code s).machine.pc = s.entry.machine.x 30)
    (aligned : (s.entry.machine.x 30).toNat%4 = 0)
    (outside : ¬InsideImage image.words s.entry.input.imageBase (s.entry.machine.x 30))
    (observed : image.machine.observation a (Word.execute code s) = some observation)
    (completed : MachineCompletion image a s expected) : observation = expected := by
  obtain ⟨m,u,actualRun,_normal,actualObservation,_safe,_fetched,actualExit,_rest⟩ := completed
  have pathRun := Word.run_of_decodes code s decoded
  have pathExit := Word.externalReturn image.toArtifact code s decoded inCode returned aligned outside
  have pathRaw := Word.raw_run code s decoded
  have actualRaw : Arm64.run m s.machine = some u.machine := by
    have projected := congrArg (Option.map FragmentV1Machine.State.machine) actualRun
    exact (FragmentV1Machine.run_projection m s).symm.trans projected
  have sameFuel : code.length = m := by
    rcases Nat.lt_trichotomy code.length m with shorter | equal | longer
    · exact False.elim ((pathExit code.length (by omega) (Word.execute code s).machine pathRaw).2 rfl |>.2.2
        ((actualExit code.length (by omega) (Word.execute code s).machine pathRaw).1 shorter))
    · exact equal
    · exact False.elim ((actualExit m (by omega) u.machine actualRaw).2 rfl |>.2.2
        ((pathExit m (by omega) u.machine actualRaw).1 longer))
  subst m
  have sameFinal : Word.execute code s = u := Option.some.inj (pathRun.symm.trans actualRun)
  rw [sameFinal] at observed
  exact Option.some.inj (observed.symm.trans actualObservation)

#print axioms replay_observation_unique
end SDscan.Split.InlineIdent
