import Validator.Lower.FragmentV1.Simulation.Expressions.Locals
import Validator.Lower.FragmentV1.Simulation.Expressions.Length
import Validator.Lower.FragmentV1.Simulation.Expressions.Wrappers
import Validator.Lower.FragmentV1.Simulation.Expressions.Binary
import Validator.Lower.FragmentV1.Simulation.Expressions.ShortCircuit
import Validator.Lower.FragmentV1.Simulation.Expressions.Range

/-!
[inferred] Structural expression simulation joins all accepted constructors.
Rejected executable forms are excluded by their actual builder failure.
-- @ref LLP 0002.003#34-producers — close expression induction without a statement, call or boundary premise.
-/
namespace Validator.Lower.FragmentV1.Simulation.Expressions
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false

theorem correct_for (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (expr : Expr) : CorrectFor p image expr := by
  cases expr with
  | «local» name =>
    intro a ir s ctx depth start finish value hc hd hs hpc heval
    exact local_correct p candidate image h a ir s ctx depth start finish name value hc hd hs hpc heval
  | lit literal =>
    intro a ir s ctx depth start finish value _ hd hs hpc heval
    have same : value = literal := (Except.ok.inj heval).symm
    subst value
    exact literal_correct p candidate image h a ir s ctx depth start finish literal hd hs hpc
  | len name =>
    intro a ir s ctx depth start finish value hc hd hs hpc heval
    exact length_correct p candidate image h a ir s ctx depth start finish name value hc hd hs hpc heval
  | unary op sign arg =>
    intro a ir s ctx depth start finish value hc hd hs hpc heval
    exact unary_correct p candidate image h a ir s ctx depth start finish op sign arg value hc hd hs heval
      (fun middle argValue he hs => correct_for p candidate image h arg a ir s ctx (depth+1)
        start middle argValue hc hd hs hpc he)
  | binary op sign lhs rhs =>
    exact binary_correct p candidate image h op sign lhs rhs
      (correct_for p candidate image h lhs) (correct_for p candidate image h rhs)
  | andThen lhs rhs =>
    exact short_correct p candidate image h false lhs rhs
      (correct_for p candidate image h lhs) (correct_for p candidate image h rhs)
  | orElse lhs rhs =>
    exact short_correct p candidate image h true lhs rhs
      (correct_for p candidate image h lhs) (correct_for p candidate image h rhs)
  | boolNot arg =>
    intro a ir s ctx depth start finish value hc hd hs hpc heval
    exact boolNot_correct p candidate image h a ir s ctx depth start finish arg value hs heval
      (fun middle argValue he hs => correct_for p candidate image h arg a ir s ctx (depth+1)
        start middle argValue hc hd hs hpc he)
  | cast width sign arg =>
    intro a ir s ctx depth start finish value hc hd hs hpc heval
    exact cast_correct p candidate image h a ir s ctx depth start finish width sign arg value hc hd hs heval
      (fun middle argValue he hs => correct_for p candidate image h arg a ir s ctx (depth+1)
        start middle argValue hc hd hs hpc he)
  | inRange sign arg lo hi =>
    exact range_correct p candidate image h sign arg lo hi (correct_for p candidate image h arg)
  | safe op sign lhs rhs lo hi =>
    intro a ir s ctx depth start finish value hc hd hs hpc heval
    have hdepth := depth_bound image ctx depth (.safe op sign lhs rhs lo hi) start finish hs
    obtain ⟨fresh,output,_,_,_,hb,_⟩ := hs
    have hfail : expression ctx depth (.safe op sign lhs rhs lo hi) =
        throw (.unsupported "executable safe expression") := by
      rw [expression]
      simp only [show ¬ depth ≥ 64 by omega,ite_false]
    rw [hfail] at hb
    cases hb
  | lane op args =>
    intro a ir s ctx depth start finish value hc hd hs hpc heval
    have hdepth := depth_bound image ctx depth (.lane op args) start finish hs
    obtain ⟨fresh,output,_,_,_,hb,_⟩ := hs
    have hfail : expression ctx depth (.lane op args) =
        throw (.unsupported "executable lane expression") := by
      rw [expression]
      simp only [show ¬ depth ≥ 64 by omega,ite_false]
    rw [hfail] at hb
    cases hb
termination_by structural expr

#print axioms correct_for
end Validator.Lower.FragmentV1.Simulation.Expressions
