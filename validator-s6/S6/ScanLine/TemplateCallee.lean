import S6.ScanLine.CalleeSpec
import S6.ScanLine.CalleeResult
import S6.ScanLine.HeapFields
import Validator.Showcase.LexerCore.ScanTemplateSite

/-!
[inferred] The assumed template joint is paired with S3's existing scratch-tail
footprint and actual Option discriminator. No source-completion premise or
helper proof is added.
-- @ref LLP 0002.003.001#8-the-s6-pilot — conditional template callee boundary.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000

theorem option_result_exact (shape : ∃ value, result = Val.optionSize value)
    (values : Surface.returnValues result = .ok [.bool tag,u64 payload]) :
    result = .optionSize (if tag then some (BitVec.ofNat 64 payload) else none) := by
  obtain ⟨answer,rfl⟩ := shape
  cases answer with
  | none => cases tag <;> first | rfl | cases values
  | some value =>
    cases tag
    · cases values
    · have same : value = BitVec.ofNat 64 payload := by
        have injected := congrArg (fun x => x.toOption.map (fun vs => vs[1]?)) values
        simpa only [Surface.returnValues,Except.toOption,Option.map,List.getElem?_cons_succ,List.getElem?_cons_zero,
          Option.some.injEq,Value.bits.injEq,u64,heq_eq_eq,true_and] using injected
      cases same
      rfl

theorem template_callee_spec (callees : Callees) (a : EntryInput) (c : Config) (entry : Scope)
    (begin finish committed scratch slots : Nat) (ready : FrameReady LaserFragment.fn_947 c)
    (src : Source a c) (tokens : Tokens a c) (inside : begin < finish) (bound : finish ≤ a.n)
    (padding : finish+1 ≤ a.n+64) (tail : TemplateTail a committed scratch slots) (room : finish-begin ≤ slots)
    (prefix_ : TokenPrefix a c committed)
    (inputs : Inputs c [("start@1450",u64 begin),("limit@1463",u64 finish),("scratch@1476",u64 scratch)])
    (contract : Joint.Entry.template_end a {c with callers := stoppedCallers c.callers} entry) :
    ∃ (tag : Bool) (payload : Nat) (t : Config) (final : Scope),
      Checked lexerS3 a LaserFragment.fn_947.body c .returned [.bool tag,u64 payload] {t with callers := c.callers} ∧
      t.frame = c.frame ∧
      Effect LaserFragment.fn_947 c {t with callers := c.callers} (TokenRange a scratch (finish-begin)) ∧
      TemplateAnswer begin finish tag payload ∧ TokenPrefix a t committed ∧
      BodyPath fullLayouts fullProgram templateEnd.body entry
        (.returned (.optionSize (if tag then some (BitVec.ofNat 64 payload) else none))) final ∧
      SharedStateAgree LaserFragment.fn_947 c.frame t.state final.context ∧
      final.context.heap = {entry.context.heap with mem := t.state.mem,initialized := t.state.initialized} := by
  let guarded := {c with callers := stoppedCallers c.callers}
  let post : List Value → Config → Prop := fun values t =>
    (values = [.bool false,u64 0] ∨ ∃ value, values = [.bool true,u64 value] ∧ begin < value ∧ value ≤ finish) ∧
      Effect LaserFragment.fn_947 guarded t (TokenRange a scratch (finish-begin)) ∧ TokenPrefix a t committed
  have specification : ∃ values t, Checked lexerS3 a LaserFragment.fn_947.body guarded .returned values t ∧ post values t := by
    obtain ⟨mode,values,t,count,segment,post,safe,immutable⟩ :=
      (helper_summaries a).template_end guarded begin finish committed scratch slots LaserFragment.fn_947 template_lookup guarded
        ⟨ready.1,⟨rfl,frame_ready_stopped ready⟩,src,tokens,inside,bound,padding,tail,room,prefix_,inputs⟩
    cases mode <;> simp only [Posts.at,returns] at post
    exact ⟨values,t,⟨count,segment,safe,immutable⟩,post.1,post.2.1,post.2.2.1⟩
  obtain ⟨values,t,result,final,checked,frame,callers,body,_,returns,shared,answer,effect,prefix_⟩ :=
    normal_with_spec callees.template_end_joint.1 ready contract specification
  obtain ⟨tag,payload,equal,meaning⟩ : ∃ tag payload, values = [.bool tag,u64 payload] ∧ TemplateAnswer begin finish tag payload := by
    rcases answer with equal | ⟨last,equal,lower,upper⟩
    · exact ⟨false,0,equal,Or.inl ⟨rfl,rfl⟩⟩
    · exact ⟨true,last,equal,Or.inr ⟨rfl,lower,upper⟩⟩
  subst values
  have sourceBody : BodyPath fullLayouts fullProgram templateEnd.body entry (.returned result) final := body
  have same := option_result_exact (ResultShape.option_value template_result_shape sourceBody) returns
  subst result
  exact ⟨tag,payload,t,final,checked,frame,⟨frame,rfl,effect.2.2⟩,meaning,prefix_,sourceBody,shared,
    heap_eq (body_heap_private sourceBody) shared.1.symm shared.2.1.symm⟩

#print axioms template_callee_spec
end S6.ScanLine
