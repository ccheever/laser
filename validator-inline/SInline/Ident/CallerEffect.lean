import SInline.Ident.Caller

-- @ref LLP 0002.003#118-s4-the-route — retain actual cloned identifier allocation/read effects when joining the scanner relation.
namespace SInline.Ident.Caller
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
open S4Shape.Callee
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000

 theorem equivalent_with_effect (a : EntryInput) (source target : Config) (start limit : Nat)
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
      Operational.PublicState sourceAfter.state targetAfter.state ∧
      AllocReadEffect callerReadonly target.frame target.state targetAfter.state := by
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
  exact call_equivalent_with_effect a source target start limit sourceLive context prepared
    (target_context a source target targetLive view names buffers publicState) reads publicState lengths arguments lower upper

#print axioms equivalent_with_effect
end SInline.Ident.Caller
