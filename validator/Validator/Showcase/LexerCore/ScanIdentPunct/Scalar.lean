import Validator.Showcase.LexerCore.ScanIdentPunct.FrontCode
import Validator.Showcase.LexerCore.Rules.LocalRestrict

/-!
[inferred] Strengthen protected reads only when the scalar tree never assigns
them; this lets the existing diagnostic-column certificate retain route locals.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — explicit scalar read preservation.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
open Hoare.CoreRules Scan
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

def Avoids (extra : List Name) : Stmt → Prop
  | .assign dst _ => dst ∉ extra
  | .seq left right => Avoids extra left ∧ Avoids extra right
  | .ite prep _ yes no => Avoids extra prep ∧ Avoids extra yes ∧ Avoids extra no
  | _ => True

theorem exec_protect (extra readonly : List Name) (locals : List Local)
    (lengths : Name → EvalM Value) (stmt : Stmt) (avoid : Avoids extra stmt) :
    ∀ env, Symbolic.exec locals (readonly++extra) lengths env stmt =
      Symbolic.exec locals readonly lengths env stmt := by
  induction stmt with
  | assign dst expr =>
    intro env
    simp only [Symbolic.exec,List.mem_append,Avoids] at avoid ⊢
    simp only [avoid,or_false]
  | seq left right ihl ihr =>
    intro env
    simp only [Avoids] at avoid
    simp only [Symbolic.exec,ihl avoid.1,ihr avoid.2]
  | ite prep cond yes no ihp ihy ihn =>
    intro env
    simp only [Avoids] at avoid
    simp only [Symbolic.exec,ihp avoid.1,ihy avoid.2.1,ihn avoid.2.2]
  | _ => intro env; rfl

#print axioms exec_protect
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
