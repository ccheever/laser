import S4Shape.Assembly
import S4Shape.Entry

-- @ref LLP 0002.003#118-s4-the-route — compose exact local root refinement into totality and frozen observations.
namespace S4Shape
open Validator Showcase.FragmentV1 Lower.FragmentV1

private theorem sameCaller_symm (h : FragmentV1Machine.SameCaller lexerS3 a b m n) :
    FragmentV1Machine.SameCaller lexerS3 b a n m := by
  rcases h with ⟨source,tokens,refs,scratch,length,capacity,bytes⟩
  refine ⟨source.symm,tokens.symm,refs.symm,scratch.symm,length.symm,capacity.symm,?_⟩
  intro r member addr inside
  have regions : (entryRegions lexerS3 a).take 5 = (entryRegions lexerS3 b).take 5 := by
    simp only [entryRegions,List.cons_append,List.nil_append,List.take_succ_cons,List.take_zero,source,tokens,refs,scratch,length,capacity]
  have member' : r ∈ (entryRegions lexerS3 a).take 5 := by rw [regions]; exact member
  exact (bytes r member' addr inside).symm

private theorem completed_results_equal (p : Program) (a : EntryInput) (c : Config)
    (nf nv : Nat) (rf rv : Result) (of ov : Observation)
    (hf : run p nf c = rf) (hv : run p nv c = rv)
    (hof : observeResult a rf = some of) (hov : observeResult a rv = some ov) : rf = rv := by
  have completeF : (run p nf c).outcome ≠ .exhausted := by
    rw [hf]; intro bad; simp [observeResult,bad] at hof
  have completeV : (run p nv c).outcome ≠ .exhausted := by
    rw [hv]; intro bad; simp [observeResult,bad] at hov
  by_cases bound : nf ≤ nv
  · have equal := fuel_monotone p nf nv c bound completeF
    rw [hf,hv] at equal
    exact equal.symm
  · have equal := fuel_monotone p nv nf c (by omega) completeV
    rw [hf,hv] at equal
    exact equal

private theorem paired_completion (entries : EntryTransport) (root : RootRefines)
    (av : EntryInput) (mv : Mem) (hc : InputContract shapeProgram av mv) :
    ∃ af mf c d nf nv rf rv observation,
      FragmentV1Machine.SameCaller lexerS3 af av mf mv ∧ InputContract lexerS3 af mf ∧
      entryStart lexerS3 af mf = .ok c ∧ entryStart shapeProgram av mv = .ok d ∧
      run lexerS3 nf c = rf ∧ run shapeProgram nv d = rv ∧
      observeResult af rf = some observation ∧ observeResult av rv = some observation ∧
      AccessSafe lexerS3 af nf c ∧ AccessSafe shapeProgram av nv d ∧
      ImmutablePreserved lexerS3 af c.state.mem rf.config.state.mem ∧
      ImmutablePreserved shapeProgram av d.state.mem rv.config.state.mem := by
  obtain ⟨af,mf,c,d,pre,hcf,startF,startV,memF,memV,⟨pair⟩,same,tables⟩ := entries av mv hc
  have same' : FragmentV1Machine.SameCaller lexerS3 af av c.state.mem d.state.mem := by
    rw [memF,memV]
    exact same
  have contractV : InputContract shapeProgram av d.state.mem := by rw [memV]; exact hc
  obtain ⟨vs,rf,rv,nf,nv,o,runF,runV,_returnF,_returnV,observedF,observedV,safeF,safeV,immutableF,immutableV,_exits⟩ :=
    root af av c d pre pair same' contractV tables
  exact ⟨af,mf,c,d,nf,nv,rf,rv,o,same,hcf,startF,startV,runF,runV,observedF,observedV,
    safeF,safeV,immutableF,immutableV⟩

/-- The scan/root rows perform local call substitution. This final composition
has no execution premise for totality and handles arbitrary successful V fuel
for frozen observation refinement, using interpreter determinism. -/
theorem substitution_and_composition (entries : EntryTransport) (root : RootRefines) :
    SourceComplete shapeProgram ∧ FrozenObservation lexerS3 shapeProgram := by
  constructor
  · intro a m hc
    obtain ⟨af,mf,c,d,nf,nv,rf,rv,o,_same,_contract,_startF,startV,_runF,runV,
      _observedF,observedV,_safeF,safeV,_immutableF,immutableV⟩ := paired_completion entries root a m hc
    exact ⟨d,nv,rv,o,startV,runV,observedV,safeV,immutableV⟩
  · intro a m ir fuel result observation hc start run observed
    obtain ⟨af,mf,c,d,nf,nv,rf,rv,o,same,contract,startF,startV,runF,runV,
      observedF,observedV,safeF,_safeV,immutableF,_immutableV⟩ := paired_completion entries root a m hc
    have initial : d = ir := Except.ok.inj (startV.symm.trans start)
    subst ir
    have results := completed_results_equal shapeProgram a d nv fuel rv result o observation
      runV run observedV observed
    have observations : o = observation := Option.some.inj (observedV.symm.trans (results.symm ▸ observed))
    rw [observations] at observedF
    exact ⟨af,mf,c,nf,rf,sameCaller_symm same,contract,startF,runF,observedF,safeF,immutableF⟩

#print axioms substitution_and_composition
end S4Shape
