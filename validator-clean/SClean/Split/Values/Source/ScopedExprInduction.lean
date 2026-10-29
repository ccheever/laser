/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedExprInduction.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedExprResult
import S4Homes.Recipe.ExpressionProof.Window
import S4Homes.Recipe.ExpressionProof.Configured
import S4Homes.R3.ExpressionProof.Results

/-!
[inferred] Strengthen the existing expression proof with public scope,
retaining its source values and complete home relation.
[inferred] The structural induction hypothesis quantifies over body states
and actual S4Homes.Recipe.ExpressionProof.expression slices, retaining the entire shared postcondition.
-- @ref LLP 0002.003#34-producers — recursive S4Homes.Recipe.ExpressionProof.expression simulation uses no statement or call oracle.
-/
namespace SClean.Split.Values.Source.ScopedExpr
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1
open S4Homes S4Homes.R3 S4Homes.R3.ExpressionProof
open S4Homes.Recipe.ExpressionProof
open Validator.Lower.FragmentV1.Encode (Item Label)
set_option Elab.async false
open Showcase.FragmentV1
open FragmentV1Alloc

def CorrectFor (frame codeBase : Addr) (p : Program) (image : Image) (expr : Expr) : Prop :=
  ∀ a ir s ctx depth start finish value,
    S4Homes.Recipe.ExpressionProof.ContextAt p image ir ctx → DataRel p image a ir s →
    S4Homes.Recipe.ExpressionProof.Slice image ctx depth expr start finish →
    s.machine.pc = a.imageBase + BitVec.ofNat 64 start →
    Showcase.FragmentV1.eval ir.frame ir.state expr = .ok value →
    Result frame codeBase p image a ir s ctx depth finish value

end SClean.Split.Values.Source.ScopedExpr
