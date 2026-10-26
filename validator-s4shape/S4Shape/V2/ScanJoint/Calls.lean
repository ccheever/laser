import S4Shape.V2.ScanJoint.Trace
import S4Shape.Callee.PrepResume
import S4Shape.Callee.Vendor

-- @ref LLP 0002.003#118-s4-the-route — prepared calls are relation hypotheses; their actual executions, safety and ordered traces follow from the named callee refinements.
namespace S4Shape.V2.ScanJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open ScanProgress (Path)
open S4Shape.Callee (PreparedPair ResumeData CallSetup)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem call_path (setup : CallSetup p fn c base)
    (segment : Segment p fn.body base .returned vs t n)
    (safe : AccessSafe p a n {base with todo := .stmt fn.body :: base.todo})
    (immutable : ImmutablePreserved p a base.state.mem t.state.mem)
    (returned : returnValues t vs = .ok (.next f)) : Path p a c f := by
  obtain ⟨prefix_⟩ := S4Shape.Callee.call_prefix setup segment safe immutable returned
  have scope : t.callers = base.callers := by cases segment <;> assumption
  have resumed := setup.resumed scope returned
  exact ⟨prefix_.count,prefix_.steps,prefix_.safe,prefix_.immutable,resumed.1,resumed.2.2⟩

theorem read_call
    (refines : S4Shape.Callee.FunctionRefines shapeProgram fn vn P (fun _ _ _ => False) [])
    (setup : PreparedPair shapeProgram fn vn P c d)
    (inputF : setup.entry.af = o.af) (inputV : setup.entry.av = o.av)
    (resume : ResumeData setup (fun _ _ _ => False) [] R) :
    ∃ f v, PairedPath o c d f v ∧ R f v := by
  let i := setup.entry
  obtain ⟨vs,t,u,n,k,runF,runV,safeF,safeV,immutableF,immutableV,exit_⟩ :=
    refines i.af i.av i.frozen i.variant i.pre i.entries i.same i.contract i.pools
  obtain ⟨f,v,returnedF,returnedV,related⟩ := resume vs t u n k runF runV exit_
  have pathF := call_path setup.frozen runF safeF immutableF returnedF
  have pathV := call_path setup.variant runV safeV immutableV returnedV
  have traceF := trace_nil_of_effect
    (show Path lexerS3 i.af {i.frozen with todo := .stmt fn.body :: i.frozen.todo} t from
      ⟨n,runF.path,safeF,immutableF,exit_.2.2.2.1.1,exit_.2.2.2.1.2.1⟩)
    exit_.2.2.2.1
  have traceV := trace_nil_of_effect
    (show Path shapeProgram i.av {i.variant with todo := .stmt vn.body :: i.variant.todo} u from
      ⟨k,runV.path,safeV,immutableV,exit_.2.2.2.2.1,exit_.2.2.2.2.2.1⟩)
    exit_.2.2.2.2
  exact ⟨f,v,⟨inputF ▸ pathF,inputV ▸ pathV,[],
    ScanMemory.call_trace setup.frozen traceF returnedF,
    ScanMemory.call_trace setup.variant traceV returnedV⟩,related⟩

theorem vendor_call (vendor : S4Shape.Callee.VendorRefines shapeProgram)
    (setup : PreparedPair shapeProgram LaserFragment.fn_949 LaserFragment.fn_949
      S4Shape.Callee.VendorPre c d)
    (inputF : setup.entry.af = o.af) (inputV : setup.entry.av = o.av)
    (resume : ResumeData setup (fun _ _ _ => False) [] R) :
    ∃ f v, PairedPath o c d f v ∧ R f v :=
  read_call vendor setup inputF inputV resume

theorem ident_call (ident : IdentRefines)
    (setup : PreparedPair shapeProgram LaserFragment.fn_945 shapeIdent IdentPre c d)
    (inputF : setup.entry.af = o.af) (inputV : setup.entry.av = o.av)
    (resume : ResumeData setup (fun _ _ _ => False) [] R) :
    ∃ f v, PairedPath o c d f v ∧ R f v :=
  read_call ident setup inputF inputV resume

theorem emit_call (emit : EmitRefines)
    (setup : PreparedPair shapeProgram LaserFragment.fn_933 shapeEmit EmitPre c d)
    (inputF : setup.entry.af = o.af) (inputV : setup.entry.av = o.av)
    (resume : ResumeData setup emitWrites ["s@989.ntok"] R) :
    ∃ f v, PairedPath o c d f v ∧ R f v := by
  let i := setup.entry
  obtain ⟨vs,t,u,n,k,runF,runV,safeF,safeV,immutableF,immutableV,exit_⟩ :=
    emit i.af i.av i.frozen i.variant i.pre i.entries i.same i.contract i.pools
  obtain ⟨f,v,returnedF,returnedV,related⟩ := resume vs t u n k runF runV exit_
  let runs : PairedRuns LaserFragment.fn_933 shapeEmit i.af i.av i.frozen i.variant :=
    ⟨vs,vs,t,u,n,k,runF,runV,safeF,safeV,immutableF,immutableV⟩
  have traces := ScanMemory.emit_call_traces setup runs returnedF returnedV
  exact ⟨f,v,⟨inputF ▸ call_path setup.frozen runF safeF immutableF returnedF,
    inputV ▸ call_path setup.variant runV safeV immutableV returnedV,traces⟩,related⟩

#print axioms vendor_call
#print axioms ident_call
#print axioms emit_call
end S4Shape.V2.ScanJoint
