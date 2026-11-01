import Layout.Dscan.SliceS.Entry
import SClean.IRObservation

/-! [inferred] Instantiate the existing finite source replay at the paired
entries, retaining the returned values, output bytes and initialization bits.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — source access safety and immutable memory belong to the transported result.
-/
namespace Layout.Dscan.SliceS
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def poolRegion (base : Addr) : Region :=
  ⟨"$threshold",.constant,base,309,1,false⟩

theorem pool_member (a : EntryInput) (pool : Addr)
    (pools : poolRegions lexerS3 a = [poolRegion pool]) :
    poolRegion pool ∈ entryRegions lexerS3 a := by
  rw [SPromote.ShiftedRegions.split,pools]
  exact List.mem_append_right _ (List.mem_cons_of_mem _ (List.mem_singleton_self _))

theorem entry_heap {c : Candidate} {e : Entry c} (p : Pairing e)
    (checked : check c = true) :
    SClean.RelocatedHeap.Related p.a p.policy.oldPool p.policy.newPool
      (Lexer.RootSplit.Init.state p.a p.memory) (Lexer.RootSplit.Init.state e.a e.memory) := by
  have ordinary := ordinary_equal p.fixed
  obtain ⟨sourcePools,targetPools⟩ := paired_pools p checked
  have sourceMember := pool_member p.a p.policy.oldPool sourcePools
  have targetMember := pool_member e.a p.policy.newPool targetPools
  have sourceNoWrap := (p.contract.2.2.2.2.2.2.1 _ sourceMember).1
  have targetNoWrap := (e.contract.2.2.2.2.2.2.1 _ targetMember).1
  refine ⟨?_,rfl,?_,sourceNoWrap,targetNoWrap,?_,?_,?_⟩
  · simp only [Lexer.RootSplit.Init.state,ordinary.n,ordinary.capacity]
  · intro address visible
    have fixed := public_fixed p.a address visible
    refine ⟨source_bytes p address fixed,?_⟩
    have equal := p.ghosts address fixed
    have sourceInit : p.initial.initialized = entryInitialized lexerS3 p.a := p.machine.2.1
    have targetInit : e.initial.initialized = entryInitialized lexerS3 e.a := e.machine.2.1
    change entryInitialized lexerS3 p.a address = entryInitialized lexerS3 e.a address
    rw [sourceInit,targetInit] at equal
    exact equal
  · exact SClean.RelocatedHeap.pool_initialized p.a p.policy.oldPool p.memory p.contract sourcePools
  · exact SClean.RelocatedHeap.pool_initialized e.a p.policy.newPool e.memory e.contract targetPools
  · intro i bound
    have sourceInside := SClean.RegionMemory.region_range (poolRegion p.policy.oldPool)
      p.policy.oldPool 309 sourceNoWrap (Nat.le_refl _) (Nat.le_refl _) i bound
    have targetInside := SClean.RegionMemory.region_range (poolRegion p.policy.newPool)
      p.policy.newPool 309 targetNoWrap (Nat.le_refl _) (Nat.le_refl _) i bound
    exact (p.machine.1 _ sourceMember _ sourceInside).symm.trans
      ((p.pool i bound).trans (e.machine.1 _ targetMember _ targetInside))

theorem entry_related {c : Candidate} {e : Entry c} (p : Pairing e)
    (checked : check c = true) :
    SClean.IRRelation.Related p.a p.policy.oldPool p.policy.newPool
      (Lexer.RootSplit.Init.config p.a p.memory) (Lexer.RootSplit.Init.config e.a e.memory) := by
  exact ⟨entry_heap p checked,e.memory,entryInitialized lexerS3 e.a,[],
    (entry_config p checked).symm⟩

theorem entry_facts {c : Candidate} {e : Entry c} (p : Pairing e)
    (checked : check c = true) :
    SClean.IREnvironment.Facts p.a e.a p.policy.oldPool p.policy.newPool p.memory e.memory := by
  obtain ⟨sourcePools,targetPools⟩ := paired_pools p checked
  exact ⟨lexerS3_programContract,p.contract,e.contract,p.fixed,sourcePools,targetPools⟩

theorem observe_checked_equal (a b : EntryInput) (same : OrdinaryEqual a b)
    (memory : Mem) (initialized : Addr → Bool) (ntok nref consumed : Nat) :
    observeChecked a memory initialized ntok nref consumed =
      observeChecked b memory initialized ntok nref consumed := by
  simp only [observeChecked,observedInitialized,observe,same.n,same.capacity,
    same.tokens,same.refusals]

theorem replay {c : Candidate} {e : Entry c} (p : Pairing e) (checked : check c = true)
    (ir : Config) (o : Observation) (started : entryStart lexerS3 p.a p.memory = .ok ir)
    (source : Composition.SourceResult lexerS3 p.a ir o) :
    ∃ ir', entryStart lexerS3 e.a e.memory = .ok ir' ∧ Composition.SourceResult lexerS3 e.a ir' o := by
  obtain ⟨fuel,result,ran,observed,_sourceSafe,_sourceImmutable⟩ := source
  have initial : ir = Lexer.RootSplit.Init.config p.a p.memory :=
    Except.ok.inj (started.symm.trans (Validator.S3.entry_start p.a p.memory))
  subst ir
  let target := Lexer.RootSplit.Init.config e.a e.memory
  have origins : SClean.IREnvironment.Origins p.a (Lexer.RootSplit.Init.config p.a p.memory) :=
    SClean.BufferDescriptors.initial _ lexerS3 p.a p.memory _ started
      (fun buffer member => ⟨buffer,member,rfl⟩)
  obtain ⟨ntok,nref,consumed,outcome,_checked⟩ := SClean.IRObservation.shape p.a result o observed
  have resultEq : result = ⟨.returned [.bits .w64 ntok,.bits .w64 nref,.bits .w64 consumed],result.config⟩ := by
    cases result with
    | mk resultOutcome resultConfig => cases outcome; rfl
  rw [resultEq] at ran observed
  obtain ⟨final,targetRan,related,safe,immutable⟩ := SClean.IRReplay.returned p.a e.a
    p.policy.oldPool p.policy.newPool p.memory e.memory (entry_facts p checked) fuel
    (Lexer.RootSplit.Init.config p.a p.memory) target result.config
    [.bits .w64 ntok,.bits .w64 nref,.bits .w64 consumed] origins (entry_related p checked) ran
  refine ⟨target,Validator.S3.entry_start e.a e.memory,fuel,
    ⟨.returned [.bits .w64 ntok,.bits .w64 nref,.bits .w64 consumed],final⟩,targetRan,?_,safe,immutable⟩
  have transported := SClean.ObserveRegions.checked p.a p.memory p.contract
    result.config.state final.state related.1.publicBytes ntok.toNat nref.toNat consumed.toNat o observed
  exact (observe_checked_equal p.a e.a (ordinary_equal p.fixed) final.state.mem
    final.state.initialized ntok.toNat nref.toNat consumed.toNat).symm.trans transported

#print axioms entry_heap
#print axioms entry_related
#print axioms entry_facts
#print axioms replay
end Layout.Dscan.SliceS
