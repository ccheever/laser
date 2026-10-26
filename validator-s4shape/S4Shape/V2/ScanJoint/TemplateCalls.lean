import S4Shape.V2.ScanJoint.TemplateTail
import S4Shape.V2.ScanJoint.TemplateRefinement

-- @ref LLP 0002.003#118-s4-the-route — derive the actual template call and its ordered writes from the unchanged helper replay and prepared resumption.
namespace S4Shape.V2.ScanJoint.Quoted.Template
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open ScanProgress (BodyPoint LoadedPoint)
open S4Shape.Callee (PreparedPair ResumeData)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

def Calls : Prop :=
  ∀ (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (q : Point o b r .template (arm false .template) (arm true .template)) (tp : CallPoint q),
    ∃ setup : PreparedPair shapeProgram LaserFragment.fn_947 LaserFragment.fn_947 S4Shape.Callee.TemplatePre tp.frozen tp.variant,
      setup.entry.af = o.af ∧ setup.entry.av = o.av ∧
      ResumeData setup S4Shape.Callee.templateWrites [] (fun f v => Nonempty (ReturnedData tp f v))

theorem invocation_of_calls
    (template : HelperTrace.TracedRefines shapeProgram LaserFragment.fn_947
      S4Shape.Callee.TemplatePre S4Shape.Callee.templateWrites []) (calls : Calls) : Invocation := by
  intro o b r q tp
  obtain ⟨setup,inputF,inputV,resume⟩ := calls o b r q tp
  obtain ⟨run⟩ := template setup.entry
  obtain ⟨f,v,returnedF,returnedV,related⟩ := resume run.values run.frozenExit run.variantExit
    run.frozenCount run.variantCount run.frozenRun run.variantRun run.exitPair
  obtain ⟨ws,traceF,traceV⟩ := run.stores
  exact ⟨f,v,⟨inputF ▸ call_path setup.frozen run.frozenRun run.frozenSafe run.frozenImmutable returnedF,
    inputV ▸ call_path setup.variant run.variantRun run.variantSafe run.variantImmutable returnedV,
    ws,ScanMemory.call_trace setup.frozen traceF returnedF,ScanMemory.call_trace setup.variant traceV returnedV⟩,related⟩

theorem invocation_of_callSites (sites : CallSites) (calls : Calls) : Invocation :=
  invocation_of_calls (template_traced sites) calls

#print axioms invocation_of_calls
#print axioms invocation_of_callSites
end S4Shape.V2.ScanJoint.Quoted.Template
