import S6.ScanLine.CallerPaths

/-!
[inferred] The supplied joint is enriched by the existing S3 specification at
the same captured body boundary. A stopped continuation is used only inside
the proof, and the resulting checked path has the original arbitrary callers.
No helper normal/trap theorem is established in this module.
-- @ref LLP 0002.003.001#8-the-s6-pilot — compose a frozen joint with reusable S3 effects.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
variable {c : Config}
variable {post : List Value → Config → Prop}

theorem frame_ready_stopped (ready : FrameReady fn c) :
    FrameReady fn {c with callers := stoppedCallers c.callers} := by
  rcases ready with ⟨function,results,shape,distinct,bounds,roots,params,temps,fresh,ranks⟩
  refine ⟨function,results,shape,distinct,bounds,roots,params,temps,fresh,?_⟩
  intro caller member
  obtain ⟨original,belongs,rfl⟩ := List.mem_map.mp member
  exact ranks original belongs

theorem normal_with_spec (normal : Joint.Normal fn surface contract)
    (ready : FrameReady fn c)
    (inputs : contract a {c with callers := stoppedCallers c.callers} entry)
    (specification : ∃ values t,
      Checked lexerS3 a fn.body {c with callers := stoppedCallers c.callers} .returned values t ∧ post values t) :
    ∃ (values : List Value) (t : Config) (result : Val) (final : Scope),
      Checked lexerS3 a fn.body c .returned values {t with callers := c.callers} ∧
      t.frame = c.frame ∧ t.callers = stoppedCallers c.callers ∧
      BodyPath fullLayouts fullProgram surface.body entry (Joint.bodyFlow surface result) final ∧
      (surface.result = none → result = .unit) ∧ Surface.returnValues result = .ok values ∧
      SharedStateAgree fn c.frame t.state final.context ∧ post values t := by
  obtain ⟨values,t,result,final,checked,frame,callers,body,unit,returns,shared⟩ :=
    normal a {c with callers := stoppedCallers c.callers} entry (frame_ready_stopped ready) inputs
  obtain ⟨specValues,specExit,specPath,post⟩ := specification
  obtain ⟨same,valuesEq⟩ := guarded_checked_unique rfl checked specPath
  subst specExit
  subst specValues
  exact ⟨values,t,result,final,checked_callers_transport checked,frame,callers,body,unit,returns,shared,post⟩

#print axioms normal_with_spec
end S6.ScanLine
