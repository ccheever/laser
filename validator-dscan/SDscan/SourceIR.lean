import SDscan.Reference

/-! [inferred] Generic four-cut IR replay keeps the original caller's memory.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — composition replays the frozen IR without strengthening entry or output.
-/
namespace SDscan.SourceIR
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option Elab.async false
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def pool (a : EntryInput) : Addr := a.imageBase+BitVec.ofNat 64 24108

theorem pools (cut : Fin 4) (a : EntryInput) (target : FragmentV1Machine.State)
    (entry : ArtifactEntryFor lexerS3 (after cut).toArtifact a target) :
    poolRegions lexerS3 a = [⟨"$threshold",.constant,pool a,309,1,false⟩] := by
  unfold poolRegions
  rw [entry.pools]
  rfl

theorem initial (cut : Fin 4) (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (machine : MachineEntry lexerS3 (after cut).machine.mem (after cut).machine.initialized (after cut).machine.reg a memory target)
    (entry : ArtifactEntryFor lexerS3 (after cut).toArtifact a target) :
    SClean.IRRelation.Related a (pool a) (pool a)
      (Lexer.RootSplit.Init.config a (Reference.state cut a target).machine.mem)
      (Lexer.RootSplit.Init.config a memory) := by
  have sourceContract := Reference.admitted cut a memory target contract machine entry
  have poolList := pools cut a target entry
  let region : Region := ⟨"$threshold",.constant,pool a,309,1,false⟩
  have member : region ∈ entryRegions lexerS3 a := by
    rw [SPromote.ShiftedRegions.split,poolList]
    simp [region]
  have found : a.pools.find? (·.name == SClean.PoolBytes.threshold.name) =
      some ⟨SClean.PoolBytes.threshold.name,pool a⟩ := by rw [entry.pools]; rfl
  refine ⟨⟨rfl,rfl,?_,(contract.2.2.2.2.2.2.1 region member).1,
    (contract.2.2.2.2.2.2.1 region member).1,
    SClean.RelocatedHeap.pool_initialized a _ _ sourceContract poolList,
    SClean.RelocatedHeap.pool_initialized a _ _ contract poolList,?_⟩,
    memory,entryInitialized lexerS3 a,[],?_⟩
  · intro address visible
    obtain ⟨r,mem,role,inside⟩ := visible
    rw [SPromote.ShiftedRegions.split,poolList] at mem
    rcases List.mem_append.mp mem with fixed | special
    · exact ⟨(Reference.preserve cut a memory target contract entry r fixed address inside).trans
        (machine.1 r (SClean.ReferenceContract.fixed_member a r fixed) address inside),rfl⟩
    · simp only [List.mem_cons,List.not_mem_nil,or_false] at special
      rcases special with rfl | rfl <;> exact False.elim (role rfl)
  · intro i bound
    have actual : i < SClean.PoolBytes.threshold.bytes.length := by
      rw [SClean.PoolBytes.threshold_size]
      exact bound
    exact (SClean.PoolBytes.matched lexerS3 a _ sourceContract.2.2.2.2.2.2.2.2.2
      _ SClean.PoolBytes.threshold_member _ found i actual).trans
      (SClean.PoolBytes.matched lexerS3 a memory contract.2.2.2.2.2.2.2.2.2
        _ SClean.PoolBytes.threshold_member _ found i actual).symm
  · unfold Lexer.RootSplit.Init.config Lexer.RootSplit.Init.frame SClean.PoolConfig.config SClean.PoolExpressions.frame
    have buffers : (entryBuffers lexerS3 a).map (SClean.PoolExpressions.buffer (fun _ => pool a)) = entryBuffers lexerS3 a := by
      unfold entryBuffers
      rw [poolList]
      rfl
    rw [buffers]
    rfl

theorem transport (cut : Fin 4) (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (machine : MachineEntry lexerS3 (after cut).machine.mem (after cut).machine.initialized (after cut).machine.reg a memory target)
    (entry : ArtifactEntryFor lexerS3 (after cut).toArtifact a target)
    (ir : Config) (started : entryStart lexerS3 a (Reference.state cut a target).machine.mem = .ok ir)
    (fuel : Nat) (result : Result) (observation : Observation)
    (ran : Showcase.FragmentV1.run lexerS3 fuel ir = result)
    (observed : observeResult a result = some observation) :
    ∃ originalIR originalResult, entryStart lexerS3 a memory = .ok originalIR ∧
      Showcase.FragmentV1.run lexerS3 fuel originalIR = originalResult ∧ observeResult a originalResult = some observation ∧
      AccessSafe lexerS3 a fuel originalIR ∧ ImmutablePreserved lexerS3 a originalIR.state.mem originalResult.config.state.mem := by
  have sourceContract := Reference.admitted cut a memory target contract machine entry
  have same : ir = Lexer.RootSplit.Init.config a (Reference.state cut a target).machine.mem :=
    Except.ok.inj (started.symm.trans (Validator.S3.entry_start _ _))
  subst ir
  let originalIR := Lexer.RootSplit.Init.config a memory
  have facts : SClean.IREnvironment.Facts a a (pool a) (pool a) (Reference.state cut a target).machine.mem memory :=
    ⟨SShape.lexer_shaped_refines.1,sourceContract,contract,rfl,pools cut a target entry,pools cut a target entry⟩
  have origins := SClean.BufferDescriptors.initial
    (fun descriptor => ∃ original ∈ entryBuffers lexerS3 a, descriptor = SClean.BufferDescriptors.shape original)
    lexerS3 a (Reference.state cut a target).machine.mem _ started (fun b member => ⟨b,member,rfl⟩)
  obtain ⟨ntok,nref,consumed,outcome,checked⟩ := SClean.IRObservation.shape a result observation observed
  have resultEq : result = ⟨.returned [.bits .w64 ntok,.bits .w64 nref,.bits .w64 consumed],result.config⟩ := by
    cases result with | mk resultOutcome resultConfig => cases outcome; rfl
  rw [resultEq] at ran observed
  obtain ⟨final,targetRan,related,safe,immutable⟩ := SClean.IRReplay.returned a a (pool a) (pool a)
    (Reference.state cut a target).machine.mem memory facts fuel
    (Lexer.RootSplit.Init.config a (Reference.state cut a target).machine.mem) originalIR result.config
    [.bits .w64 ntok,.bits .w64 nref,.bits .w64 consumed] origins
    (initial cut a memory target contract machine entry) ran
  refine ⟨originalIR,⟨.returned [.bits .w64 ntok,.bits .w64 nref,.bits .w64 consumed],final⟩,
    Validator.S3.entry_start a memory,targetRan,?_,safe,immutable⟩
  exact SClean.ObserveRegions.checked a memory contract result.config.state final.state related.1.publicBytes
    ntok.toNat nref.toNat consumed.toNat observation checked

#print axioms initial
#print axioms transport
end SDscan.SourceIR
