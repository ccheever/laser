import S4Shape.V2.Prep.ScanFrameModel

-- @ref LLP 0002.003#118-s4-the-route — cancel the existing S3 frame-store log against its complete template run to derive the remaining scratch-slot footprint, closing all template helper sites.
namespace S4Shape.Callee.ScanTemplateSites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.Symbolic Simple Scanners
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false

 theorem frame_source : FrameSource := by
  intro a entry c count pre reached same callers live tokens dst args site rest pending
  obtain ⟨arg0,arg1,index,depth,pending',indexBound,read0,read1⟩ := source_bound pre reached same live tokens pending
  obtain ⟨ba,binding0⟩ := read_binding read0
  obtain ⟨bb,binding1⟩ := read_binding read1
  have liveSource : Scanners.Live c := ⟨fun b member => (live.bounds b member).1,live.fresh,
    by rw [live.function]; decide,
    fun saved member => Nat.lt_trans (by decide) (live.callers saved member)⟩
  let parent := {c with todo := rest}
  let base := frameCallee a parent index depth
  let setup : CallSetup lexerS3 LaserFragment.fn_946 c base :=
    ⟨[],"frame",[.buffer "toks",.value (.local arg0),.value (.local arg1)],site,rest,pending',rfl,
      frame_prepare (c := parent) tokens liveSource arg0 arg1 ba bb binding0 read0 binding1 read1⟩
  have tokensBase : Tokens a base := frame_tokens tokens
  have readyBase : FrameReady LaserFragment.fn_946 base := frame_ready liveSource
  have inputsBase := frame_inputs a parent index depth
  obtain ⟨t,n,path,frame,scope,modelLog⟩ := model_run tokensBase readyBase inputsBase indexBound
  have prefix_ := reached.trans ((Steps.single setup.step).trans path)
  obtain ⟨run⟩ := template_frozen a entry pre
  obtain ⟨start,limit,committed,scratch,slots,entryReady,restPre⟩ := pre
  have fullPre : TemplatePre a entry := ⟨start,limit,committed,scratch,slots,entryReady,restPre⟩
  have bound := nested_before_return entryReady.2 (Round3.template_oldActivation entryReady.2) run prefix_ (by
    rw [scope]
    exact ⟨⟨c.frame,rest,[]⟩,by simp [base,frameCallee,parent],same⟩)
  obtain ⟨beforeDelta,beforeLog⟩ := safe_path_log reached (by omega) run.safe
  have remaining := cancel_prefix prefix_ run.segment.path (Nat.le_of_lt bound)
  have safeRemaining := access_safe_suffix prefix_ (Nat.le_of_lt bound) run.safe
  obtain ⟨tailDelta,tailLog⟩ := safe_path_log remaining (Nat.le_refl _) safeRemaining
  obtain ⟨later,firstLog⟩ := model_first_event a base.state index depth
  have actualLog : t.state.accesses = later ++ firstEvent a index :: c.state.accesses := by
    rw [modelLog,firstLog]
    rfl
  obtain ⟨allDelta,allLog,writeBound⟩ := run.effect.2.2.2.2.2.2.2.2
  have deltaEq : allDelta = tailDelta ++ later ++ firstEvent a index :: beforeDelta := by
    apply List.append_cancel_right (bs := entry.state.accesses)
    rw [←allLog,tailLog,actualLog,beforeLog]
    simp only [List.append_assoc,List.cons_append]
  have member : firstEvent a index ∈ allDelta := by simp [deltaEq]
  have written : templateWrites a entry (tokenAddress a index 0) := by
    have h := writeBound (firstEvent a index) member rfl 0 (by change 0 < 4; decide)
    simpa [firstEvent,templateRow] using h
  exact ⟨⟨arg0,arg1,index,depth,site,rest,pending',indexBound,read0,read1,
    template_covers_slot fullPre tokens indexBound written⟩⟩

 theorem template_call_sites (interface : SameInterface q)
    (atLookup : q.function "at" = .ok LaserFragment.fn_944)
    (frameLookup : q.function "frame" = .ok LaserFragment.fn_946) :
    CallSites q templateRow (Sync templateWrites []) Bool LiteWire.templateCallees (fun _ => True) :=
  call_sites_of_frame_source interface atLookup frameLookup frame_source

#print axioms frame_source
#print axioms template_call_sites
end S4Shape.Callee.ScanTemplateSites

namespace S4Shape.V2.ScanJoint.Sites
 theorem template_call_sites : Quoted.Template.CallSites :=
   Callee.ScanTemplateSites.template_call_sites interface (by rfl) (by rfl)
 theorem lite_template_call_sites :
    Callee.CallSites Callee.Lite.program Callee.templateRow (Callee.Sync Callee.templateWrites [])
      Bool Callee.LiteWire.templateCallees (fun _ => True) :=
   Callee.ScanTemplateSites.template_call_sites Callee.Lite.interface (by rfl) (by rfl)
#print axioms template_call_sites
#print axioms lite_template_call_sites
end S4Shape.V2.ScanJoint.Sites
