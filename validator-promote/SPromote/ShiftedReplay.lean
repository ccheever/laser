import SPromote.ShiftedRootEntry
import SInline.Complete

/-!
[inferred] Replay the closed inline root on the shifted source input, keeping
the original caller's frozen execution and checked observation.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — transport source observations across the changed image bytes.
-/
namespace SPromote.ShiftedReplay
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1 FragmentV1Machine
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint SInline
set_option maxRecDepth 32768
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem indentation : RootReplay.IndentationScan :=
  root_indentation_of_scan (scan_refines_of_routes (ScanLoadedRows.rows (ScanTokenRows.rows
    (Remaining.token_rows ⟨ScanEdges.route,ScanDecimal.route,ScanQuoted.route⟩))))

theorem first_five_public (a : EntryInput) (region : Region) (member : region ∈ (entryRegions lexerS3 a).take 5)
    (address : Addr) (inside : region.Contains address) : Public a address := by
  have checked : ((entryRegions lexerS3 a).take 5).all (fun r => decide (r.role ≠ .frames ∧ r.name ≠ "$image")) = true := rfl
  have fields := of_decide_eq_true (List.all_eq_true.mp checked region member)
  exact ⟨region,List.mem_of_mem_take member,fields.1,fields.2,inside⟩

theorem same (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (machine : MachineEntry lexerS3 promotedImage.machine.mem promotedImage.machine.initialized promotedImage.machine.reg a memory target)
    (entry : ArtifactEntryFor lexerS3 promotedImage.toArtifact a target) :
    SameCaller lexerS3 a (ShiftedInput.source a) memory (ShiftedEntry.state a target).machine.mem := by
  refine ⟨rfl,rfl,rfl,rfl,rfl,rfl,?_⟩
  intro region member address inside
  exact (PublicCode.bytes a memory target contract machine entry address (first_five_public a region member address inside)).symm

theorem paired_completion (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (machine : MachineEntry lexerS3 promotedImage.machine.mem promotedImage.machine.initialized promotedImage.machine.reg a memory target)
    (entry : ArtifactEntryFor lexerS3 promotedImage.toArtifact a target) :
    ∃ c d nf nv rf rv observation,
      entryStart lexerS3 a memory = .ok c ∧
      entryStart inlineProgram (ShiftedInput.source a) (ShiftedEntry.state a target).machine.mem = .ok d ∧
      run lexerS3 nf c = rf ∧ run inlineProgram nv d = rv ∧
      observeResult a rf = some observation ∧ observeResult (ShiftedInput.source a) rv = some observation ∧
      AccessSafe lexerS3 a nf c ∧ AccessSafe inlineProgram (ShiftedInput.source a) nv d ∧
      ImmutablePreserved lexerS3 a c.state.mem rf.config.state.mem ∧
      ImmutablePreserved inlineProgram (ShiftedInput.source a) d.state.mem rv.config.state.mem := by
  have sourceContract := ShiftedContract.input a memory target contract machine entry
  obtain ⟨c,startF,preparedF⟩ := S4Shape.V2.frozen_prepared a memory
  obtain ⟨d,startV,preparedV⟩ := EntryProof.variant_prepared Stage.validated (ShiftedInput.source a) (ShiftedEntry.state a target).machine.mem
  obtain ⟨entries⟩ := ShiftedRootEntry.prepared_pair preparedF preparedV
    (PublicCode.bytes a memory target contract machine entry) (PublicCode.initialized a memory target contract entry)
  have caller : SameCaller lexerS3 a (ShiftedInput.source a) c.state.mem d.state.mem := by
    rw [preparedF.memory,preparedV.memory]
    exact same a memory target contract machine entry
  have contractV : InputContract inlineProgram (ShiftedInput.source a) d.state.mem := by
    rw [preparedV.memory,input_contract_eq]
    exact sourceContract
  have pools : Callee.PoolsReady inlineProgram (ShiftedInput.source a) d := by
    simpa only [S4Shape.Callee.PoolsReady,S4Shape.V2.PoolsReady,constants_eq,S4Shape.V2.constants_eq] using
      S4Shape.V2.EntryProof.prepared_pools preparedV sourceContract
  have pre : S4Shape.RootPre a c := ⟨rfl,memory,contract,startF⟩
  have prepared := started_of_entry startV
  obtain ⟨frozen⟩ := S4Shape.V2.RootProgress.frozen_completion a c pre
  obtain ⟨variant⟩ := RootReplay.replay_of_rows (RootReplay.rows_of_indentation indentation) a (ShiftedInput.source a)
    c d pre entries caller contractV pools prepared frozen.fuel frozen.result frozen.run frozen.returned
  have ready := S4Shape.V2.RootProgress.output_ready_of_replay a (ShiftedInput.source a) memory frozen.result variant.result
    contract caller variant.outcome (S4Shape.V2.RootProgress.public_initialized_of_equal variant.memory)
    (S4Shape.V2.RootProgress.output_ready_of_observed a frozen.result frozen.observation frozen.observed)
  obtain ⟨observation,observed⟩ := S4Shape.V2.RootProgress.observation_of_output_ready (ShiftedInput.source a) d.state.mem variant.result
    (RootPath.old_contract contractV) ready
  have equal := result_observation_equal (m := memory) contract caller frozen.result variant.result variant.memory
    variant.outcome.symm frozen.observation observation frozen.observed observed
  have safe := returned_safe RootPath.bodies_safe
    (RootPath.entry_invariant a (ShiftedInput.source a) c d pre entries caller contractV pools prepared)
    variant.run (variant.outcome.trans frozen.returned)
  have immutable : ImmutablePreserved inlineProgram (ShiftedInput.source a) d.state.mem variant.result.config.state.mem := by
    simpa only [ImmutablePreserved,RootPath.regions] using immutable_of_bytes (RootPath.old_contract contractV) variant.bytes
  exact ⟨c,d,frozen.fuel,variant.fuel,frozen.result,variant.result,frozen.observation,startF,startV,frozen.run,variant.run,
    frozen.observed,equal ▸ observed,frozen.safe,safe,frozen.immutable,immutable⟩

#print axioms paired_completion
end SPromote.ShiftedReplay
