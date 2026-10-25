import Validator.Lower.FragmentV1.Simulation.Boundary.ReturnPlan
import Validator.Lower.FragmentV1.Simulation.Boundary.EvaluationResults

/-!
[inferred] Evaluate and store each root return value while preserving every
earlier result. The only execution hypothesis is ExpressionCorrect.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — prepare all three initialized results with DataRel intact.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 FragmentV1Machine Certificate Recipe
set_option Elab.async false
attribute [local irreducible] Word.execute Lower.execList compactMemoryAt

theorem bytesAgree_trans (s t u : FragmentV1Machine.State) (addr : Addr)
    (hst : BytesAgree s t addr) (htu : BytesAgree t u addr) : BytesAgree s u addr := by
  intro j hj
  exact ⟨(htu j hj).1.trans (hst j hj).1,(htu j hj).2.trans (hst j hj).2⟩

theorem return_value_step (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (expressions : ExpressionCorrect p candidate image)
    (a : EntryInput) (ir : Config) (ctx : Context) (context : ContextAt p image ir ctx)
    (hc : ir.callers = []) (s : FragmentV1Machine.State) (data : DataRel p image a ir s)
    (expr : Expr) (value : Value) (heval : Showcase.FragmentV1.eval ir.frame ir.state expr = .ok value)
    (start finish next j off : Nat) (index : ctx.frame.results[j]? = some off)
    (slice : ExpressionSlice image ctx 0 expr start finish)
    (store : CodeSlice image (resultCode ctx off) finish)
    (advance : next = finish+4*(resultCode ctx off).length)
    (pc : s.machine.pc = a.imageBase+BitVec.ofNat 64 start) :
    ∃ t, Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase+BitVec.ofNat 64 next ∧
      ResultValue t (a.frames+BitVec.ofNat 64 (ctx.frame.offset+off)) (valueBits value) ∧
      ∀ k other, ctx.frame.results[k]? = some other → k ≠ j →
        BytesAgree s t (a.frames+BitVec.ofNat 64 (ctx.frame.offset+other)) := by
  obtain ⟨middle,expressionSegment,expressionPC,expressionValue,middleData,frame,_⟩ :=
    expressions a ir s ctx 0 expr start finish value context data slice pc heval
  have located := codeSlice_located image a ir p (resultCode ctx off) finish middle middleData store
    (compactMemoryAt_linear false .x 0 6 _) expressionPC
  obtain ⟨storeSegment,storedData,storedPC,initialized,storedValue⟩ :=
    result_store_data p candidate image h a ir middle middleData ctx context hc j off index located
  let t := Word.execute (resultCode ctx off) middle
  refine ⟨t,expressionSegment.trans storeSegment,storedData,?_,⟨initialized,storedValue.trans expressionValue⟩,?_⟩
  · change (Word.execute (compactMemoryAt false .x 0 6 (ctx.frame.offset+off)) middle).machine.pc = _
    rw [storedPC,expressionPC,BitVec.add_assoc,← BitVec.ofNat_add]
    exact congrArg (fun off => a.imageBase+BitVec.ofNat 64 off) advance.symm
  · intro k other hk hne
    apply bytesAgree_trans s middle t _
    · exact evaluation_result_frame p candidate image h a ir ctx context s middle data frame k other hk
    · exact result_store_owned_frame p candidate image h a ir middle middleData ctx context j off index
        (.result k,other) (result_owned ctx.frame k other hk) (by intro he; exact hne (SlotOwner.result.inj he))

set_option maxHeartbeats 1000000 in
theorem return_results (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (expressions : ExpressionCorrect p candidate image)
    (a : EntryInput) (ir : Config) (ctx : Context) (context : ContextAt p image ir ctx)
    (hc : ir.callers = []) (s : FragmentV1Machine.State) (data : DataRel p image a ir s)
    (e0 e1 e2 : Expr) (v0 v1 v2 : Value)
    (he0 : Showcase.FragmentV1.eval ir.frame ir.state e0 = .ok v0)
    (he1 : Showcase.FragmentV1.eval ir.frame ir.state e1 = .ok v1)
    (he2 : Showcase.FragmentV1.eval ir.frame ir.state e2 = .ok v2)
    (plan : ReturnPlan image ctx e0 e1 e2)
    (pc : s.machine.pc = a.imageBase+BitVec.ofNat 64 plan.b0) :
    ∃ t, Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase+BitVec.ofNat 64 plan.jump ∧
      ResultValue t (a.frames+BitVec.ofNat 64 (ctx.frame.offset+plan.r0)) (valueBits v0) ∧
      ResultValue t (a.frames+BitVec.ofNat 64 (ctx.frame.offset+plan.r1)) (valueBits v1) ∧
      ResultValue t (a.frames+BitVec.ofNat 64 (ctx.frame.offset+plan.r2)) (valueBits v2) := by
  have i0 : ctx.frame.results[0]? = some plan.r0 := by rw [plan.results]; rfl
  have i1 : ctx.frame.results[1]? = some plan.r1 := by rw [plan.results]; rfl
  have i2 : ctx.frame.results[2]? = some plan.r2 := by rw [plan.results]; rfl
  obtain ⟨s0,seg0,data0,pc0,value0,frame0⟩ := return_value_step p candidate image h expressions a ir ctx context hc s data
    e0 v0 he0 plan.b0 plan.e0end plan.b1 0 plan.r0 i0 plan.expr0 plan.store0 plan.next0 pc
  obtain ⟨s1,seg1,data1,pc1,value1,frame1⟩ := return_value_step p candidate image h expressions a ir ctx context hc s0 data0
    e1 v1 he1 plan.b1 plan.e1end plan.b2 1 plan.r1 i1 plan.expr1 plan.store1 plan.next1 pc0
  obtain ⟨s2,seg2,data2,pc2,value2,frame2⟩ := return_value_step p candidate image h expressions a ir ctx context hc s1 data1
    e2 v2 he2 plan.b2 plan.e2end plan.jump 2 plan.r2 i2 plan.expr2 plan.store2 plan.next2 pc1
  refine ⟨s2,seg0.trans (seg1.trans seg2),data2,pc2,?_,?_,value2⟩
  · exact resultValue_frame s1 s2 _ _ (frame2 0 plan.r0 i0 (by decide))
      (resultValue_frame s0 s1 _ _ (frame1 0 plan.r0 i0 (by decide)) value0)
  · exact resultValue_frame s1 s2 _ _ (frame2 1 plan.r1 i1 (by decide)) value1

#print axioms return_value_step
#print axioms return_results
end Validator.Lower.FragmentV1.Simulation.Boundary
