import S4V2R.Lite.Boundary
import S4Shape.Callee.Local
import S4Shape.Assembly

-- @ref LLP 0002.003#115-for-ccheever — instantiate concrete composition on exactly the same frozen entry.
namespace S4V2R.Lite
open S4Shape
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxHeartbeats 4000000

abbrev PoolsReady := Callee.PoolsReady program
abbrev RootRefines := Callee.RootRefines program LaserFragment.fn_935

private theorem started_of_entry (a : EntryInput) (m : Mem) (d : Config)
    (start : entryStart program a m = .ok d) : d.todo = [.stmt LaserFragment.fn_935.body] := by
  obtain ⟨fn,lookup,_name,_locals,_results,_buffers,todo,_rest⟩ :=
    Simulation.Boundary.entryStart_shape program a m d start
  have exactRoot : program.function program.entry.function = .ok LaserFragment.fn_935 :=
    Callee.Lite.root_exact
  cases Except.ok.inj (lookup.symm.trans exactRoot)
  exact todo


def EntryTransport : Prop :=
  ∀ a m, InputContract program a m →
    ∃ c d, RootPre a c ∧ entryStart lexerS3 a m = .ok c ∧
      entryStart program a m = .ok d ∧ c.state.mem = m ∧ d.state.mem = m ∧
      Nonempty (EntryPair LaserFragment.fn_935 LaserFragment.fn_935 (Public a) c d) ∧ PoolsReady a d

private theorem paired_completion (entries : EntryTransport) (root : RootRefines)
    (a : EntryInput) (m : Mem) (hc : InputContract program a m) :
    ∃ c d nf nv rf rv observation,
      entryStart lexerS3 a m = .ok c ∧ entryStart program a m = .ok d ∧
      run lexerS3 nf c = rf ∧ run program nv d = rv ∧
      observeResult a rf = some observation ∧ observeResult a rv = some observation ∧
      AccessSafe lexerS3 a nf c ∧ AccessSafe program a nv d ∧
      ImmutablePreserved lexerS3 a c.state.mem rf.config.state.mem ∧
      ImmutablePreserved program a d.state.mem rv.config.state.mem := by
  obtain ⟨c,d,pre,startF,startV,memF,memV,⟨pair⟩,pools⟩ := entries a m hc
  have same : FragmentV1Machine.SameCaller lexerS3 a a c.state.mem d.state.mem :=
    ⟨rfl,rfl,rfl,rfl,rfl,rfl,by intros; rw [memF,memV]⟩
  have contractV : InputContract program a d.state.mem := by rw [memV]; exact hc
  obtain ⟨vs,rf,rv,nf,nv,o,runF,runV,_returnF,_returnV,observedF,observedV,safeF,safeV,immutableF,immutableV,_exits⟩ :=
    root a a c d pre pair same contractV pools (started_of_entry a m d startV)
  exact ⟨c,d,nf,nv,rf,rv,o,startF,startV,runF,runV,observedF,observedV,
    safeF,safeV,immutableF,immutableV⟩

/-- Completion is supplied without any run premise. Determinism then identifies
any successful V2 observation with the paired frozen observation. -/
theorem substitution_and_composition (entries : EntryTransport) (root : RootRefines) :
    SourceComplete program ∧ SameEntryObservation := by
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
    have completed : ∀ k, observeResult a (Showcase.FragmentV1.run program k d) ≠ none →
        (Showcase.FragmentV1.run program k d).outcome ≠ .exhausted := by
      intro k success exhausted
      simp [observeResult,exhausted] at success
    have completeV : (Showcase.FragmentV1.run program nv d).outcome ≠ .exhausted :=
      completed nv (by rw [runV,observedV]; simp)
    have completeR : (Showcase.FragmentV1.run program fuel d).outcome ≠ .exhausted :=
      completed fuel (by rw [run,observed]; simp)
    have results : rv = result := by
      by_cases bound : nv ≤ fuel
      · have eq := fuel_monotone program nv fuel d bound completeV
        rw [runV,run] at eq
        exact eq.symm
      · have eq := fuel_monotone program fuel nv d (by omega) completeR
        rw [runV,run] at eq
        exact eq
    have observations : o = observation := Option.some.inj (observedV.symm.trans (results.symm ▸ observed))
    rw [observations] at observedF
    exact ⟨c,nf,rf,startF,runF,observedF,safeF,immutableF⟩

#print axioms substitution_and_composition
end S4V2R.Lite
