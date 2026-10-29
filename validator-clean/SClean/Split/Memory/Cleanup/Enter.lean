import SClean.Split.Memory.Cleanup.RowFacts
import SClean.FlowFacts00

/-!
[inferred] A checked graph entry supplies a real block and its independent
target demand. Equal demanded boundary values initialize the next block's
shared symbolic environment; other private words remain unconstrained.
-- @ref LLP 0002.003#34-producers — restart local interpretation only at checked block entries.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] BlockData.blocks Demand.proposal TargetDemand.proposal

theorem start_certificate (context index : Nat) (starts : Flow.starts context index = true) :
    ∃ number block rows, Certified number block rows ∧ block.context = context ∧ block.start = index := by
  unfold Flow.starts at starts
  obtain ⟨number,bound,matched⟩ := Array.any_eq_true.mp starts
  have numberBound : number < 901 := by rw [←BlockCount.count]; exact bound
  obtain ⟨block,rows,certificate⟩ := certified number numberBound
  have actual : BlockData.blocks[number] = block := by
    have lookup := Array.getElem?_eq_getElem bound
    exact Option.some.inj (lookup.symm.trans certificate.found)
  rw [actual] at matched
  exact ⟨number,block,rows,certificate,of_decide_eq_true matched⟩

theorem enter (run : Run) (context index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run context index source target)
    (equal : ∀ q ∈ (Demand.rowAt context index).live, valid q = true →
      view run.a.frames source.machine q = view run.a.frames target.machine q)
    (starts : Flow.starts context index = true) : Nonempty (Cursor run source target) := by
  obtain ⟨number,block,rows,certificate,contextEq,startEq⟩ := start_certificate context index starts
  have nonempty : 0 < block.source.size := by
    have size := certificate.sizes.1
    have nonempty := certificate.flow.nonempty
    omega
  have sourceLive : (Demand.rowAt block.context (block.start+0)).live = block.live := by
    rw [Nat.add_zero]
    exact certificate.boundaries.1
  have targetEntry := (TargetDemandSound.entry number block rows certificate.found certificate.demands certificate.target).2
  have equalBlock : ∀ q ∈ block.live, valid q = true →
      view run.a.frames source.machine q = view run.a.frames target.machine q := by
    intro q member allowed
    apply equal q ?_ allowed
    rw [←certificate.boundaries.1,contextEq,startEq] at member
    exact member
  have initialMeaning := meaning_initial run.a.frames (sourcePool run.base) (targetPool run.a)
    source.machine target.machine block.live (Demand.rowAt block.context (block.start+0)).live (rows[0]?.getD default).live equalBlock pair.stack
  have finiteMeaning := meaning_reify run.a.frames (sourcePool run.base) (targetPool run.a)
    (Tables.keys block) _ _ (Symbolic.initial block.live) source.machine target.machine initialMeaning
    (fun q member => TableDomain.live block q (sourceLive ▸ member))
    (fun q member => TableDomain.live block q (targetEntry q member))
    (TableDomain.scalar block 33 (Or.inr (Or.inr rfl)))
  refine ⟨⟨number,block,rows,certificate,0,nonempty,Tables.reify (Tables.keys block) (Symbolic.initial block.live),rfl,?_,finiteMeaning⟩⟩
  simpa only [Nat.add_zero,contextEq,startEq] using pair

theorem initial_cursor (run : Run) :
    Nonempty (Cursor run (ReferenceEntry.state run.a run.base run.target) run.target) := by
  have boundary := Boundary.initial run.a run.base run.memory run.target run.contract run.machine run.entry run.space
  have flow := FlowFacts00.initial
  simp only [Flow.initial,Bool.and_eq_true] at flow
  exact enter run 0 0 _ _ (machine_initial run) boundary.live flow.1

#print axioms enter
#print axioms initial_cursor
end SClean.Split.Memory.Cleanup
