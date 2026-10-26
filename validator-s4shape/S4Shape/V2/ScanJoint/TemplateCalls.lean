import S4Shape.V2.ScanJoint.TemplateTail
import S4Shape.Callee.HelperRows

-- @ref LLP 0002.003#118-s4-the-route — derive the actual template invocation from its named callee refinement and prepared trace/resumption rows.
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
      ResumeData setup S4Shape.Callee.templateWrites [] (fun f v => Nonempty (ReturnedData tp f v)) ∧
      ∀ runs : PairedRuns LaserFragment.fn_947 LaserFragment.fn_947 setup.entry.af setup.entry.av setup.entry.frozen setup.entry.variant,
        ∃ ws, ScanMemory.Trace setup.entry.frozen.state runs.frozenExit.state ws ∧
          ScanMemory.Trace setup.entry.variant.state runs.variantExit.state ws

theorem invocation_of_calls (template : S4Shape.Callee.templateRow.Refines shapeProgram) (calls : Calls) : Invocation := by
  intro o b r q tp
  obtain ⟨setup,inputF,inputV,resume,traces⟩ := calls o b r q tp
  let i := setup.entry
  obtain ⟨vs,t,u,n,k,runF,runV,safeF,safeV,immutableF,immutableV,exit_⟩ :=
    template i.af i.av i.frozen i.variant i.pre i.entries i.same i.contract i.pools
  obtain ⟨f,v,returnedF,returnedV,related⟩ := resume vs t u n k runF runV exit_
  let runs : PairedRuns LaserFragment.fn_947 LaserFragment.fn_947 i.af i.av i.frozen i.variant :=
    ⟨vs,vs,t,u,n,k,runF,runV,safeF,safeV,immutableF,immutableV⟩
  obtain ⟨ws,traceF,traceV⟩ := traces runs
  exact ⟨f,v,⟨inputF ▸ call_path setup.frozen runF safeF immutableF returnedF,
    inputV ▸ call_path setup.variant runV safeV immutableV returnedV,
    ws,ScanMemory.call_trace setup.frozen traceF returnedF,ScanMemory.call_trace setup.variant traceV returnedV⟩,related⟩

#print axioms invocation_of_calls
end S4Shape.V2.ScanJoint.Quoted.Template
