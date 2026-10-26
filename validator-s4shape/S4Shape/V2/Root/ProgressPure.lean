import S4Shape.V2.Root.ProgressCalls
import S4Shape.V2.Root.ProgressSubst

/-!
[inferred] Actual protected transitions for the pure leaves changed by root
substitution. Maintaining the read/environment relation across removed locals
and collapsed preparation remains an explicit local replay obligation.
-- @ref LLP 0002.003#118-s4-the-route — build small replay prefixes without normalizing an entire function.
-/
namespace S4Shape.V2.RootProgress
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1.Hoare.CoreRules.Symbolic (Sound)
open PureReplay

section
variable (env : Rewrite.Env) (c d : Config)
variable (reads : SubstReads env c.frame c.state d.frame d.state)
variable (lengths : ∀ name, Sound (eval c.frame c.state (.len name)) (eval d.frame d.state (.len name)))
include reads lengths

theorem substituted_guard_prefix (av : EntryInput) (expression : Expr) (site : Site)
    (code : String) (rest : List Task)
    (todo : d.todo = .stmt (.guard (Rewrite.subst env expression) site code) :: rest)
    (checked : evalBool c.frame c.state expression = .ok true) :
    Nonempty (ReplayPrefix av d { d with todo := rest }) := by
  have evaluated := subst_evalBool env c.frame c.state d.frame d.state reads lengths expression true checked
  have next : step shapeProgram d = .next { d with todo := rest } := by
    simp [step,perform,todo,performStmt,evaluated,Bind.bind,Except.bind,Pure.pure,Except.pure]
  exact ⟨.single av _ _ next (Or.inl rfl) (fun _ _ _ _ _ => rfl)⟩

theorem substituted_fact_prefix (av : EntryInput) (fact : Fact) (rest : List Task)
    (todo : d.todo = .stmt (.fact { fact with proposition := Rewrite.subst env fact.proposition }) :: rest)
    (checked : evalBool c.frame c.state fact.proposition = .ok true) :
    Nonempty (ReplayPrefix av d { d with todo := rest }) := by
  have evaluated := subst_evalBool env c.frame c.state d.frame d.state reads lengths fact.proposition true checked
  have next : step shapeProgram d = .next { d with todo := rest } := by
    simp [step,perform,todo,performStmt,evaluated,Bind.bind,Except.bind,Pure.pure,Except.pure]
  exact ⟨.single av _ _ next (Or.inl rfl) (fun _ _ _ _ _ => rfl)⟩

theorem substituted_invariant_prefix (av : EntryInput) (clause : Clause) (rest : List Task)
    (todo : d.todo = .stmt (.invariant { clause with proposition := Rewrite.subst env clause.proposition }) :: rest)
    (checked : evalBool c.frame c.state clause.proposition = .ok true) :
    Nonempty (ReplayPrefix av d { d with todo := rest }) := by
  have evaluated := subst_evalBool env c.frame c.state d.frame d.state reads lengths clause.proposition true checked
  have next : step shapeProgram d = .next { d with todo := rest } := by
    simp [step,perform,todo,performStmt,evaluated,Bind.bind,Except.bind,Pure.pure,Except.pure]
  exact ⟨.single av _ _ next (Or.inl rfl) (fun _ _ _ _ _ => rfl)⟩

theorem substituted_assign_prefix (av : EntryInput) (name : Name) (expression : Expr)
    (value : Value) (after : State) (rest : List Task)
    (todo : d.todo = .stmt (.assign name (Rewrite.subst env expression)) :: rest)
    (evaluated : eval c.frame c.state expression = .ok value)
    (written : d.frame.write d.state name value = .ok after) :
    Nonempty (ReplayPrefix av d { d with state := after, todo := rest }) := by
  have evaluatedV := subst_eval env c.frame c.state d.frame d.state reads lengths expression value evaluated
  have next : step shapeProgram d = .next { d with state := after, todo := rest } := by
    simp [step,perform,todo,performStmt,evaluatedV,written,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have effect := write_preserves d.frame d.state after name value written
  exact ⟨.single av _ _ next (Or.inl effect.2.2.1) (fun _ _ _ addr _ => congrFun effect.1 addr)⟩

theorem substituted_branch_prefix (av : EntryInput) (expression : Expr) (flag : Bool)
    (yes no : Stmt) (rest : List Task)
    (todo : d.todo = .branch (Rewrite.subst env expression) yes no :: rest)
    (evaluated : evalBool c.frame c.state expression = .ok flag) :
    Nonempty (ReplayPrefix av d { d with todo := .stmt (if flag then yes else no) :: rest }) := by
  have evaluatedV := subst_evalBool env c.frame c.state d.frame d.state reads lengths expression flag evaluated
  have next : step shapeProgram d = .next { d with todo := .stmt (if flag then yes else no) :: rest } := by
    simp [step,perform,todo,evaluatedV,Bind.bind,Except.bind,Pure.pure,Except.pure]
  exact ⟨.single av _ _ next (Or.inl rfl) (fun _ _ _ _ _ => rfl)⟩
end

#print axioms substituted_guard_prefix
#print axioms substituted_assign_prefix
#print axioms substituted_branch_prefix
end S4Shape.V2.RootProgress
