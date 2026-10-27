import SInline.Entry
import SInline.RootRows
import SInline.Lowering
import S4Shape.V2.RootMemory.Observation

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — completion, observation, safety and canonical recipe transport all use the same root replay.
namespace SInline
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

 theorem started_of_entry (start : entryStart inlineProgram a m = .ok d) : d.todo = [.stmt inlineRoot.body] := by
   obtain ⟨fn,lookup,_name,_locals,_results,_buffers,todo,_callers,_rest⟩ :=
     Lower.FragmentV1.Simulation.Boundary.entryStart_shape inlineProgram a m d start
   have name : inlineProgram.entry.function = "lex_spans" := rfl
   rw [name,EntryProof.root_exact] at lookup
   cases Except.ok.inj lookup
   exact todo

 theorem paired_completion (row : RootReplay.IndentationScan) (a : EntryInput) (m : Mem)
    (contract : InputContract inlineProgram a m) :
    ∃ c d nf nv rf rv observation,
      entryStart lexerS3 a m = .ok c ∧ entryStart inlineProgram a m = .ok d ∧
      run lexerS3 nf c = rf ∧ run inlineProgram nv d = rv ∧
      observeResult a rf = some observation ∧ observeResult a rv = some observation ∧
      AccessSafe lexerS3 a nf c ∧ AccessSafe inlineProgram a nv d ∧
      ImmutablePreserved lexerS3 a c.state.mem rf.config.state.mem ∧
      ImmutablePreserved inlineProgram a d.state.mem rv.config.state.mem := by
   obtain ⟨c,d,pre,startF,startV,memF,memV,⟨entries⟩,pools⟩ := EntryProof.entry_transport a m contract
   have same : FragmentV1Machine.SameCaller lexerS3 a a c.state.mem d.state.mem :=
     ⟨rfl,rfl,rfl,rfl,rfl,rfl,by intros; rw [memF,memV]⟩
   have contractV : InputContract inlineProgram a d.state.mem := by rw [memV]; exact contract
   have prepared := started_of_entry startV
   obtain ⟨frozen⟩ := S4Shape.V2.RootProgress.frozen_completion a c pre
   obtain ⟨variant⟩ := RootReplay.replay_of_rows (RootReplay.rows_of_indentation row) a a c d pre entries same
     contractV pools prepared frozen.fuel frozen.result frozen.run frozen.returned
   have ready := S4Shape.V2.RootProgress.output_ready_of_replay a a m frozen.result variant.result
     (by rw [←input_contract_eq]; exact contract) same variant.outcome
     (S4Shape.V2.RootProgress.public_initialized_of_equal variant.memory)
     (S4Shape.V2.RootProgress.output_ready_of_observed a frozen.result frozen.observation frozen.observed)
   obtain ⟨observation,observed⟩ := S4Shape.V2.RootProgress.observation_of_output_ready a d.state.mem variant.result
     (RootPath.old_contract contractV) ready
   have equal := result_observation_equal (m := m) (by rw [←input_contract_eq]; exact contract) same
     frozen.result variant.result variant.memory variant.outcome.symm frozen.observation observation frozen.observed observed
   have safe := returned_safe RootPath.bodies_safe
     (RootPath.entry_invariant a a c d pre entries same contractV pools prepared) variant.run (variant.outcome.trans frozen.returned)
   have immutable : ImmutablePreserved inlineProgram a d.state.mem variant.result.config.state.mem := by
     simpa only [ImmutablePreserved,RootPath.regions] using immutable_of_bytes (RootPath.old_contract contractV) variant.bytes
   exact ⟨c,d,frozen.fuel,variant.fuel,frozen.result,variant.result,frozen.observation,
     startF,startV,frozen.run,variant.run,frozen.observed,equal ▸ observed,frozen.safe,safe,frozen.immutable,immutable⟩

 theorem source_transport_of_indentation (row : RootReplay.IndentationScan) :
    SourceComplete inlineProgram ∧ SameEntryObservation := by
   constructor
   · intro a m contract
     obtain ⟨c,d,nf,nv,rf,rv,o,_startF,startV,_runF,runV,_observedF,observedV,_safeF,safeV,_immutableF,immutableV⟩ :=
       paired_completion row a m contract
     exact ⟨d,nv,rv,o,startV,runV,observedV,safeV,immutableV⟩
   · intro a m d fuel result observation contract start executed observed
     obtain ⟨c,initial,nf,nv,rf,rv,o,startF,startV,runF,runV,observedF,observedV,safeF,_safeV,immutableF,_immutableV⟩ :=
       paired_completion row a m contract
     have equalStart : initial = d := Except.ok.inj (startV.symm.trans start)
     subst initial
     have notExhausted : ∀ fuel r, run inlineProgram fuel d = r → observeResult a r ≠ none → r.outcome ≠ .exhausted := by
       intro fuel r _ success exhausted
       simp only [observeResult,exhausted] at success
       exact success rfl
     have equalResult : rv = result := completed_results_equal inlineProgram d nv fuel rv result runV executed
       (notExhausted nv rv runV (by rw [observedV]; simp))
       (notExhausted fuel result executed (by rw [observed]; simp))
     have equalObservation : o = observation := Option.some.inj (observedV.symm.trans (equalResult.symm ▸ observed))
     exact ⟨c,nf,rf,startF,runF,equalObservation ▸ observedF,safeF,immutableF⟩

/-- The single remaining hypothesis is a local source transition. This is not
    the unconditional M3 headline requested by the lane brief. -/
 theorem recipe_refines_of_indentation (row : RootReplay.IndentationScan) :
    Refines lexerS3 inlineRecipeImage.toArtifact := by
   obtain ⟨complete,observations⟩ := source_transport_of_indentation row
   exact recipe_refines_of_source_transport complete observations

#print axioms paired_completion
#print axioms source_transport_of_indentation
#print axioms recipe_refines_of_indentation
end SInline
