import Validator.Showcase.LexerLeaf.Scanners.TemplateEnv
import Validator.Showcase.LexerLeaf.Scanners.AtInvoke

/-!
[inferred] Lookahead within a writing scanner uses the unchanged C1 at summary.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — source snapshot across template writes.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
variable {a : EntryInput} {before c : Config} {env env' : Env} {model : Depths} {i : BitVec 64}

theorem template_at_step (source : Source a before) (live : Live before)
    (shape : c.frame.bindings.map (·.decl) = LaserFragment.fn_947.locals) (distinct : CellDistinct c.frame)
    (rel : TemplateRelation a before scratch slots c.frame c.state model) (scope : c.callers = before.callers)
    (agree : Agrees c.frame c.state env) (arg dst : Name) (site : Site)
    (argRead : templateRead64 env arg = .ok i)
    (declared : LaserFragment.fn_947.locals.find? (·.name == dst) = some decl)
    (type : decl.ty = .int .w8 .unsigned .machine)
    (put : templatePut env dst (u8 (if i.toNat < a.n+64 then byteAt a before.state.mem i.toNat else 0)) = .ok env') :
    ∃ t, Checked lexerS3 a (TemplateAction.at arg dst site).stmt c .normal [] t ∧ t.frame = c.frame ∧
      TemplateRelation a before scratch slots t.frame t.state model ∧ Agrees t.frame t.state env' := by
  obtain ⟨_,_,unprotected,_,rfl⟩ := template_put_ok put
  have sourceC := template_relation_source source rel
  have liveC := template_relation_live live scope rel
  have hr := agree _ _ (read64_ok argRead)
  obtain ⟨ba,hba⟩ := read_binding hr
  obtain ⟨bd,hbd,hbdDecl⟩ := binding_of_decl shape declared
  obtain ⟨t,path,hframe,effect,hread,hother⟩ := call_at sourceC distinct liveC.rank liveC.ranks liveC.bounds liveC.fresh
    arg dst ba bd site hba hr hbd ((congrArg Local.ty hbdDecl).trans type) unprotected
  have hm : t.state.mem = c.state.mem := effect.memory
  have hi : t.state.initialized = c.state.initialized := effect.initialized
  have hframes : FramesAgree a scratch slots t model := by
    simpa only [FramesAgree,Initialized,hm,hi] using template_relation_frames rel
  refine ⟨t,path,hframe,template_relation_of_step rel hframe (AllocEffect.of_read effect) hframes,?_⟩
  have resultRead : t.frame.read t.state dst = .ok (u8 (if i.toNat < a.n+64 then byteAt a before.state.mem i.toNat else 0)) := by
    rw [hframe]
    have same := template_relation_source_same source rel
    by_cases bound : i.toNat < a.n+64
    · simpa only [if_pos bound,byteAt,same i.toNat bound] using hread
    · simpa only [if_neg bound] using hread
  intro name value hget
  by_cases same : name = dst
  · subst name
    have hv : value = u8 (if i.toNat < a.n+64 then byteAt a before.state.mem i.toNat else 0) := by
      simpa [Symbolic.read,List.find?,Option.toExcept] using hget.symm
    subst value
    exact resultRead
  · have hg : Symbolic.read env name = .ok value := by
      simpa [Symbolic.read,List.find?,Option.toExcept,show (dst == name) = false from beq_eq_false_iff_ne.mpr (Ne.symm same)] using hget
    rw [hframe,hother name same]
    exact agree name value hg

#print axioms template_at_step
end Validator.Showcase.FragmentV1.Lexer.Scanners
