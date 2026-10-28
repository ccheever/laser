import S6.LexSpans.SourceInit
import S6.LexSpans.IRBody

/-!
[inferred] Pair the initial machine paths at the first real loop header. The
source State is the fresh literal, and its heap matches every IR byte/init bit.
-- @ref LLP 0002.003.001#8-the-s6-pilot — start the root loop at an inhabited, actual Scope.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

/-- Complete root header correspondence; State is read by name, never reordered. -/
structure Header (a : EntryInput) (head : RootSplit.Head) (source : Scope) : Prop where
  ir : RootSplit.HeaderInv a head
  params : Parameters a source
  state : Joint.FieldEntry.state source head.s
  count : machineRead source.context source.loans "count" = .ok (Val.nat .size head.count)
  consumed : machineRead source.context source.loans "consumed" = .ok (Val.nat .size a.n)
  writableState : (source.readonly.contains "s" || source.loans.contains "s") = false
  writableCount : (source.readonly.contains "count" || source.loans.contains "count") = false
  writableConsumed : (source.readonly.contains "consumed" || source.loans.contains "consumed") = false
  shared : SharedStateAgree lexSpansFn head.c.frame head.c.state source.context

theorem initial_joint (ready : FrameReady lexSpansFn c) (contract : LexSpansEntry a c entry) :
    ∃ head, RootSplit.Path a {c with todo := [.stmt lexSpansFn.body]} head.c ∧
      Header a head (initializedScope a entry) ∧
      ScanLine.Prefix fullLayouts fullProgram (lexSpans.body.take 10) entry .normal (initializedScope a entry) ∧
      head.previous = none := by
  obtain ⟨head,path,inv,base,count,previous,state,mem,init⟩ := ir_initial_header ready contract.1 contract.2.1
  have params := Parameters.of_entry contract
  have sourceParams := initialized_parameters params
  have sourceState : Joint.FieldEntry.state (initializedScope a entry) head.s := by
    rw [state]
    exact initialized_state params
  have freeCount := params.locals "count" (by decide)
  have freeState := params.locals "s" (by decide)
  have freeCountMem : "count" ∉ entry.loans := by simpa using freeCount
  have freeStateMem : "s" ∉ entry.loans := by simpa using freeState
  have freeConsumed := params.locals "consumed" (by decide)
  have countRead : machineRead (initializedScope a entry).context (initializedScope a entry).loans "count" = .ok (Val.nat .size 1) :=
    (read_bind_other (by decide : "count" ≠ "consumed")).trans (read_bind_scalar (s := literalScope entry) (mutable_ := true) freeCount)
  have consumedRead : machineRead (initializedScope a entry).context (initializedScope a entry).loans "consumed" = .ok (Val.nat .size a.n) :=
    read_bind_scalar (mutable_ := true) freeConsumed
  have memEntry : c.state.mem = entry.context.heap.mem := contract.2.2.2.2.2.2.2.2.2.2.2.1
  have initEntry : c.state.initialized = entry.context.heap.initialized := contract.2.2.2.2.2.2.2.2.2.2.2.2
  have shared : SharedStateAgree lexSpansFn head.c.frame head.c.state (initializedScope a entry).context := by
    refine ⟨mem.trans ?_,init.trans ?_,?_⟩
    · rw [initialization_memory]
      simp only [RootSplit.Init.model,Hoare.storedState,recordAccess,State.markInitialized,memEntry]
    · rw [initialization_initialized]
      simp only [RootSplit.Init.model,Hoare.storedState,recordAccess,State.markInitialized,initEntry]
    · simp [InoutsAgree,lexSpansFn,LaserFragment.fn_935]
  have writableState : ((initializedScope a entry).readonly.contains "s" || (initializedScope a entry).loans.contains "s") = false := by
    simp [initializedScope,attributesScope,indentScope,countScope,literalScope,storeField,S6.ScanLine.bind,freeState,freeStateMem]
  have writableCount : ((initializedScope a entry).readonly.contains "count" || (initializedScope a entry).loans.contains "count") = false := by
    simp [initializedScope,attributesScope,indentScope,countScope,literalScope,storeField,S6.ScanLine.bind,freeCount,freeCountMem]
  have writableConsumed : ((initializedScope a entry).readonly.contains "consumed" || (initializedScope a entry).loans.contains "consumed") = false :=
    writable_bind_mutable freeConsumed
  exact ⟨head,path,⟨inv,sourceParams,sourceState,(by simpa only [count] using countRead),consumedRead,writableState,writableCount,writableConsumed,shared⟩,
    source_initialization contract,previous⟩

#print axioms initial_joint
end S6.LexSpans
