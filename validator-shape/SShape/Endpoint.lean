import SShape.Run
import SShape.PathCompletion
import SClean.ReservedPath
import SPromote.Observation

/-! [inferred] Observe only initialized output bytes and the returned counts.
Reserved state comes from actual tuned instructions; scalar callee saves and
link restoration remain explicit conclusions of the values row.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain all observation and ABI clauses.
-/
namespace SShape.Endpoint
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option Elab.async false
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def OutputMemory (a : EntryInput) (source target : FragmentV1Machine.State) : Prop :=
  (∀ i, i < 16*a.tokenCapacity →
    source.machine.mem (a.tokens+BitVec.ofNat 64 i) = target.machine.mem (a.tokens+BitVec.ofNat 64 i) ∧
    source.initialized (a.tokens+BitVec.ofNat 64 i) = target.initialized (a.tokens+BitVec.ofNat 64 i)) ∧
  (∀ i, i < 240 →
    source.machine.mem (a.refusals+BitVec.ofNat 64 i) = target.machine.mem (a.refusals+BitVec.ofNat 64 i) ∧
    source.initialized (a.refusals+BitVec.ofNat 64 i) = target.initialized (a.refusals+BitVec.ofNat 64 i))

theorem observation (run : Run)
    (results : ∀ r : Fin 31, r.val ∈ [0,1,2] → run.sourceFinal.machine.x r = run.targetFinal.machine.x r)
    (memory : OutputMemory run.a run.sourceFinal run.targetFinal) :
    shapedImage.machine.observation run.a run.targetFinal = some run.observation := by
  have observed := run.observed
  change observeChecked run.a run.sourceFinal.machine.mem run.sourceFinal.initialized
    (run.sourceFinal.machine.x 0).toNat (run.sourceFinal.machine.x 1).toNat (run.sourceFinal.machine.x 2).toNat = some run.observation at observed
  change observeChecked run.a run.targetFinal.machine.mem run.targetFinal.initialized
    (run.targetFinal.machine.x 0).toNat (run.targetFinal.machine.x 1).toNat (run.targetFinal.machine.x 2).toNat = some run.observation
  rw [←results 0 (by decide),←results 1 (by decide),←results 2 (by decide)]
  exact SPromote.Observation.checked run.a run.sourceFinal run.targetFinal memory.1 memory.2 _ _ _ run.observation observed

theorem abi (run : Run) (located : Word.Located shapedImage run.shaped run.target)
    (link : run.targetFinal.machine.x 30 = run.target.entry.machine.x 30)
    (callee : ∀ r : Fin 31, 19 ≤ r.val → r.val < 29 → run.sourceFinal.machine.x r = run.targetFinal.machine.x r) :
    ABIFrame run.target.entry.machine run.targetFinal.machine := by
  have reserved := SClean.ReservedPath.execute run.shaped run.target (fun instruction member =>
    shaped_placement.2.2.2.2.2.2.2.2.2.2.1 instruction (Word.located_member shapedImage run.shaped run.target located instruction member))
  have snapshot := (PathCompletion.snapshot run.a run.target run.entry).2.2
  refine ⟨reserved.1.trans (congrArg Arm64.State.sp snapshot).symm,link,
    reserved.2.2.1.trans (congrArg (fun state : Arm64.State => state.x 18) snapshot).symm,?_,?_⟩
  · intro r lower upper
    by_cases last : r.val = 29
    · have register : r = 29 := Fin.ext last
      subst r
      exact reserved.2.2.2.1.trans (congrArg (fun state : Arm64.State => state.x 29) snapshot).symm
    · have bound : r.val < 29 := by omega
      exact (callee r lower bound).symm.trans ((run.abi.2.2.2.1 r lower upper).trans
        (congrArg (fun state : Arm64.State => state.x r) snapshot).symm)
  · intro r lower upper
    exact (reserved.2.2.2.2 r lower upper).trans (congrArg (fun state : Arm64.State => state.v r) snapshot).symm

#print axioms observation
#print axioms abi
end SShape.Endpoint
