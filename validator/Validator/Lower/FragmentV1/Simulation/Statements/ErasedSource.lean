import Validator.Lower.FragmentV1.Simulation.Statements.Source

/-!
[inferred] Successful atomic erasures leave the complete source data state
unchanged. In particular, checkAccess evaluates an access proposition but does
not append an access event; memory operations perform that logging separately.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — erase only successful source annotations and access propositions.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

inductive AtomicErased : Stmt → Prop where
  | skip : AtomicErased .skip
  | guard (condition : Expr) (site : Site) (code : String) : AtomicErased (.guard condition site code)
  | fact (fact : Fact) : AtomicErased (.fact fact)
  | invariant (clause : Clause) : AtomicErased (.invariant clause)
  | checkAccess (buffer : Name) (index : Expr) (fields : List Name) (write : Bool) (check : Check) :
      AtomicErased (.checkAccess buffer index fields write check)

private theorem perform_ok {p : Program} {ir next : Config}
    (h : step p ir = .next next) : perform p ir = .ok (.next next) := by
  unfold step at h
  cases hp : perform p ir <;> simp_all

theorem erased_source (p : Program) (ir next : Config) (rest : List Task) (stmt : Stmt)
    (erased : AtomicErased stmt)
    (h : step p {ir with todo := .stmt stmt::rest} = .next next) : next = {ir with todo := rest} := by
  have hp := perform_ok h
  cases erased with
  | skip => exact (Transition.next.inj (Except.ok.inj hp)).symm
  | guard condition site code | fact fact | invariant clause =>
    all_goals simp only [perform, performStmt] at hp
    all_goals obtain ⟨value, _, hp⟩ := (bind_ok _ _ _).mp hp
    all_goals cases value with
      | false => cases hp
      | true => exact (Transition.next.inj (Except.ok.inj hp)).symm
  | checkAccess buffer index fields write check =>
    simp only [perform, performStmt] at hp
    split at hp
    · cases hp
    · obtain ⟨addresses, _, hp⟩ := (bind_ok _ _ _).mp hp
      split at hp
      · exact (Transition.next.inj (Except.ok.inj hp)).symm
      · cases hp

#print axioms erased_source
end Validator.Lower.FragmentV1.Simulation.Statements
