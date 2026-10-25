import S4Homes.R4.ReturnValues
import S4Homes.R4.EgressLocation
import Validator.Lower.FragmentV1.Simulation.Boundary.TerminalReturn

/-!
[observed] Adapted from `validator/Validator/Lower/FragmentV1/Simulation/Boundary/TerminalReturn.lean`; S3 source stays unchanged.
[inferred] Compose the three actual evaluations/stores, their root-return
branch and compact egress. Completion starts at the original return node.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — discharge terminal completion using only ExpressionCorrect.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4
open Showcase.FragmentV1 FragmentV1Machine Certificate Recipe
open Simulation.Boundary
set_option Elab.async false
attribute [local irreducible] Word.execute Lower.execList

set_option maxHeartbeats 1000000 in
theorem terminal_return_plan (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (expressions : ExpressionCorrect p candidate image)
    (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (relation : StateRel p image a ir s) (hc : ir.callers = [])
    (ctx : Certificate.Context) (context : ContextAt p image ir ctx) (e0 e1 e2 : Expr)
    (ntok nref consumed : BitVec 64)
    (he0 : Showcase.FragmentV1.eval ir.frame ir.state e0 = .ok (.bits .w64 ntok))
    (he1 : Showcase.FragmentV1.eval ir.frame ir.state e1 = .ok (.bits .w64 nref))
    (he2 : Showcase.FragmentV1.eval ir.frame ir.state e2 = .ok (.bits .w64 consumed))
    (plan : ReturnPlan image ctx e0 e1 e2)
    (pc : s.machine.pc = a.imageBase+BitVec.ofNat 64 plan.b0)
    (o : Observation) (checked : observeChecked a ir.state.mem ir.state.initialized
      ntok.toNat nref.toNat consumed.toNat = some o) : MachineCompletion image a s o := by
  have data : DataRel p image a ir s := ⟨s.machine.pc,by simpa only [withPC] using relation⟩
  obtain ⟨prepared,preparation,preparedData,preparedPC,value0,value1,value2⟩ :=
    return_results p candidate image h expressions a ir ctx context hc s data e0 e1 e2
      (.bits .w64 ntok) (.bits .w64 nref) (.bits .w64 consumed) he0 he1 he2 plan pc
  let ready := withPC prepared (a.imageBase+BitVec.ofNat 64 plan.target)
  obtain ⟨jump,readyData⟩ := return_jump p image a ir prepared preparedData plan.jump plan.target plan.branch preparedPC
  have path : Word.Segment image s ready := preparation.trans jump
  obtain ⟨fuel,prefix_⟩ := dataRel_prefix p image a ir s ready h.placement data path
  apply MachineCompletion.prepend prefix_
  let results := threeOffsets (ctx.frame.offset+plan.r0) (ctx.frame.offset+plan.r1) (ctx.frame.offset+plan.r2)
  let values : Fin 3 → Addr := fun j => if j = 0 then ntok else if j = 1 then nref else consumed
  have value0 : ResultValue ready (a.frames+BitVec.ofNat 64 (ctx.frame.offset+plan.r0)) ntok := by
    simpa only [ready,ResultValue,SlotInitialized,withPC_mem,withPC_initialized,valueBits,Width.bits,BitVec.setWidth_eq] using value0
  have value1 : ResultValue ready (a.frames+BitVec.ofNat 64 (ctx.frame.offset+plan.r1)) nref := by
    simpa only [ready,ResultValue,SlotInitialized,withPC_mem,withPC_initialized,valueBits,Width.bits,BitVec.setWidth_eq] using value1
  have value2 : ResultValue ready (a.frames+BitVec.ofNat 64 (ctx.frame.offset+plan.r2)) consumed := by
    simpa only [ready,ResultValue,SlotInitialized,withPC_mem,withPC_initialized,valueBits,Width.bits,BitVec.setWidth_eq] using value2
  have allValues : ∀ j, ResultValue ready (a.frames+BitVec.ofNat 64 (results j)) (values j) := by
    intro j
    have cases : j = 0 ∨ j = 1 ∨ j = 2 := by omega
    rcases cases with rfl | rfl | rfl
    · exact value0
    · exact value1
    · exact value2
  obtain ⟨control,readyRelation⟩ := readyData
  have readyData : DataRel p image a ir ready := ⟨control,readyRelation⟩
  have observed := observeChecked_stateRel p image a ir (withPC ready control) readyRelation
    ntok.toNat nref.toNat consumed.toNat o checked
  have located := egress_located image p a ir ready readyData results (ctx.frame.offset+ctx.frame.savedLink)
    plan.target plan.exitCode rfl
  apply egress_completion_from_results p candidate image h a ir ready results values o readyData hc
  · intro j
    have cases : j = 0 ∨ j = 1 ∨ j = 2 := by omega
    rcases cases with rfl | rfl | rfl
    · exact result_bound p candidate image h ctx.frame context.2.2.2.2.1 0 plan.r0 (by rw [plan.results]; rfl)
    · exact result_bound p candidate image h ctx.frame context.2.2.2.2.1 1 plan.r1 (by rw [plan.results]; rfl)
    · exact result_bound p candidate image h ctx.frame context.2.2.2.2.1 2 plan.r2 (by rw [plan.results]; rfl)
  · exact fun j => (allValues j).1
  · intro j
    have base : ready.machine.x 6 = a.frames := readyRelation.frameBase
    rw [base]
    exact (allValues j).2
  · simpa [values] using observed
  · intro layout hm hf
    have same := frame_unique p candidate image h layout ctx.frame hm context.2.2.2.2.1
      (hf.trans context.2.2.2.2.2.1.symm)
    subst layout
    exact located

#print axioms terminal_return_plan
end Validator.Lower.FragmentV1.S4Homes.R4
