import Validator.Showcase.LexerLeaf.Scanners.TemplateFrameStep
import Validator.Showcase.LexerLeaf.Scanners.TemplateAtStep
import Validator.Showcase.LexerLeaf.Scanners.TemplateStoreSteps
import Validator.Showcase.LexerLeaf.Scanners.TemplateQuoteStep

/-!
[inferred] Every successful symbolic template atom has a concrete checked execution.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — summarized calls and initialized scratch actions.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
variable {start limit scratch slots committed frames cursor : Nat} {a : EntryInput} {before c : Config} {env env' : Env × Depths}

theorem template_action_sound (source : Source a before) (tokens : Tokens a before) (live : Live before)
    (tail : TemplateTail a committed scratch slots) (prefixTokens : TokenPrefix a before committed) (hl : limit ≤ a.n)
    (shape : c.frame.bindings.map (·.decl) = LaserFragment.fn_947.locals) (distinct : CellDistinct c.frame)
    (rel : TemplateRelation a before scratch slots c.frame c.state env.2) (scope : c.callers = before.callers)
    (agree : Agrees c.frame c.state env.1) (action : TemplateAction)
    (run : templateActionExec a before.state.mem start limit scratch slots env action = .ok (env',flow)) :
    ∃ t, Checked lexerS3 a action.stmt c flow.exit flow.values t ∧ t.frame = c.frame ∧
      TemplateRelation a before scratch slots t.frame t.state env'.2 ∧ Agrees t.frame t.state env'.1 ∧ ExitStack flow c t := by
  rcases env with ⟨env,model⟩
  rcases env' with ⟨env',model'⟩
  cases action with
  | frame index depthArg site =>
    rcases bind_ok.mp run with ⟨i,hi,run⟩
    rcases bind_ok.mp run with ⟨depth,hd,run⟩
    split at run
    next bounds =>
      simp only [Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at run
      rcases run with ⟨⟨rfl,rfl⟩,rfl⟩
      obtain ⟨t,path,hframe,rel',agree'⟩ := template_frame_step tokens live tail prefixTokens rel scope agree bounds.1 bounds.2 index depthArg site hi hd
      exact ⟨t,path,hframe,rel',agree',trivial⟩
    next bad => contradiction
  | «at» arg dst site =>
    rcases bind_ok.mp run with ⟨i,hi,run⟩
    rcases bind_ok.mp run with ⟨decl,hd,run⟩
    have declared : LaserFragment.fn_947.locals.find? (·.name == dst) = some decl := by
      cases he : LaserFragment.fn_947.locals.find? (·.name == dst) <;> simp_all [Option.toExcept]
    split at run
    next type =>
      rcases bind_ok.mp run with ⟨out,hput,run⟩
      simp only [Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at run
      rcases run with ⟨⟨rfl,rfl⟩,rfl⟩
      obtain ⟨t,path,hframe,rel',agree'⟩ := template_at_step source live shape distinct rel scope agree arg dst site hi declared type hput
      exact ⟨t,path,hframe,rel',agree',trivial⟩
    next bad => contradiction
  | source dst index check =>
    rcases bind_ok.mp run with ⟨v,hv,run⟩
    rcases bind_ok.mp run with ⟨i,hi,run⟩
    have evaluated : (Symbolic.eval env (templateLengths a) index >>= Value.asNat) = .ok i := by rw [hv]; exact hi
    split at run
    next bound =>
      rcases bind_ok.mp run with ⟨out,hput,run⟩
      simp only [Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at run
      rcases run with ⟨⟨rfl,rfl⟩,rfl⟩
      obtain ⟨t,path,hframe,rel',agree'⟩ := template_source_step source tokens shape distinct rel agree evaluated bound hput check
      exact ⟨t,path,hframe,rel',agree',trivial⟩
    next bad => contradiction
  | depth dst index check =>
    rcases bind_ok.mp run with ⟨v,hv,run⟩
    rcases bind_ok.mp run with ⟨i,hi,run⟩
    have evaluated : (Symbolic.eval env (templateLengths a) index >>= Value.asNat) = .ok i := by rw [hv]; exact hi
    split at run
    next bounds =>
      rcases bind_ok.mp run with ⟨depth,hd,run⟩
      have known : model (i-scratch) = some depth := by
        cases he : model (i-scratch) <;> simp_all [Option.toExcept]
      rcases bind_ok.mp run with ⟨out,hput,run⟩
      simp only [Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at run
      rcases run with ⟨⟨rfl,rfl⟩,rfl⟩
      obtain ⟨t,path,hframe,rel',agree'⟩ := template_depth_step tokens shape distinct tail rel agree evaluated source bounds.1 bounds.2 known hput check
      exact ⟨t,path,hframe,rel',agree',trivial⟩
    next bad => contradiction
  | store index valueExpr check =>
    rcases bind_ok.mp run with ⟨v,hv,run⟩
    rcases bind_ok.mp run with ⟨i,hi,run⟩
    have evaluated : (Symbolic.eval env (templateLengths a) index >>= Value.asNat) = .ok i := by rw [hv]; exact hi
    rcases bind_ok.mp run with ⟨value,hvalue,run⟩
    cases value with
    | bits w bits =>
      cases w <;> try contradiction
      rcases bind_ok.mp run with ⟨depth,hd,run⟩
      have depthEq : depth = bits := by simpa only [Pure.pure,Except.pure,Except.ok.injEq] using hd.symm
      subst depth
      split at run
      next bounds =>
        rcases bind_ok.mp run with ⟨old,hold,run⟩
        have known : model (i-scratch) = some old := by
          cases he : model (i-scratch) <;> simp_all [Option.toExcept]
        simp only [Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at run
        rcases run with ⟨⟨rfl,rfl⟩,rfl⟩
        obtain ⟨t,path,hframe,rel',agree'⟩ := template_store_step tokens source tail rel agree evaluated hvalue bounds.1 bounds.2 known check
        exact ⟨t,path,hframe,rel',agree',trivial⟩
      next bad => contradiction
    | _ => contradiction
  | checkIndex index check =>
    rcases bind_ok.mp run with ⟨v,hv,run⟩
    rcases bind_ok.mp run with ⟨i,hi,run⟩
    have evaluated : (Symbolic.eval env (templateLengths a) index >>= Value.asNat) = .ok i := by rw [hv]; exact hi
    split at run
    next bounds =>
      simp only [Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at run
      rcases run with ⟨⟨rfl,rfl⟩,rfl⟩
      exact ⟨c,template_check_step tokens source tail rel agree evaluated bounds.1 bounds.2 check,rfl,rel,agree,trivial⟩
    next bad => contradiction
  | quote =>
    rcases bind_ok.mp run with ⟨first,hfirst,run⟩
    rcases bind_ok.mp run with ⟨frames,hframes,run⟩
    rcases bind_ok.mp run with ⟨s,hs,run⟩
    rcases bind_ok.mp run with ⟨l,hlRead,run⟩
    rcases bind_ok.mp run with ⟨sc,hsc,run⟩
    split at run
    next bounds =>
      simp only [Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at run
      rcases run with ⟨⟨rfl,rfl⟩,rfl⟩
      have readNat : ∀ name v, templateRead64 env name = .ok v → c.frame.read c.state name = .ok (u64 v.toNat) := by
        intro name v h
        simpa only [u64,BitVec.ofNat_toNat,BitVec.setWidth_eq] using agree _ _ (read64_ok h)
      have input : Inputs c (quoteEnv start limit scratch frames.toNat first.toNat) := by
        intro pair hp
        simp only [quoteEnv,List.mem_cons,List.mem_nil_iff,or_false] at hp
        rcases hp with rfl|rfl|rfl|rfl|rfl
        · simpa only [bounds.1] using readNat _ _ hs
        · simpa only [bounds.2.1] using readNat _ _ hlRead
        · simpa only [bounds.2.2.1] using readNat _ _ hsc
        · exact readNat _ _ hframes
        · exact readNat _ _ hfirst
      obtain ⟨t,path,hframe,rel',agree'⟩ := template_quote_step source live shape distinct rel scope input bounds.2.2.2 hl
      exact ⟨t,path,hframe,rel',agree',trivial⟩
    next bad => contradiction

#print axioms template_action_sound
end Validator.Showcase.FragmentV1.Lexer.Scanners
