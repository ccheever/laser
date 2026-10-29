/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedExprPure.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedExprLiteral
import S4Homes.Recipe.ExpressionProof.Configured
import S4Homes.Recipe.ExpressionProof.Literals
import S4Homes.Recipe.ExpressionProof.Split

/-!
[inferred] Strengthen the existing S4Homes.Recipe.ExpressionProof.expression-composition proof with public
scope, retaining the original value and complete home-frame arguments.
[inferred] Register-only S4Homes.Recipe.ExpressionProof.expression suffixes compose with branchy child
expressions and preserve both memory bytes and initialization bits.
-- @ref LLP 0002.003#34-producers — compose S4Homes.Recipe.ExpressionProof.expression recipes with their full evaluation footprint.
-/
namespace SClean.Split.Values.Source.ScopedExpr
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1
open S4Homes S4Homes.R3 S4Homes.R3.ExpressionProof
open S4Homes.Recipe.ExpressionProof
open Showcase.FragmentV1 Validator.Lower.FragmentV1.Recipe
open Validator.Lower.FragmentV1.Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

/-- The child is evaluated one recursive level deeper. A pure suffix then
restores the parent's complete S4Homes.Recipe.ExpressionProof.expression postcondition. -/
theorem extend_pure (frame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : S4Homes.Recipe.ExpressionProof.Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : Certificate.Context) (depth start finish : Nat) (expr child : Expr)
    (suffix : FragmentV1Alloc.Build Unit) (code : List Arm64.Instr) (childValue value : Value)
    (he : S4Homes.Recipe.ExpressionProof.expression ctx depth expr = (do S4Homes.Recipe.ExpressionProof.expression ctx (depth+1) child; suffix))
    (ha : R3.ActionCode suffix code) (hpure : PureCode code)
    (hs : S4Homes.Recipe.ExpressionProof.Slice image ctx depth expr start finish)
    (ih : ∀ middle, S4Homes.Recipe.ExpressionProof.Slice image ctx (depth+1) child start middle →
      Result frame codeBase p image a ir s ctx (depth+1) middle childValue)
    (hv : ∀ t : Arm64.State, t.x 0 = valueBits childValue →
      (Lower.execList code t).x 0 = valueBits value) :
    Result frame codeBase p image a ir s ctx depth finish value := by
  obtain ⟨middle, hchild, hfinish, halign, hslice⟩ := S4Homes.Recipe.ExpressionProof.slice_suffix image ctx depth (depth+1)
    expr child start finish suffix code he ha hs
  obtain ⟨t, hpath, hpc, hvalue, hdata, hframe, hold⟩ := ih middle hchild
  have hsnap : t.entry.input = a := by obtain ⟨pc, hh⟩ := hdata; exact hh.snapshot.1
  have hlocated := located_slice image a t middle code hpure.linear hslice halign hsnap hpc
  have hsafe := Word.safe_of_no_access code t hpure.access
  have hmemory : (Word.execute code t).machine.mem = t.machine.mem := by
    rw [Word.execute_machine]; exact hpure.mem _
  have hinit := hpure.initialized t
  have hresult : Result frame codeBase p image a ir t ctx depth finish value := by
    apply result_readOnly frame codeBase p image a ir t ctx depth finish value code h.allocation hdata (FreeRecipes.no_access frame codeBase code t hpure.access) hlocated hsafe
    · rw [Word.execute_machine, linear_pc _ _ hpure.linear, hpc, hfinish,
        BitVec.ofNat_add, BitVec.add_assoc]
    · rw [Word.execute_machine]; exact hv t.machine hvalue
    · exact hmemory
    · exact hinit
    · rw [Word.execute_machine]; exact hpure.sp _
    · rw [Word.execute_machine]; exact hpure.v _
    · intro r h0 h1 _ _; rw [Word.execute_machine]; exact hpure.other _ _ h0 h1
  obtain ⟨u, htail, hpcu, hvalueu, hdatau, hframeu, holdu⟩ := hresult
  refine ⟨u, PublicSegments.trans hpath htail, hpcu, hvalueu, hdatau, ?_, ?_⟩
  · intro addr ho
    obtain ⟨hmt,hint⟩ := hframe addr (fun k hk hkl j hj => ho k (by omega) hkl j hj)
    obtain ⟨hmu,hinu⟩ := hframeu addr ho
    exact ⟨hmu.trans hmt, hinu.trans hint⟩
  · intro k hk hkl
    obtain ⟨hmt,hint⟩ := hold k (by omega) hkl
    obtain ⟨hmu,hinu⟩ := holdu k hk hkl
    exact ⟨hmu.trans hmt, fun j hj => (hinu j hj).trans (hint j hj)⟩

#print axioms extend_pure
end SClean.Split.Values.Source.ScopedExpr
