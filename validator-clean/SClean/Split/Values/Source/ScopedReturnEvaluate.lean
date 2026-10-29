/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedReturnEvaluate.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedReturnStore
import SClean.Split.Values.Source.ScopedExpressions
import S4Homes.Recipe.QRet.ReturnEvaluate

/-!
[inferred] Strengthen nested return preparation with scoped expression and
private result-store paths while retaining the existing ReturnReady relation.
-- @ref LLP 0002.003#118-s4-the-route — preserve public scope through explicit and implicit return preparation.
-/
namespace SClean.Split.Values.Source.ScopedReturn
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open S4Homes S4Homes.Recipe S4Homes.Recipe.QRet S4Homes.Recipe.QRet.ReturnProof
open Validator.Lower.FragmentV1.Recipe
open Simulation.Frames
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem encoded_result_value (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : S4Homes.Recipe.QRet.Static p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64) (expressions : ScopedExpressions.Correct scopeFrame codeBase p image)
    (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State) (ctx : S4Homes.Context)
    (expr : Expr) (startByte endByte : Nat) (value : Value)
    (context : S4Homes.Recipe.QRet.ContextAt p image ir ctx) (data : S4Homes.Recipe.QRet.DataRel p image a ir s)
    (slice : S4Homes.Recipe.QRet.ExpressionSlice image ctx 0 expr startByte endByte)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 startByte)
    (evaluated : Showcase.FragmentV1.eval ir.frame ir.state expr = .ok value)
    (offset : Nat) (result : offset ∈ ctx.frame.results)
    (storeSlice : ∀ j, j < (compactMemoryAt false .x 0 6 (ctx.frame.offset + offset)).length →
      image.intentions[endByte / 4 + j]? = (compactMemoryAt false .x 0 6 (ctx.frame.offset + offset))[j]?) :
    ∃ t, PublicSegments.Segment image scopeFrame codeBase s t ∧ S4Homes.Recipe.QRet.DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64
        (endByte + 4 * (compactMemoryAt false .x 0 6 (ctx.frame.offset + offset)).length) ∧
      t.machine.mem.readLE (a.frames + BitVec.ofNat 64 (ctx.frame.offset + offset)) 8 = valueBits value ∧
      SlotInitialized t (a.frames + BitVec.ofNat 64 (ctx.frame.offset + offset)) ∧
      ∀ previous ∈ ctx.frame.results, previous ≠ offset →
        SlotSame s t (a.frames + BitVec.ofNat 64 (ctx.frame.offset + previous)) := by
  obtain ⟨evaluatedState, expressionSegment, endPC, valueAt, evaluatedData, frame, _⟩ :=
    expressions a ir s ctx 0 expr startByte endByte value context data slice pc evaluated
  have aligned : endByte % 4 = 0 := by
    obtain ⟨_, output, labels, all, instructions, _, gathered, _, resolved, aligned, _, _⟩ := slice
    have gathered' := gathered
    rw [← S4Homes.Recipe.QRet.gatherLabels_transport] at gathered'
    have endAt := Simulation.Frames.gatherLabels_bytes _ _ _ _ _ gathered'
    have resolved' := resolved
    rw [← S4Homes.Recipe.QRet.resolveItems_transport] at resolved'
    have bytes := Simulation.Frames.resolveItems_length _ _ _ _ _ resolved'
    omega
  obtain ⟨oldPC, original⟩ := data
  have base : evaluatedState.machine.x 6 = a.frames := by
    obtain ⟨_, related⟩ := evaluatedData
    exact related.frameBase
  let code := compactMemoryAt false .x 0 6 (ctx.frame.offset + offset)
  have located : Word.Located image code evaluatedState := by
    apply Word.located_of_linear_slice image code evaluatedState (endByte / 4)
      (compactMemoryAt_linear _ _ _ _ _) storeSlice
    have snapshot : evaluatedState.entry.input = a := by
      obtain ⟨_, related⟩ := evaluatedData
      exact related.snapshot.1
    rw [snapshot]
    have index : 4 * (endByte / 4) = endByte := by omega
    rw [index]
    exact endPC
  obtain ⟨t, same, storeSegment, storedData, stored, initialized⟩ :=
    encoded_result_store scopeFrame codeBase p candidate image static smallFrame smallImage a ir evaluatedState evaluatedData ctx.frame context.2.2.2.2.2.1 offset result located
  refine ⟨t, PublicSegments.trans expressionSegment storeSegment, storedData, ?_, stored.trans valueAt, initialized, ?_⟩
  · rw [same, Word.execute_machine, linear_pc code evaluatedState.machine (compactMemoryAt_linear _ _ _ _ _), endPC]
    rw [BitVec.ofNat_add, BitVec.add_assoc]
  · intro previous hp different
    have before : SlotSame s evaluatedState (a.frames + BitVec.ofNat 64 (ctx.frame.offset + previous)) := evaluation_preserves_result p candidate image static a ir s evaluatedState ctx context 0 frame
        original.artifactEntry.frameNoWrap previous hp
    have after : SlotSame evaluatedState t (a.frames + BitVec.ofNat 64 (ctx.frame.offset + previous)) := by
      rw [same]
      exact store_slotSame a evaluatedState 0 _ _ base (by decide)
        (allocation_local_slot_separate p image.allocation static.allocation a.frames original.artifactEntry.frameNoWrap
          ctx.frame context.2.2.2.2.2.1 previous offset (result_is_slot ctx.frame previous hp)
          (result_is_slot ctx.frame offset result) different)
    exact slotSame_trans s evaluatedState t _ before after

