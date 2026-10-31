import SDscan.Split.HelperIdent.ContextFacts

/-! [inferred] The contextual pair begins at the canonical entry. Image
bytes may differ, while every ordinary and pool byte agrees.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — initialize the actual same-address overlay relation.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem initial_ghosts (run : Run 0) (address : Addr) :
    (Reference.state 0 run.a run.target).initialized address = run.target.initialized address := by
  change entryInitialized lexerS3 run.a address = run.target.initialized address
  exact congrFun run.machine.2.1.symm address

theorem initial_pool (run : Run 0) (i : Nat) (bound : i < 309) :
    (Reference.state 0 run.a run.target).machine.mem (run.a.imageBase+(24108#64)+BitVec.ofNat 64 i) =
      run.target.machine.mem (run.a.imageBase+(24108#64)+BitVec.ofNat 64 i) := by
  have sourceContract := Reference.admitted 0 run.a run.memory run.target run.contract run.machine run.entry
  have targetContract := SPromote.ContractMemory.machine run.a run.memory run.target run.contract run.machine
  have found : run.a.pools.find? (·.name == SClean.PoolBytes.threshold.name) =
      some ⟨SClean.PoolBytes.threshold.name,run.a.imageBase+(24108#64)⟩ := by rw [run.entry.pools]; rfl
  have size : i < SClean.PoolBytes.threshold.bytes.length := by rw [SClean.PoolBytes.threshold_size]; exact bound
  exact (SClean.PoolBytes.matched lexerS3 run.a _ sourceContract.2.2.2.2.2.2.2.2.2
    _ SClean.PoolBytes.threshold_member _ found i size).trans
    (SClean.PoolBytes.matched lexerS3 run.a _ targetContract.2.2.2.2.2.2.2.2.2
      _ SClean.PoolBytes.threshold_member _ found i size).symm

theorem pool_address (run : Run 0) (address : Addr)
    (inside : STune.Split.Values.SourceReads.PoolContains run.a address) :
    ∃ i, i < 309 ∧ address = run.a.imageBase+(24108#64)+BitVec.ofNat 64 i := by
  let pool : Region := ⟨"$threshold",.constant,run.a.imageBase+(24108#64),309,1,false⟩
  have poolMember : pool ∈ entryRegions lexerS3 run.a := by
    rw [SPromote.ShiftedRegions.split,SourceIR.pools 0 run.a run.target run.entry]
    exact List.mem_append_right _ (List.mem_cons_of_mem _ ((by simp [pool,SourceIR.pool])))
  have nowrap := (run.contract.2.2.2.2.2.2.1 pool poolMember).1
  let i := address.toNat-(run.a.imageBase+(24108#64)).toNat
  change (run.a.imageBase+(24108#64)).toNat ≤ address.toNat ∧ address.toNat < (run.a.imageBase+(24108#64)).toNat+309 at inside
  have bound : i < 309 := by dsimp only [i]; omega
  refine ⟨i,bound,?_⟩
  apply BitVec.eq_of_toNat_eq
  rw [Lower.add_toNat _ i (by change (run.a.imageBase+(24108#64)).toNat+309 ≤ 2^64 at nowrap; omega)]
  dsimp only [i]
  omega

theorem initial_memory (run : Run 0) :
    SPromote.MemoryFrame.EqualOn (Common run.a) (Reference.state 0 run.a run.target) run.target := by
  intro address member
  refine ⟨?_,initial_ghosts run address⟩
  rcases member.1 with ordinary | pool
  · obtain ⟨region,found,inside⟩ := ordinary
    exact Reference.preserve 0 run.a run.memory run.target run.contract run.entry region found address inside
  · obtain ⟨i,bound,equal⟩ := pool_address run address pool
    rw [equal]
    exact initial_pool run i bound

theorem initial (run : Run 0) : Pair run 0 (Reference.state 0 run.a run.target) run.target := by
  refine ⟨rfl,rfl,?_,?_,run.machine.2.2.2.2.2.2.2.2,run.machine.2.2.2.2.2.2.2.2,rfl,initial_memory run,?_,?_⟩
  · exact run.entry.pc
  · exact run.entry.pc
  · intro q member
    have valid := (facts 0 (by decide) initial_reached).liveBound q member
    rcases valid with physical | rfl
    · simp only [SPromote.WordView.view,physical,↓reduceDIte]
      rfl
    · rw [SPromote.WordView.flags,SPromote.WordView.flags]
      rfl
  · intro offset member
    rw [initial_homes] at member
    contradiction

#print axioms initial
end SDscan.Split.HelperIdent.Contextual
