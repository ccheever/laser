import S4Homes.Recipe.ExpressionProof.AtomicBinary
import S4Homes.Recipe.ExpressionProof.Configured
import S4Homes.Recipe.ExpressionProof.Locals
import S4Homes.Recipe.ExpressionProof.Length
import S4Homes.Recipe.ExpressionProof.Wrappers
import S4Homes.Recipe.ExpressionProof.Binary
import S4Homes.Recipe.ExpressionProof.ShortCircuit
import S4Homes.Recipe.ExpressionProof.Range

/-!
[observed] Syntax/static port of `S4Homes/R3/ExpressionProof/Complete.lean`.
The nozeroWide arithmetic and representation lemmas are reused unchanged.
[inferred] Structural expression simulation joins all accepted constructors.
Rejected executable forms are excluded by their actual builder failure.
-- @ref LLP 0002.003#34-producers — close expression induction without a statement, call or boundary premise.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
open R3 R3.ExpressionProof
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
set_option Elab.async false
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
    cases atomic : Atomic rhs with
    | true =>
      exact binary_atomic_correct p candidate image h op sign lhs rhs atomic
        (correct_for p candidate image h lhs)
    | false =>
      exact binary_fallback_correct p candidate image h op sign lhs rhs atomic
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
    have hfail : ExpressionProof.expression ctx depth (.safe op sign lhs rhs lo hi) =
        throw (.unsupported "executable safe expression") := by
      rw [ExpressionProof.expression]
      simp only [show ¬ depth ≥ 64 by omega,ite_false]
    rw [hfail] at hb
    cases hb
  | lane op args =>
    intro a ir s ctx depth start finish value hc hd hs hpc heval
    have hdepth := depth_bound image ctx depth (.lane op args) start finish hs
    obtain ⟨fresh,output,_,_,_,hb,_⟩ := hs
    have hfail : ExpressionProof.expression ctx depth (.lane op args) =
        throw (.unsupported "executable lane expression") := by
      rw [ExpressionProof.expression]
      simp only [show ¬ depth ≥ 64 by omega,ite_false]
    rw [hfail] at hb
    cases hb
termination_by structural expr

#print axioms correct_for
end Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
