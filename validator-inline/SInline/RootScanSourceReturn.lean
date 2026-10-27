import S4Shape.V2.RootJoint.CallsNormalUnique
import S4Shape.V2.RootJoint.CallsScanSource
import SInline.RootScanReturnSuccess

-- @ref LLP 0002.003#118-s4-the-route — identify the actual frozen helper return with S3's closed root scan call and reuse its complete recovery resources.
namespace SInline.RootScan
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Indentation.Scan RootSplit RootSplit.IndentScan
open S4Shape.Callee S4Shape.V2.RootJoint.CallsReadTransport
open Lower.FragmentV1.Simulation
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

 theorem source_resources (setup : Setup a c d s l.pos l.finish (l.finish-l.pos))
    (boundary : ScanBoundary a c l s count savedDepth)
    (runF : Segment lexerS3 LaserFragment.fn_934.body setup.core.source .returned values t n)
    (liveV : LiveFrame inlineRoot d)
    (effectF : Effect LaserFragment.fn_934 setup.core.source t (scanWritesFor a setup.core.entry.frozen) scanMutable)
    (returnedF : returnValues t values = .ok (.next resumedF)) :
    ∃ after code badCol, Resources a resumedF l after count savedDepth code badCol := by
  let parent := {c with todo := setup.core.frozen.rest}
  have ready : ScanBoundary a parent l s count savedDepth :=
    ⟨boundary.facts,Structural.current_todo boundary.current _,boundary.nref,boundary.line,boundary.base,boundary.depth,boundary.depthBound,
      boundary.stack,boundary.saved,boundary.balance,boundary.seen,boundary.first,boundary.second,boundary.arguments⟩
  obtain ⟨known,after,code,badCol,checked,_,resources,_,_⟩ := source_call a parent l s count savedDepth ready
  have control := setup.core.frozen.resumed effectF.2.1 returnedF
  have pending : c.todo = .stmt (scanStatement scanSite) :: setup.core.frozen.rest := by
    have lookup := CallSetup.lookup_ready setup.core.frozen setup.core.readySource (show lexerS3.function LaserFragment.fn_934.name = .ok LaserFragment.fn_934 from rfl)
    have name : setup.core.frozen.name = "scan_line" := (Frames.function_lookup lexerS3 _ _ lookup).2.symm
    simpa only [RootSplit.IndentScan.scanStatement,name,setup.sourceDestinations,setup.sourceArguments,setup.sourceSite] using setup.core.frozen.todo
  have initial : {parent with todo := .stmt (scanStatement scanSite) :: parent.todo} = c := by
    cases c; simp_all only [parent,Config.mk.injEq,true_and,and_self]
  have path := call_steps setup.core.frozen runF returnedF
  have actual : Segment lexerS3 (scanStatement scanSite) parent .normal [] resumedF (n+2) :=
    .normal (initial.symm ▸ path) control.2.1 control.2.2
  have same := normal_segment_unique actual checked.segment
  exact ⟨after,code,badCol,by rw [same]; exact resources⟩

#print axioms source_resources
end SInline.RootScan
