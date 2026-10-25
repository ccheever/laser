import Validator.Showcase.LexerCore.ScanQuotedColor.Syntax

/-!
[inferred] Protect token temporaries while reusing the proved column certificate.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserved reads across scalar subtrees.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
open Hoare.CoreRules
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

def assigned : Stmt → List Name
  | .assign name _ => [name]
  | .seq l r => assigned l ++ assigned r
  | .ite p _ t f => assigned p ++ assigned t ++ assigned f
  | _ => []

theorem exec_readonly_eq (same : ∀ n ∈ assigned stmt, n ∈ ro ↔ n ∈ ro') :
    Symbolic.exec locals ro lengths env stmt = Symbolic.exec locals ro' lengths env stmt := by
  induction stmt generalizing env with
  | assign dst expr =>
    have h := propext (same dst (by simp [assigned]))
    simp only [Symbolic.exec,h]
  | seq l r ihl ihr =>
    have hl (env : Symbolic.Env) := ihl (env := env) (fun n hn => same n (List.mem_append_left _ hn))
    have hr (env : Symbolic.Env) := ihr (env := env) (fun n hn => same n (List.mem_append_right _ hn))
    simp only [Symbolic.exec,hl,hr]
  | ite p e t f ihp iht ihf =>
    have hp (env : Symbolic.Env) := ihp (env := env) (fun n hn => same n (by simp only [assigned,List.mem_append]; exact Or.inl (Or.inl hn)))
    have ht (env : Symbolic.Env) := iht (env := env) (fun n hn => same n (by simp only [assigned,List.mem_append]; exact Or.inl (Or.inr hn)))
    have hf (env : Symbolic.Env) := ihf (env := env) (fun n hn => same n (by simp only [assigned,List.mem_append]; exact Or.inr hn))
    simp only [Symbolic.exec,hp,ht,hf]
  | _ => rfl

theorem exec_protect (untouched : ∀ n ∈ assigned stmt, n ∉ extra) :
    Symbolic.exec locals (ro++extra) lengths env stmt = Symbolic.exec locals ro lengths env stmt := by
  apply exec_readonly_eq
  intro n hn
  simp only [List.mem_append,untouched n hn,or_false]

#print axioms exec_protect
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