theorem evaluate_results (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : S4Homes.Recipe.QRet.Static p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64) (expressions : ScopedExpressions.Correct scopeFrame codeBase p image)
    (a : EntryInput) (ir : Config) (ctx : S4Homes.Context)
    (context : S4Homes.Recipe.QRet.ContextAt p image ir ctx)
    (es : List Expr) (offsets : List Nat) (start finish : Nat)
    (slices : ReturnSlices image ctx es offsets start finish)
    (members : ∀ offset ∈ offsets, offset ∈ ctx.frame.results) (distinct : offsets.Nodup)
    (s : FragmentV1Machine.State) (data : S4Homes.Recipe.QRet.DataRel p image a ir s)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start)
    (values : List Value) (evaluated : evalList ir.frame ir.state es = .ok values) :
    ∃ t, PublicSegments.Segment image scopeFrame codeBase s t ∧ S4Homes.Recipe.QRet.DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧
      offsets.length = values.length ∧
      (∀ offset value, (offset, value) ∈ offsets.zip values →
        SlotInitialized t (a.frames + BitVec.ofNat 64 (ctx.frame.offset + offset)) ∧
        t.machine.mem.readLE (a.frames + BitVec.ofNat 64 (ctx.frame.offset + offset)) 8 = valueBits value) ∧
      ∀ previous ∈ ctx.frame.results, previous ∉ offsets →
        SlotSame s t (a.frames + BitVec.ofNat 64 (ctx.frame.offset + previous)) := by
  induction slices generalizing s values with
  | nil atByte =>
    have empty : values = [] := (Except.ok.inj evaluated).symm
    subst values
    refine ⟨s, PublicSegments.refl image scopeFrame codeBase s, data, pc, rfl, ?_, ?_⟩
    · intro offset value member; cases member
    · intro previous hp hn
      exact ⟨rfl, fun _ _ => rfl⟩
  | cons expr offset rest offsets start middle finish recipeExpression store tail ih =>
    cases first : Showcase.FragmentV1.eval ir.frame ir.state expr with
    | error message => simp [evalList, first, bind, Except.bind] at evaluated
    | ok value =>
      cases restEval : evalList ir.frame ir.state rest with
      | error message => simp [evalList, first, restEval, bind, Except.bind] at evaluated
      | ok restValues =>
        have same : value :: restValues = values := by
          simpa [evalList, first, restEval, bind, Except.bind, pure, Except.pure] using evaluated
        subst values
        obtain ⟨middleState, firstSegment, middleData, middlePC, stored, initialized, preserved⟩ :=
          encoded_result_value scopeFrame codeBase p candidate image static smallFrame smallImage expressions a ir s ctx expr start middle value context data
            recipeExpression pc first offset (members offset (by simp)) store
        obtain ⟨t, restSegment, restData, endPC, arity, results, retained⟩ :=
          ih (fun x hx => members x (by simp [hx])) distinct.of_cons middleState middleData middlePC restValues restEval
        refine ⟨t, PublicSegments.trans firstSegment restSegment, restData, endPC, by simpa using arity, ?_, ?_⟩
        · intro target result member
          rcases List.mem_cons.mp member with head | later
          · rcases Prod.mk.inj head with ⟨targetEq, valueEq⟩
            rw [targetEq, valueEq]
            have frame := retained offset (members offset (by simp)) (List.nodup_cons.mp distinct).1
            exact ⟨slotSame_initialized middleState t _ frame initialized, frame.1.trans stored⟩
          · exact results target result later
        · intro previous hp hn
          have different : previous ≠ offset := by intro eq; exact hn (by simp [eq])
          have tailNot : previous ∉ offsets := fun hx => hn (by simp [hx])
          exact slotSame_trans s middleState t _ (preserved previous hp different) (retained previous hp tailNot)


#print axioms evaluate_results
end SClean.Split.Values.Source.ScopedReturn
