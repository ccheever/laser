import Validator.Showcase.LexerLeaf.Scanners.TemplateEnv
import Validator.Showcase.LexerLeaf.Scanners.TemplateMemory

/-!
[inferred] Modeled source and frame-depth reads are actual initialized checked loads.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — source snapshot and token model transport.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
variable {a : EntryInput} {before c : Config} {env env' : Env} {model : Depths} {i : Nat}

theorem template_source_step (source : Source a before) (tokens : Tokens a before)
    (shape : c.frame.bindings.map (·.decl) = LaserFragment.fn_947.locals) (distinct : CellDistinct c.frame)
    (rel : TemplateRelation a before scratch slots c.frame c.state model) (agree : Agrees c.frame c.state env)
    (evaluated : (Symbolic.eval env (templateLengths a) index >>= Value.asNat) = .ok i) (bound : i < a.n+64)
    (put : templatePut env dst (u8 (byteAt a before.state.mem i)) = .ok env') (check : Check) :
    ∃ t, Checked lexerS3 a (.load dst "b" index "value" check) c .normal [] t ∧ t.frame = c.frame ∧
      TemplateRelation a before scratch slots t.frame t.state model ∧ Agrees t.frame t.state env' := by
  obtain ⟨decl,declared,unprotected,typed,rfl⟩ := template_put_ok put
  have sourceC := template_relation_source source rel
  have tokensC := template_relation_tokens tokens rel
  have fetch := source_fetch_snapshot sourceC (template_relation_source_same source rel)
  have actual : (FragmentV1.eval c.frame c.state index >>= Value.asNat) = .ok i :=
    (eval_sound agree (template_lengths sourceC tokensC) index).bind (fun _ => .refl _) i evaluated
  have fetched : byteFetch "b" a.source (a.n+64) before.state.mem "b" i "value" = .ok (u8 (byteAt a before.state.mem i)) := by
    simp [byteFetch,bound,u8,byteAt,BitVec.ofNat_toNat]
  obtain ⟨b,fld,addr,address,value,allowed⟩ := fetch c.state "b" index "value" i _ check rfl rfl actual fetched
  obtain ⟨t,path,hframe,effect,hagree⟩ := symbolic_load lexerS3 a c shape distinct agree declared typed unprotected address value allowed
  exact ⟨t,path,hframe,template_relation_of_read rel hframe effect,hagree⟩

theorem template_depth_step (tokens : Tokens a before)
    (shape : c.frame.bindings.map (·.decl) = LaserFragment.fn_947.locals) (distinct : CellDistinct c.frame)
    (tail : TemplateTail a committed scratch slots)
    (rel : TemplateRelation a before scratch slots c.frame c.state model) (agree : Agrees c.frame c.state env)
    (evaluated : (Symbolic.eval env (templateLengths a) index >>= Value.asNat) = .ok i)
    (source : Source a before) (lo : scratch ≤ i) (hi : i < scratch+slots)
    (known : model (i-scratch) = some depth)
    (put : templatePut env dst (.bits .w32 depth) = .ok env') (check : Check) :
    ∃ t, Checked lexerS3 a (.load dst "toks" index "start" check) c .normal [] t ∧ t.frame = c.frame ∧
      TemplateRelation a before scratch slots t.frame t.state model ∧ Agrees t.frame t.state env' := by
  obtain ⟨decl,declared,unprotected,typed,rfl⟩ := template_put_ok put
  have tokensC := template_relation_tokens tokens rel
  have sourceC := template_relation_source source rel
  obtain ⟨_,initialized,depthRead⟩ := template_relation_frames rel (i-scratch) depth known
  have he : scratch+(i-scratch) = i := by omega
  rw [he] at initialized depthRead
  have actual : (FragmentV1.eval c.frame c.state index >>= Value.asNat) = .ok i :=
    (eval_sound agree (template_lengths sourceC tokensC) index).bind (fun _ => .refl _) i evaluated
  obtain ⟨address,allowed⟩ := token_start_read tokensC (by have hc := tail.2.1; omega) initialized actual check.site
  have value : (tokenField "start" 0).ty.read c.state.mem (tokenAddress a i 0) = .bits .w32 depth := by
    rw [token_start_value,depthRead]
  obtain ⟨t,path,hframe,effect,hagree⟩ := symbolic_load lexerS3 a c shape distinct agree declared typed unprotected address value allowed
  exact ⟨t,path,hframe,template_relation_of_read rel hframe effect,hagree⟩

#print axioms template_source_step
#print axioms template_depth_step
end Validator.Showcase.FragmentV1.Lexer.Scanners
