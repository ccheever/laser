import CheckCost.Mirror.Recipes
-- @ref LLP 0010.002#3-stages — structural induction shares the scalar lowering.
namespace CheckCost.Mirror
open Validator Validator.Showcase.FragmentV1 Validator.Lower.FragmentV1
open ConcreteCertificate (state item node call)
set_option maxRecDepth 10000
set_option maxHeartbeats 400000
set_option linter.unusedSimpArgs false
theorem expression_eq (ctx : Lower.FragmentV1Alloc.Context) (depth : Nat) (e : Expr) :
    Related (Certificate.expression (context ctx) depth e) (Lower.FragmentV1Alloc.expression ctx depth e) := by
  cases e
  all_goals unfold Certificate.expression Lower.FragmentV1Alloc.expression
  all_goals try simp only [expressionType_eq]
  all_goals repeat' (first
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.expression"; apply expression_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.setCondition"; apply setCondition_eq)
      | (mirror_head "Pure.pure"; apply related_pure)
      | (mirror_head "liftM"; apply related_lift)
      | (mirror_head "MonadExceptOf.throw"; apply related_throw)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.compare"; apply compare_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.bufferPart"; apply bufferPart_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.spill"; apply spill_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.writeHome"; apply writeHome_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.readHome"; apply readHome_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.homePointer"; apply homePointer_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.signedExtend"; apply signedExtend_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.normalize"; apply normalize_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.slot"; apply slot_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.memoryAt"; apply memoryAt_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.addReg"; apply addReg_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.constant"; apply constant_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.move"; apply move_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.ins"; apply ins_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.mark"; apply mark_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.freshLabel"; apply freshLabel_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.emit"; apply emit_branch_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.emit"; apply emit_branchCond_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.emit"; apply emit_compareBranch_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.emit"; apply emit_adr_eq)
      | (mirror_head "Bind.bind"; apply related_bind)
      | (mirror_head "ForIn.forIn"; apply related_forIn)
      | (mirror_head "ForIn.forIn"; apply related_range)
      | (mirror_head "ite"; apply related_ite)
      | (mirror_head "MonadExcept.throw"; apply related_throw)
      | (simp only [expressionType_eq])
      | mirror_reduce
      | mirror_cases
      | mirror_intro)
termination_by structural e
#print axioms expression_eq
macro "mirror_step" : tactic => `(tactic|
  (first
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.expression"; apply expression_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.setCondition"; apply setCondition_eq)
      | (mirror_head "Pure.pure"; apply related_pure)
      | (mirror_head "liftM"; apply related_lift)
      | (mirror_head "MonadExceptOf.throw"; apply related_throw)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.compare"; apply compare_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.bufferPart"; apply bufferPart_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.spill"; apply spill_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.writeHome"; apply writeHome_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.readHome"; apply readHome_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.homePointer"; apply homePointer_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.signedExtend"; apply signedExtend_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.normalize"; apply normalize_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.slot"; apply slot_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.memoryAt"; apply memoryAt_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.addReg"; apply addReg_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.constant"; apply constant_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.move"; apply move_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.ins"; apply ins_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.mark"; apply mark_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.freshLabel"; apply freshLabel_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.emit"; apply emit_branch_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.emit"; apply emit_branchCond_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.emit"; apply emit_compareBranch_eq)
      | (mirror_head "Validator.Lower.FragmentV1.Certificate.emit"; apply emit_adr_eq)
      | (mirror_head "Bind.bind"; apply related_bind)
      | (mirror_head "ForIn.forIn"; apply related_forIn)
      | (mirror_head "ForIn.forIn"; apply related_range)
      | (mirror_head "ite"; apply related_ite)
      | (mirror_head "MonadExcept.throw"; apply related_throw)
      | (simp only [expressionType_eq])
      | mirror_reduce
      | mirror_cases
      | mirror_intro)
)
macro "mirror_finish" : tactic => `(tactic| repeat' mirror_step)
end CheckCost.Mirror
