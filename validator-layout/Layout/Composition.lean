import Layout.Simulation

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] expose every conjunct required by the existing Refines statement.
namespace Layout
open Validator Showcase.FragmentV1
namespace Composition
abbrev MachineState := FragmentV1Machine.State
abbrev Artifact := FragmentV1Machine.Artifact

/-- Source evidence kept separate because the image extent and pool addresses
are part of EntryInput, and the two initial code memories contain different bytes. -/
def SourceResult (p : Program) (a : EntryInput) (ir : Config) (o : Observation) : Prop :=
  ∃ n result, run p n ir = result ∧ observeResult a result = some o ∧
    AccessSafe p a n ir ∧ ImmutablePreserved p a ir.state.mem result.config.state.mem

def Completes (image : Artifact) (a : EntryInput) (initial : MachineState)
    (o : Observation) : Prop :=
  ∃ n final, FragmentV1Machine.run n initial = some final ∧
    image.model.normalReturn final ∧ image.model.observation a final = some o ∧
    image.model.dataSafe a n initial ∧ image.model.fetchedPCsValid n initial ∧
    image.model.externalReturnOnlyAtCompletion n initial ∧ image.model.spConstant n initial ∧
    image.model.linkRestored initial final ∧ image.model.immutablePreserved a initial final ∧
    FragmentV1Machine.ABIFrame initial.machine final.machine ∧
    FragmentV1Machine.ReservedConstant n initial

/-- Determinism plus the first-external-return monitor gives uniqueness of the
complete fuel and state, even though the machine's run is exact-fuel. -/
theorem completion_unique (image : Artifact) (initial : MachineState)
    (n m : Nat) (s t : MachineState)
    (hs : FragmentV1Machine.run n initial = some s)
    (ht : FragmentV1Machine.run m initial = some t)
    (hn : FragmentV1Machine.ExternalReturnOnlyAtCompletion image.words n initial)
    (hm : FragmentV1Machine.ExternalReturnOnlyAtCompletion image.words m initial) :
    n = m ∧ s = t := by
  have rawN : Arm64.run n initial.machine = some s.machine := by
    have h := congrArg (Option.map FragmentV1Machine.State.machine) hs
    exact (FragmentV1Machine.run_projection n initial).symm.trans h
  have rawM : Arm64.run m initial.machine = some t.machine := by
    have h := congrArg (Option.map FragmentV1Machine.State.machine) ht
    exact (FragmentV1Machine.run_projection m initial).symm.trans h
  have eq : n = m := by
    rcases Nat.lt_trichotomy n m with h | h | h
    · exact False.elim ((hn n (by omega) s.machine rawN).2 rfl |>.2.2
        ((hm n (by omega) s.machine rawN).1 h))
    · exact h
    · exact False.elim ((hm m (by omega) t.machine rawM).2 rfl |>.2.2
        ((hn m (by omega) t.machine rawM).1 h))
  subst m
  exact ⟨rfl,Option.some.inj (hs.symm.trans ht)⟩

theorem of_completions (p : Program) (image : Artifact)
    (program : ProgramContract p) (compatible : FragmentV1Machine.Compatible image p)
    (coverage : FragmentV1Machine.Coverage p image)
    (complete : ∀ a m initial, InputContract p a m →
      MachineEntry p image.model.mem image.model.initialized image.model.reg a m initial →
      FragmentV1Machine.ArtifactEntryFor p image a initial →
      ∃ ir o, entryStart p a m = .ok ir ∧ SourceResult p a ir o ∧ Completes image a initial o) :
    Refines p image := by
  refine ⟨program,compatible,coverage,?_⟩
  intro a m initial hc he ha
  obtain ⟨ir,o,start,⟨irFuel,result,hr,ho,safe,immutable⟩,
    ⟨fuel,final,ran,normal,observation,data,fetch,external,stack,link,unchanged,abi,reserved⟩⟩ :=
      complete a m initial hc he ha
  refine ⟨ir,start,?_,?_⟩
  · exact ⟨ha.extent,ha.placed,irFuel,fuel,result,final,o,
      hr,ho,ran,normal,observation,safe,immutable,data,fetch,external,stack,link,unchanged⟩
  · intro n t ht hx
    obtain ⟨rfl,rfl⟩ := completion_unique image initial fuel n final t ran ht external hx
    exact ⟨abi,reserved⟩

/-- A pairing is allowed to change only what its explicit source and machine
transport proofs justify. No equality of relocated code memories is assumed. -/
structure EntryPair (p : Program) (old new : Artifact)
    (a : EntryInput) (m : Mem) (initial : MachineState) where
  oldInput : EntryInput
  oldMem : Mem
  oldInitial : MachineState
  contract : InputContract p oldInput oldMem
  entry : MachineEntry p old.model.mem old.model.initialized old.model.reg oldInput oldMem oldInitial
  artifact : FragmentV1Machine.ArtifactEntryFor p old oldInput oldInitial
  source : ∀ ir o, entryStart p oldInput oldMem = .ok ir → SourceResult p oldInput ir o →
    ∃ ir', entryStart p a m = .ok ir' ∧ SourceResult p a ir' o
  machine : ∀ o, Completes old oldInput oldInitial o → Completes new a initial o

structure Transfer (p : Program) (old new : Artifact) : Prop where
  compatible : FragmentV1Machine.Compatible new p
  coverage : FragmentV1Machine.Coverage p new
  entries : ∀ a m initial, InputContract p a m →
    MachineEntry p new.model.mem new.model.initialized new.model.reg a m initial →
    FragmentV1Machine.ArtifactEntryFor p new a initial → Nonempty (EntryPair p old new a m initial)

/-- This is the exact composition boundary. Constructing Transfer from accepted
layout words, with an adequate address discipline, remains the pilot's open proof. -/
theorem refines_of_transfer (p : Program) (old new : Artifact)
    (proved : Refines p old) (transfer : Transfer p old new) : Refines p new := by
  apply of_completions p new proved.1 transfer.compatible transfer.coverage
  intro a m initial hc he ha
  obtain ⟨pair⟩ := transfer.entries a m initial hc he ha
  obtain ⟨ir,start,point,abi⟩ := proved.2.2.2 pair.oldInput pair.oldMem pair.oldInitial
    pair.contract pair.entry pair.artifact
  obtain ⟨extent,placed,irFuel,fuel,result,final,o,
    hr,ho,ran,normal,observation,safe,immutable,data,fetch,external,stack,link,unchanged⟩ := point
  have source : SourceResult p pair.oldInput ir o := ⟨irFuel,result,hr,ho,safe,immutable⟩
  obtain ⟨ir',start',source'⟩ := pair.source ir o start source
  have finished : Completes old pair.oldInput pair.oldInitial o :=
    ⟨fuel,final,ran,normal,observation,data,fetch,external,stack,link,unchanged,
      (abi fuel final ran external).1,(abi fuel final ran external).2⟩
  exact ⟨ir',o,start',source',pair.machine o finished⟩

end Composition
end Layout
