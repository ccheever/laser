import S4Homes.Recipe.QRet.ReturnMemory
import S4Homes.Recipe.QRet.Contracts
import Validator.Lower.FragmentV1.Simulation.Frames.ExplicitReturn.Evaluate

/-!
[observed] S3's return-result induction with S4 ExpressionCorrect supplied
as a premise. Earlier result slots lie outside all evaluation temporaries.
-- @ref LLP 0002.003#118-s4-the-route — reuse recipeExpression framing and canonical result stores.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.ReturnProof
open Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
open Showcase.FragmentV1 FragmentV1Machine _root_.Validator.Lower.FragmentV1.Recipe
open Simulation.Frames
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 1000000

theorem evaluation_preserves_result (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : QRet.Static p candidate image) (a : EntryInput) (ir : Config)
    (s t : FragmentV1Machine.State) (ctx : S4Homes.Context) (context : QRet.ContextAt p image ir ctx)
    (depth : Nat) (frame : QRet.EvaluationFrame a ctx depth s t)
    (noWrap : a.frames.toNat + p.entry.frameBytes ≤ 2^64)
    (offset : Nat) (member : offset ∈ ctx.frame.results) :
    SlotSame s t (a.frames + BitVec.ofNat 64 (ctx.frame.offset + offset)) := by
  have bytes (j : Nat) (hj : j < 8) := frame
    (a.frames + BitVec.ofNat 64 (ctx.frame.offset + offset) + BitVec.ofNat 64 j)
    (fun k _ bound i hi => result_temporary_separate p image.allocation static.allocation a noWrap
      ctx.frame context.2.2.2.2.2.1 offset member k bound j hj i hi)
  exact ⟨Lower.readLE_congr _ _ _ _ (fun j hj => (bytes j hj).1), fun j hj => (bytes j hj).2⟩

theorem encoded_result_value (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : QRet.Static p candidate image) (expressions : QRet.ExpressionCorrect p image)
    (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State) (ctx : S4Homes.Context)
    (expr : Expr) (startByte endByte : Nat) (value : Value)
    (context : QRet.ContextAt p image ir ctx) (data : QRet.DataRel p image a ir s)
    (slice : QRet.ExpressionSlice image ctx 0 expr startByte endByte)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 startByte)
    (evaluated : Showcase.FragmentV1.eval ir.frame ir.state expr = .ok value)
    (offset : Nat) (result : offset ∈ ctx.frame.results)
    (storeSlice : ∀ j, j < (compactMemoryAt false .x 0 6 (ctx.frame.offset + offset)).length →
      image.intentions[endByte / 4 + j]? = (compactMemoryAt false .x 0 6 (ctx.frame.offset + offset))[j]?) :
    ∃ t, Word.Segment image s t ∧ QRet.DataRel p image a ir t ∧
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
    rw [← QRet.gatherLabels_transport] at gathered'
    have endAt := Simulation.Frames.gatherLabels_bytes _ _ _ _ _ gathered'
    have resolved' := resolved
    rw [← QRet.resolveItems_transport] at resolved'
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
    encoded_result_store p candidate image static a ir evaluatedState evaluatedData ctx.frame context.2.2.2.2.2.1 offset result located
  refine ⟨t, expressionSegment.trans storeSegment, storedData, ?_, stored.trans valueAt, initialized, ?_⟩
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

/-- Exact recipeExpression/store streams. The indices retain full arity. -/
inductive ReturnSlices (image : Image) (ctx : S4Homes.Context) : List Expr → List Nat → Nat → Nat → Prop
  | nil (pc : Nat) : ReturnSlices image ctx [] [] pc pc
  | cons (expr : Expr) (offset : Nat) (rest : List Expr) (offsets : List Nat)
      (start middle finish : Nat)
      (recipeExpression : QRet.ExpressionSlice image ctx 0 expr start middle)
      (store : ∀ j, j < (compactMemoryAt false .x 0 6 (ctx.frame.offset + offset)).length →
        image.intentions[middle / 4 + j]? = (compactMemoryAt false .x 0 6 (ctx.frame.offset + offset))[j]?)
      (tail : ReturnSlices image ctx rest offsets
        (middle + 4 * (compactMemoryAt false .x 0 6 (ctx.frame.offset + offset)).length) finish) :
      ReturnSlices image ctx (expr :: rest) (offset :: offsets) start finish

/-- Full arity and distinct result slots are retained while the stream shrinks. -/
theorem evaluate_results (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : QRet.Static p candidate image) (expressions : QRet.ExpressionCorrect p image)
    (a : EntryInput) (ir : Config) (ctx : S4Homes.Context)
    (context : QRet.ContextAt p image ir ctx)
    (es : List Expr) (offsets : List Nat) (start finish : Nat)
    (slices : ReturnSlices image ctx es offsets start finish)
    (members : ∀ offset ∈ offsets, offset ∈ ctx.frame.results) (distinct : offsets.Nodup)
    (s : FragmentV1Machine.State) (data : QRet.DataRel p image a ir s)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start)
    (values : List Value) (evaluated : evalList ir.frame ir.state es = .ok values) :
    ∃ t, Word.Segment image s t ∧ QRet.DataRel p image a ir t ∧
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
    refine ⟨s, Word.Segment.refl image s, data, pc, rfl, ?_, ?_⟩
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
          encoded_result_value p candidate image static expressions a ir s ctx expr start middle value context data
            recipeExpression pc first offset (members offset (by simp)) store
        obtain ⟨t, restSegment, restData, endPC, arity, results, retained⟩ :=
          ih (fun x hx => members x (by simp [hx])) distinct.of_cons middleState middleData middlePC restValues restEval
        refine ⟨t, firstSegment.trans restSegment, restData, endPC, by simpa using arity, ?_, ?_⟩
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
end Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.ReturnProof
