import S6.ScanLine.CalleeSpec
import S6.ScanLine.CalleeResult
import S6.ScanLine.HeapFields

/-!
[inferred] Adapt the assumed number joint to the existing S3 read-only effect
and the boolean source discriminator. The helper joint remains a hypothesis.
-- @ref LLP 0002.003.001#8-the-s6-pilot — compose the overflow call from the frozen callee interface.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000

theorem number_callee_spec (callees : Callees) (c : Config) (entry : Scope)
    (ready : FrameReady LaserFragment.fn_938 c) (contract : Joint.Entry.number_overflows a c entry) :
    ∃ (flag : Bool) (t : Config) (final : Scope),
      Checked lexerS3 a LaserFragment.fn_938.body c .returned [.bool flag] t ∧
      Effect LaserFragment.fn_938 c t (fun _ => False) ∧
      BodyPath fullLayouts fullProgram numberOverflows.body entry (.returned (.bool flag)) final ∧
      final.context.heap = entry.context.heap := by
  obtain ⟨begin,finish,src,pool,number,inputs,sourceRead,beginRead,endRead,locals,heap⟩ := contract
  let guarded := {c with callers := stoppedCallers c.callers}
  let post : List Value → Config → Prop := fun values t =>
    (∃ flag, values = [.bool flag]) ∧ NumberCounters t (finish-begin) ∧
      Effect LaserFragment.fn_938 guarded t (fun _ => False)
  have specification : ∃ values t,
      Checked lexerS3 a LaserFragment.fn_938.body guarded .returned values t ∧ post values t := by
    obtain ⟨mode,values,t,count,segment,post,safe,immutable⟩ :=
      (helper_summaries a).number_overflows guarded begin finish LaserFragment.fn_938 number_lookup guarded
        ⟨ready.1,⟨rfl,frame_ready_stopped ready⟩,src,pool,number,inputs⟩
    cases mode <;> simp only [Posts.at,returns] at post
    exact ⟨values,t,⟨count,segment,safe,immutable⟩,post⟩
  have guardContract : Joint.Entry.number_overflows a guarded entry :=
    ⟨begin,finish,src,pool,number,inputs,sourceRead,beginRead,endRead,locals,heap⟩
  obtain ⟨values,t,result,final,checked,frame,callers,body,_,returns,shared,post⟩ :=
    normal_with_spec callees.number_overflows_joint.1 ready guardContract specification
  obtain ⟨⟨flag,equal⟩,_,effect⟩ := post
  subst values
  have sourceBody : BodyPath fullLayouts fullProgram numberOverflows.body entry (.returned result) final := body
  have sourceResult := ResultShape.boolean_value number_result_shape sourceBody returns
  subst result
  have actualEffect : Effect LaserFragment.fn_938 c {t with callers := c.callers} (fun _ => False) :=
    ⟨frame,rfl,effect.2.2⟩
  have mem : final.context.heap.mem = entry.context.heap.mem := by
    rw [←shared.1]
    exact (funext fun addr => (effect.2.2.2.2.1 addr (by simp)).1).trans heap.1
  have initialized : final.context.heap.initialized = entry.context.heap.initialized := by
    rw [←shared.2.1]
    exact (funext fun addr => (effect.2.2.2.2.1 addr (by simp)).2).trans heap.2
  exact ⟨flag,{t with callers := c.callers},final,checked,actualEffect,sourceBody,
    heap_eq (body_heap_private sourceBody) mem initialized⟩

#print axioms number_callee_spec
end S6.ScanLine
