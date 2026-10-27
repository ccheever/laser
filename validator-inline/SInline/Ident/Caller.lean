import SInline.Ident.Admission

/-!
[inferred] Close the identifier comparison from ordinary caller facts. The
new frame's cloned parameters may be stale or uninitialized: the generic
construct snapshots both original arguments before reading a cloned home.
-- @ref LLP 0002.003#118-s4-the-route — discharge helper entry rows without assuming prepared frames or completed runs.
-/
namespace SInline.Ident.Caller
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
open S4Shape.Callee
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000

 theorem target_context (a : EntryInput) (source target : Config)
    (live : LiveFrame inlineScan target)
    (view : SourceView S4Shape.V2.shapeProgram a source)
    (names : distinct (source.frame.buffers.map (·.name)) = true)
    (buffers : target.frame.buffers = source.frame.buffers)
    (publicState : Operational.PublicState source.state target.state) : RangeContext a target := by
  have sourceContract : InputContract lexerS3 a source.state.mem := by
    rw [←S4Shape.V2.input_contract_eq]
    exact view.1
  have targetContract : InputContract inlineProgram a target.state.mem := by
    rw [Primitive.interface.contract,←publicState.memory]
    exact sourceContract
  have viewTarget : Primitive.VSource a target := by
    refine ⟨targetContract,?_,?_⟩
    · simpa only [Frame.buffer,buffers] using view.2.1
    · intro i upper
      rw [←publicState.initialized]
      exact view.2.2 i upper
  have rank : 0 < callRank target.frame.function := by rw [live.function]; decide
  have ranks : ∀ caller ∈ target.callers, 0 < callRank caller.frame.function := by
    intro caller member
    have upper := live.callers caller member
    change 3 < callRank caller.frame.function at upper
    omega
  exact ⟨viewTarget,live.shape,live.distinct,
    ⟨fun b member => (live.bounds b member).1,live.fresh,rank,ranks⟩,
    by simpa only [buffers] using names⟩

 theorem equivalent (a : EntryInput) (source target : Config) (start limit : Nat)
    (sourceLive : LiveFrame S4Shape.V2.shapeScan source)
    (targetLive : LiveFrame inlineScan target)
    (view : SourceView S4Shape.V2.shapeProgram a source)
    (pools : S4Shape.Callee.PoolsReady S4Shape.V2.shapeProgram a source)
    (names : distinct (source.frame.buffers.map (·.name)) = true)
    (buffers : target.frame.buffers = source.frame.buffers)
    (reads : Operational.Reads id source.frame source.state target.frame target.state)
    (publicState : Operational.PublicState source.state target.state)
    (first : source.frame.read source.state "i@1393" = .ok (u64 start))
    (last : source.frame.read source.state "end@1289" = .ok (u64 limit))
    (lower : start ≤ limit) (upper : limit ≤ a.n) :
    ∃ sourceAfter targetAfter result,
      Nonempty (Prefix S4Shape.V2.shapeProgram a
        {source with todo := .stmt Sites.ident00.statement::source.todo} sourceAfter) ∧
      Checked inlineProgram a Sites.ident00.expanded target .normal [] targetAfter ∧
      sourceAfter.frame = source.frame ∧ targetAfter.frame = target.frame ∧
      sourceAfter.todo = source.todo ∧ sourceAfter.callers = source.callers ∧
      targetAfter.callers = target.callers ∧
      sourceAfter.frame.read sourceAfter.state "$callResult71" = .ok (u64 result) ∧
      targetAfter.frame.read targetAfter.state "$callResult71" = .ok (u64 result) ∧
      Operational.Reads id sourceAfter.frame sourceAfter.state targetAfter.frame targetAfter.state ∧
      Operational.PublicState sourceAfter.state targetAfter.state := by
  have prepared := Admission.prepare a source start limit sourceLive view names first last
  have context := Admission.context a source start limit sourceLive view pools names prepared
  have lengths : ∀ n, Sound (Showcase.FragmentV1.eval source.frame source.state (.len n))
      (Showcase.FragmentV1.eval target.frame target.state (.len n)) := by
    intro n
    simp only [Showcase.FragmentV1.eval,Frame.buffer,buffers]
    exact .refl _
  have arguments : ∀ item ∈ items start limit,
      Showcase.FragmentV1.eval source.frame source.state item.expression = .ok item.value := by
    intro item member
    change item ∈ [⟨_,.local "i@1393",u64 start⟩,⟨_,.local "end@1289",u64 limit⟩] at member
    simp only [List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl
    · exact first
    · exact last
  exact call_equivalent a source target start limit sourceLive context prepared
    (target_context a source target targetLive view names buffers publicState) reads publicState lengths arguments lower upper

#print axioms equivalent
end SInline.Ident.Caller
