import S4Shape.V2.Local
import S4Shape.V2.Boundary
import S4Shape.Assembly
import S4Shape.V2.Root.ProgressEntry

-- @ref LLP 0002.003#115-for-ccheever — instantiate concrete composition on exactly the same frozen entry.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxHeartbeats 4000000

def EntryTransport : Prop :=
  ∀ a m, InputContract shapeProgram a m →
    ∃ c d, RootPre a c ∧ entryStart lexerS3 a m = .ok c ∧
      entryStart shapeProgram a m = .ok d ∧ c.state.mem = m ∧ d.state.mem = m ∧
      Nonempty (EntryPair LaserFragment.fn_935 shapeRoot (Public a) c d) ∧ PoolsReady a d

private theorem paired_completion (entries : EntryTransport) (root : RootRefines)
    (a : EntryInput) (m : Mem) (hc : InputContract shapeProgram a m) :
    ∃ c d nf nv rf rv observation,
      entryStart lexerS3 a m = .ok c ∧ entryStart shapeProgram a m = .ok d ∧
      run lexerS3 nf c = rf ∧ run shapeProgram nv d = rv ∧
      observeResult a rf = some observation ∧ observeResult a rv = some observation ∧
      AccessSafe lexerS3 a nf c ∧ AccessSafe shapeProgram a nv d ∧
      ImmutablePreserved lexerS3 a c.state.mem rf.config.state.mem ∧
      ImmutablePreserved shapeProgram a d.state.mem rv.config.state.mem := by
  obtain ⟨c,d,pre,startF,startV,memF,memV,⟨pair⟩,pools⟩ := entries a m hc
  have same : FragmentV1Machine.SameCaller lexerS3 a a c.state.mem d.state.mem :=
    ⟨rfl,rfl,rfl,rfl,rfl,rfl,by intros; rw [memF,memV]⟩
  have contractV : InputContract shapeProgram a d.state.mem := by rw [memV]; exact hc
  obtain ⟨vs,rf,rv,nf,nv,o,runF,runV,_returnF,_returnV,observedF,observedV,safeF,safeV,immutableF,immutableV,_exits⟩ :=
    root a a c d pre pair same contractV pools (RootProgress.started_of_entry a m d startV).1
  exact ⟨c,d,nf,nv,rf,rv,o,startF,startV,runF,runV,observedF,observedV,
    safeF,safeV,immutableF,immutableV⟩

/-- Completion is supplied without any run premise. Determinism then identifies
any successful V2 observation with the paired frozen observation. -/
theorem substitution_and_composition (entries : EntryTransport) (root : RootRefines) :
    SourceComplete shapeProgram ∧ SameEntryObservation := by
  constructor
  · intro a m hc
    obtain ⟨c,d,nf,nv,rf,rv,o,_startF,startV,_runF,runV,
      _observedF,observedV,_safeF,safeV,_immutableF,immutableV⟩ := paired_completion entries root a m hc
    exact ⟨d,nv,rv,o,startV,runV,observedV,safeV,immutableV⟩
  · intro a m ir fuel result observation hc start run observed
    obtain ⟨c,d,nf,nv,rf,rv,o,startF,startV,runF,runV,
      observedF,observedV,safeF,_safeV,immutableF,_immutableV⟩ := paired_completion entries root a m hc
    have initial : d = ir := Except.ok.inj (startV.symm.trans start)
    subst ir
    have completed : ∀ k, observeResult a (Showcase.FragmentV1.run shapeProgram k d) ≠ none →
        (Showcase.FragmentV1.run shapeProgram k d).outcome ≠ .exhausted := by
      intro k success exhausted
      simp [observeResult,exhausted] at success
    have completeV : (Showcase.FragmentV1.run shapeProgram nv d).outcome ≠ .exhausted :=
      completed nv (by rw [runV,observedV]; simp)
    have completeR : (Showcase.FragmentV1.run shapeProgram fuel d).outcome ≠ .exhausted :=
      completed fuel (by rw [run,observed]; simp)
    have results : rv = result := by
      by_cases bound : nv ≤ fuel
      · have eq := fuel_monotone shapeProgram nv fuel d bound completeV
        rw [runV,run] at eq
        exact eq.symm
      · have eq := fuel_monotone shapeProgram fuel nv d (by omega) completeR
        rw [runV,run] at eq
        exact eq
    have observations : o = observation := Option.some.inj (observedV.symm.trans (results.symm ▸ observed))
    rw [observations] at observedF
    exact ⟨c,nf,rf,startF,runF,observedF,safeF,immutableF⟩

#print axioms substitution_and_composition
end S4Shape.V2
