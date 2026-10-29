/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedExprComplete.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedExprLocal
import SClean.Split.Values.Source.ScopedExprLiteral
import SClean.Split.Values.Source.ScopedExprLength
import SClean.Split.Values.Source.ScopedExprWrappers
import SClean.Split.Values.Source.ScopedExprBinary
import SClean.Split.Values.Source.ScopedExprAtomicBinary
import SClean.Split.Values.Source.ScopedExprShortCircuit
import SClean.Split.Values.Source.ScopedExprRange
import S4Homes.Recipe.ExpressionProof.AtomicBinary
import S4Homes.Recipe.ExpressionProof.Configured
import S4Homes.Recipe.ExpressionProof.Locals
import S4Homes.Recipe.ExpressionProof.Length
import S4Homes.Recipe.ExpressionProof.Wrappers
import S4Homes.Recipe.ExpressionProof.Binary
import S4Homes.Recipe.ExpressionProof.ShortCircuit
import S4Homes.Recipe.ExpressionProof.Range

/-!
[inferred] Strengthen the existing expression proof with public scope,
retaining its source values and complete home relation.
[inferred] Structural S4Homes.Recipe.ExpressionProof.expression simulation joins all accepted constructors.
Rejected executable forms are excluded by their actual builder failure.
-- @ref LLP 0002.003#34-producers — close S4Homes.Recipe.ExpressionProof.expression induction without a statement, call or boundary premise.
-/
namespace SClean.Split.Values.Source.ScopedExpr
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1
open S4Homes
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1
open S4Homes S4Homes.R3 S4Homes.R3.ExpressionProof
open S4Homes.Recipe.ExpressionProof
open Showcase.FragmentV1 FragmentV1Alloc
open Validator.Lower.FragmentV1.Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem correct_for (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : S4Homes.Recipe.ExpressionProof.Static p candidate image) (small : p.entry.frameBytes ≤ 32768) (expr : Expr) : CorrectFor scopeFrame codeBase p image expr := by
  cases expr with
  | «local» name =>
    intro a ir s ctx depth start finish value hc hd hs hpc heval
    exact local_correct scopeFrame codeBase p candidate image h a ir s ctx depth start finish name value hc hd small hs hpc heval
  | lit literal =>
    intro a ir s ctx depth start finish value _ hd hs hpc heval
    have same : value = literal := (Except.ok.inj heval).symm
    subst value
    exact literal_correct scopeFrame codeBase p candidate image h a ir s ctx depth start finish literal hd hs hpc
  | len name =>
    intro a ir s ctx depth start finish value hc hd hs hpc heval
    exact length_correct scopeFrame codeBase p candidate image h a ir s ctx depth start finish name value hc hd small hs hpc heval
  | unary op sign arg =>
    intro a ir s ctx depth start finish value hc hd hs hpc heval
    exact unary_correct scopeFrame codeBase p candidate image h a ir s ctx depth start finish op sign arg value hc hd hs heval
      (fun middle argValue he hs => correct_for scopeFrame codeBase p candidate image h small arg a ir s ctx (depth+1)
        start middle argValue hc hd hs hpc he)
  | binary op sign lhs rhs =>
    cases atomic : S4Homes.Recipe.ExpressionProof.Atomic rhs with
    | true =>
      exact binary_atomic_correct scopeFrame codeBase p candidate image h small op sign lhs rhs atomic
        (correct_for scopeFrame codeBase p candidate image h small lhs)
    | false =>
      exact binary_fallback_correct scopeFrame codeBase p candidate image h small op sign lhs rhs atomic
        (correct_for scopeFrame codeBase p candidate image h small lhs) (correct_for scopeFrame codeBase p candidate image h small rhs)
  | andThen lhs rhs =>
    exact short_correct scopeFrame codeBase p candidate image h false lhs rhs
      (correct_for scopeFrame codeBase p candidate image h small lhs) (correct_for scopeFrame codeBase p candidate image h small rhs)
  | orElse lhs rhs =>
    exact short_correct scopeFrame codeBase p candidate image h true lhs rhs
      (correct_for scopeFrame codeBase p candidate image h small lhs) (correct_for scopeFrame codeBase p candidate image h small rhs)
  | boolNot arg =>
    intro a ir s ctx depth start finish value hc hd hs hpc heval
    exact boolNot_correct scopeFrame codeBase p candidate image h a ir s ctx depth start finish arg value hs heval
      (fun middle argValue he hs => correct_for scopeFrame codeBase p candidate image h small arg a ir s ctx (depth+1)
        start middle argValue hc hd hs hpc he)
  | cast width sign arg =>
    intro a ir s ctx depth start finish value hc hd hs hpc heval
    exact cast_correct scopeFrame codeBase p candidate image h a ir s ctx depth start finish width sign arg value hc hd hs heval
      (fun middle argValue he hs => correct_for scopeFrame codeBase p candidate image h small arg a ir s ctx (depth+1)
        start middle argValue hc hd hs hpc he)
  | inRange sign arg lo hi =>
    exact range_correct scopeFrame codeBase p candidate image h sign arg lo hi (correct_for scopeFrame codeBase p candidate image h small arg)
  | safe op sign lhs rhs lo hi =>
    intro a ir s ctx depth start finish value hc hd hs hpc heval
    have hdepth := S4Homes.Recipe.ExpressionProof.depth_bound image ctx depth (.safe op sign lhs rhs lo hi) start finish hs
    obtain ⟨fresh,output,_,_,_,hb,_⟩ := hs
    have hfail : S4Homes.Recipe.ExpressionProof.expression ctx depth (.safe op sign lhs rhs lo hi) =
        throw (.unsupported "executable safe expression") := by
      rw [S4Homes.Recipe.ExpressionProof.expression]
      simp only [show ¬ depth ≥ 64 by omega,ite_false]
    rw [hfail] at hb
    cases hb
  | lane op args =>
    intro a ir s ctx depth start finish value hc hd hs hpc heval
    have hdepth := S4Homes.Recipe.ExpressionProof.depth_bound image ctx depth (.lane op args) start finish hs
    obtain ⟨fresh,output,_,_,_,hb,_⟩ := hs
    have hfail : S4Homes.Recipe.ExpressionProof.expression ctx depth (.lane op args) =
        throw (.unsupported "executable lane expression") := by
      rw [S4Homes.Recipe.ExpressionProof.expression]
      simp only [show ¬ depth ≥ 64 by omega,ite_false]
    rw [hfail] at hb
    cases hb
termination_by structural expr

#print axioms correct_for
end SClean.Split.Values.Source.ScopedExpr
