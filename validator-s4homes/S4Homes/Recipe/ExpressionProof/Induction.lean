import S4Homes.Recipe.ExpressionProof.Window
import S4Homes.Recipe.ExpressionProof.Configured
import S4Homes.R3.ExpressionProof.Results

/-!
[observed] Syntax/static port of `S4Homes/R3/ExpressionProof/Induction.lean`.
The nozeroWide arithmetic and representation lemmas are reused unchanged.
[inferred] The structural induction hypothesis quantifies over body states
and actual expression slices, retaining the entire shared postcondition.
-- @ref LLP 0002.003#34-producers — recursive expression simulation uses no statement or call oracle.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
open R3 R3.ExpressionProof
open Encode (Item Label)
set_option Elab.async false
open Showcase.FragmentV1
open FragmentV1Alloc

def CorrectFor (p : Program) (image : Image) (expr : Expr) : Prop :=
  ∀ a ir s ctx depth start finish value,
    ContextAt p image ir ctx → DataRel p image a ir s →
    Slice image ctx depth expr start finish →
    s.machine.pc = a.imageBase + BitVec.ofNat 64 start →
    Showcase.FragmentV1.eval ir.frame ir.state expr = .ok value →
    Result p image a ir s ctx depth finish value

end Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
