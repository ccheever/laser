import SDscan.Split.Line.BoundaryState
import SPromote.Observation

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive observation and full ABI from the same completed replay boundary.
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem shared_tokens (run : Run 3) (i : Nat) (inside : i < 16*run.a.tokenCapacity) :
    SharedByte run (run.a.tokens+BitVec.ofNat 64 i) := by
  let region : Region := ⟨lexerS3.entry.tokens,.tokens,run.a.tokens,run.a.tokenCapacity*16,4,true⟩
  have member : region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 run.a := by
    simp only [SPromote.ShiftedRegions.fixedRegions,List.mem_cons,List.not_mem_nil,or_false]
    exact Or.inr (Or.inl rfl)
  have nowrap := (run.contract.2.2.2.2.2.2.1 region (SClean.ReferenceContract.fixed_member run.a region member)).1
  exact shared_fixed run region member _
    (Hoare.CoreRules.region_offset_contains region nowrap i (by dsimp only [region]; omega))

theorem shared_refusals (run : Run 3) (i : Nat) (inside : i < 240) :
    SharedByte run (run.a.refusals+BitVec.ofNat 64 i) := by
  let region : Region := ⟨lexerS3.entry.refusals,.refusals,run.a.refusals,240,4,true⟩
  have member : region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 run.a := by
    simp only [SPromote.ShiftedRegions.fixedRegions,List.mem_cons,List.not_mem_nil,or_false]
    exact Or.inr (Or.inr (Or.inl rfl))
  have nowrap := (run.contract.2.2.2.2.2.2.1 region (SClean.ReferenceContract.fixed_member run.a region member)).1
  exact shared_fixed run region member _ (Hoare.CoreRules.region_offset_contains region nowrap i inside)

theorem endpoint_observation (run : Run 3) (source target : FragmentV1Machine.State)
    (heap : Heap run source target) (same : Agree (live 4423) source.machine target.machine)
    (observed : (before 3).machine.observation run.a source = some run.observation) :
    (after 3).machine.observation run.a target = some run.observation := by
  have results (r : Fin 31) (member : r.val ∈ [0,1,2]) : source.machine.x r = target.machine.x r := by
    apply same.1 r
    rw [exit_live]
    rcases List.mem_cons.mp member with first | rest
    · rw [first]; decide
    · rcases List.mem_cons.mp rest with second | last
      · rw [second]; decide
      · have two := List.mem_singleton.mp last
        rw [two]; decide
  change observeChecked run.a source.machine.mem source.initialized (source.machine.x 0).toNat
    (source.machine.x 1).toNat (source.machine.x 2).toNat = some run.observation at observed
  change observeChecked run.a target.machine.mem target.initialized (target.machine.x 0).toNat
    (target.machine.x 1).toNat (target.machine.x 2).toNat = some run.observation
  rw [←results 0 (by decide),←results 1 (by decide),←results 2 (by decide)]
  apply SPromote.Observation.checked run.a source target
    (fun i bound => ⟨heap.bytes _ (shared_tokens run i bound),congrFun heap.ghosts _⟩)
    (fun i bound => ⟨heap.bytes _ (shared_refusals run i bound),congrFun heap.ghosts _⟩)
    _ _ _ run.observation observed

theorem exit_callee_members : ∀ r : Fin 31, 19 ≤ r.val → r.val ≤ 29 → r.val ∈ exitLive := by decide +kernel
theorem exit_vector_members : ∀ r : Fin 32, 8 ≤ r.val → r.val < 16 → 64+r.val ∈ exitLive := by decide +kernel

theorem endpoint_abi (run : Run 3) (source target : FragmentV1Machine.State)
    (heap : Heap run source target) (same : Agree (live 4423) source.machine target.machine)
    (sourceABI : ABIFrame (Reference.state 3 run.a run.target).entry.machine source.machine) :
    ABIFrame run.target.entry.machine target.machine := by
  have gp (r : Fin 31) (member : r.val ∈ exitLive) : source.machine.x r = target.machine.x r :=
    same.1 r (by rw [exit_live]; exact member)
  have vectors (r : Fin 32) (member : 64+r.val ∈ exitLive) : source.machine.v r = target.machine.v r :=
    same.2.2 r (by rw [exit_live]; exact member)
  have initialGP (r : Fin 31) : (Reference.state 3 run.a run.target).entry.machine.x r = run.target.entry.machine.x r := by
    rw [run.entry.canonical]; rfl
  have initialSP : (Reference.state 3 run.a run.target).entry.machine.sp = run.target.entry.machine.sp := by
    rw [run.entry.canonical]; rfl
  have initialV (r : Fin 32) : (Reference.state 3 run.a run.target).entry.machine.v r = run.target.entry.machine.v r := by
    rw [run.entry.canonical]; rfl
  exact ⟨heap.stack.symm.trans (sourceABI.1.trans initialSP),
    (gp 30 (by decide)).symm.trans (sourceABI.2.1.trans (initialGP 30)),
    (gp 18 (by decide)).symm.trans (sourceABI.2.2.1.trans (initialGP 18)),
    fun r lo hi => (gp r (exit_callee_members r lo hi)).symm.trans ((sourceABI.2.2.2.1 r lo hi).trans (initialGP r)),
    fun r lo hi => (vectors r (exit_vector_members r lo hi)).symm.trans ((sourceABI.2.2.2.2 r lo hi).trans (initialV r))⟩

#print axioms endpoint_observation
#print axioms endpoint_abi
end SDscan.Split.Line
