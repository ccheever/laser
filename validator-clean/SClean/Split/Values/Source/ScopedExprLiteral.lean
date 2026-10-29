/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedExprLiteral.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedExprResult
import SClean.Split.Values.Source.FreeRecipes
import S4Homes.Recipe.ExpressionProof.Slices
import S4Homes.Recipe.ExpressionProof.Configured
import S4Homes.R3.ExpressionProof.Results

/-!
[inferred] Strengthen the existing atomic literal proof with public scope.
All constant-value and home-frame semantics are reused unchanged.
[inferred] The literal cases use the actual compact constant recipe, then
transport all source data and evaluation-slot invariants.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — scalar literals use canonical value bits.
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

theorem literal_correct (frame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : S4Homes.Recipe.ExpressionProof.Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : Certificate.Context) (depth start finish : Nat) (value : Value)
    (hd : DataRel p image a ir s)
    (hs : S4Homes.Recipe.ExpressionProof.Slice image ctx depth (.lit value) start finish)
    (hpc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    Result frame codeBase p image a ir s ctx depth finish value := by
  have hdepth : ¬ depth ≥ 64 := by
    intro hn
    obtain ⟨fresh, output, labels, all, instructions, hb, _⟩ := hs
    have fail : S4Homes.Recipe.ExpressionProof.expression ctx depth (.lit value) =
        throw (.unsupported "expression nesting exceeds 64 temporaries") := by
      rw [S4Homes.Recipe.ExpressionProof.expression.eq_def]
      simp only [hn, ite_true]
      rfl
    rw [fail] at hb
    cases hb
  cases value with
  | lane128 v =>
    obtain ⟨fresh, output, labels, all, instructions, hb, _⟩ := hs
    simp [S4Homes.Recipe.ExpressionProof.expression, hdepth] at hb
    cases hb
  | bool b | bits w b =>
    all_goals
      let value : Value := by first | exact .bool b | exact .bits w b
      have ha : R3.ActionCode (S4Homes.Recipe.ExpressionProof.expression ctx depth (.lit value))
          (compactConstant 0 (valueBits value)) := by
        simpa [value, valueBits, S4Homes.Recipe.ExpressionProof.expression, hdepth, show reg 0 = (0 : Arm64.Reg) by rfl] using
          R3.action_constant 0 (valueBits value)
      obtain ⟨hfinish, halign, _, hslice⟩ := S4Homes.Recipe.ExpressionProof.slice_action image ctx depth (.lit value)
        start finish _ ha hs
      have he : s.entry.input = a := by obtain ⟨pc, hh⟩ := hd; exact hh.snapshot.1
      apply result_readOnly frame codeBase p image a ir s ctx depth finish value
        (compactConstant 0 (valueBits value)) h.allocation hd
      · exact EntryScope.free_path frame codeBase _ s (FreeRecipes.constant _ _)
      · exact located_slice image a s start _ (compactConstant_linear _ _) hslice halign he hpc
      · exact compactConstant_safe _ _ _
      · rw [Word.execute_machine, linear_pc _ _ (compactConstant_linear _ _), hpc, hfinish,
          BitVec.ofNat_add, BitVec.add_assoc]
      · rw [Word.execute_machine]; exact compactConstant_value _ _ _
      · rw [Word.execute_machine]; exact compactConstant_mem _ _ _
      · exact execute_initialized_of_noStores _ _ (compact_noStores _ _)
      · rw [Word.execute_machine]; exact compact_sp _ _ _
      · rw [Word.execute_machine]; exact compact_v _ _ _
      · intro r h0 _ _ _
        rw [Word.execute_machine]
        exact compactConstant_other _ _ _ _ h0

#print axioms literal_correct
end SClean.Split.Values.Source.ScopedExpr
