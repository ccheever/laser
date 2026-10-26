import S4Shape.V2.ScanJoint.FrameTrace

-- @ref LLP 0002.003#118-s4-the-route — specialize round 3's unchanged template replay to V2, retaining store order through its at and frame calls.
namespace S4Shape.V2.ScanJoint.Quoted.Template
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee
open HelperTrace
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def CallSites : Prop :=
  Callee.CallSites shapeProgram templateRow (Callee.Sync templateWrites [])
    Bool LiteWire.templateCallees (fun _ => True)

theorem template_traced (sites : CallSites) :
    TracedRefines shapeProgram LaserFragment.fn_947 TemplatePre templateWrites [] := by
  let interface : SameInterface shapeProgram := ⟨layouts_eq,constants_eq,entry_eq⟩
  apply traced_of_replay templateWrites [] template_frozen (Round3.template_ordinary_rows interface)
  · intro i
    exact internal_traces interface (Round3.template_regions interface i) (Round3.template_source i)
  · intro i budget c d final pair call positive path stopped
    obtain ⟨key,permitted,setup,sameInput,resume⟩ := sites i budget c d final pair.1 call positive path stopped
    cases key with
    | false =>
      obtain ⟨run⟩ := at_traced interface (by rfl) setup.entry
      exact traced_call_cut pair setup run path sameInput resume
    | true =>
      obtain ⟨run⟩ := frame_traced interface setup.entry
      exact traced_call_cut pair setup run path sameInput resume

theorem template_refines (sites : CallSites) : templateRow.Refines shapeProgram :=
  traced_refines (template_traced sites)

#print axioms template_traced
#print axioms template_refines
end S4Shape.V2.ScanJoint.Quoted.Template
