import CheckCost.Mirror.Tactics

-- @ref LLP 0010.002#3-stages — reuse ordinary scalar recipes without re-evaluation.
namespace CheckCost.Mirror
open Validator Validator.Showcase.FragmentV1 Validator.Lower.FragmentV1
open ConcreteCertificate (state item node call)
set_option linter.unusedSimpArgs false
set_option maxRecDepth 10000
set_option maxHeartbeats 4000000

theorem expressionType_eq (ctx : Lower.FragmentV1Alloc.Context) (e : Expr) :
    Certificate.expressionType (context ctx) e = Lower.FragmentV1Alloc.expressionType ctx e := by
  fun_induction Lower.FragmentV1Alloc.expressionType ctx e <;> simp_all [Certificate.expressionType, Lower.FragmentV1Alloc.expressionType,
    Certificate.contextHome, Lower.FragmentV1Alloc.contextHome,
    Certificate.requireSome, Lower.FragmentV1Alloc.requireSome, context] <;> try rfl

theorem move_eq (dst src : Arm64.Reg) : Related (Certificate.move dst src) (Lower.FragmentV1Alloc.move dst src) := by
  unfold Certificate.move Lower.FragmentV1Alloc.move
  try simp only [context, Certificate.descriptor, Lower.FragmentV1Alloc.descriptor, Certificate.contextHome,
    Lower.FragmentV1Alloc.contextHome, Certificate.sizeOf, Lower.FragmentV1Alloc.sizeOf,
    Certificate.bitsOf, Lower.FragmentV1Alloc.bitsOf, Certificate.requireSome, Lower.FragmentV1Alloc.requireSome]
  repeat' first
      | assumption
      | apply related_pure
      | apply related_lift
      | apply related_throw
      | apply ins_eq
      | apply mark_eq
      | apply emit_eq
      | apply freshLabel_eq
      | apply emit_branch_eq
      | apply emit_branchCond_eq
      | apply emit_compareBranch_eq
      | apply emit_adr_eq
      | apply related_bind
      | apply related_forIn
      | apply related_range
      | apply related_ite
      | apply related_option
      | mirror_cases
      | mirror_intro

theorem constant_eq (dst : Arm64.Reg) (value : BitVec 64) : Related (Certificate.constant dst value) (Lower.FragmentV1Alloc.constant dst value) := by
  unfold Certificate.constant Lower.FragmentV1Alloc.constant
  try simp only [context, Certificate.descriptor, Lower.FragmentV1Alloc.descriptor, Certificate.contextHome,
    Lower.FragmentV1Alloc.contextHome, Certificate.sizeOf, Lower.FragmentV1Alloc.sizeOf,
    Certificate.bitsOf, Lower.FragmentV1Alloc.bitsOf, Certificate.requireSome, Lower.FragmentV1Alloc.requireSome]
  repeat' first
      | assumption
      | apply related_pure
      | apply related_lift
      | apply related_throw
      | apply move_eq
      | apply ins_eq
      | apply mark_eq
      | apply emit_eq
      | apply freshLabel_eq
      | apply emit_branch_eq
      | apply emit_branchCond_eq
      | apply emit_compareBranch_eq
      | apply emit_adr_eq
      | apply related_bind
      | apply related_forIn
      | apply related_range
      | apply related_ite
      | apply related_option
      | mirror_cases
      | mirror_intro

theorem addReg_eq (dst lhs rhs : Arm64.Reg) : Related (Certificate.addReg dst lhs rhs) (Lower.FragmentV1Alloc.addReg dst lhs rhs) := by
  unfold Certificate.addReg Lower.FragmentV1Alloc.addReg
  try simp only [context, Certificate.descriptor, Lower.FragmentV1Alloc.descriptor, Certificate.contextHome,
    Lower.FragmentV1Alloc.contextHome, Certificate.sizeOf, Lower.FragmentV1Alloc.sizeOf,
    Certificate.bitsOf, Lower.FragmentV1Alloc.bitsOf, Certificate.requireSome, Lower.FragmentV1Alloc.requireSome]
  repeat' first
      | assumption
      | apply related_pure
      | apply related_lift
      | apply related_throw
      | apply constant_eq
      | apply move_eq
      | apply ins_eq
      | apply mark_eq
      | apply emit_eq
      | apply freshLabel_eq
      | apply emit_branch_eq
      | apply emit_branchCond_eq
      | apply emit_compareBranch_eq
      | apply emit_adr_eq
      | apply related_bind
      | apply related_forIn
      | apply related_range
      | apply related_ite
      | apply related_option
      | mirror_cases
      | mirror_intro

theorem memoryAt_eq (load : Bool) (size : Arm64.Size) (reg base : Arm64.Reg) (offset : Nat) : Related (Certificate.memoryAt load size reg base offset) (Lower.FragmentV1Alloc.memoryAt load size reg base offset) := by
  unfold Certificate.memoryAt Lower.FragmentV1Alloc.memoryAt
  try simp only [context, Certificate.descriptor, Lower.FragmentV1Alloc.descriptor, Certificate.contextHome,
    Lower.FragmentV1Alloc.contextHome, Certificate.sizeOf, Lower.FragmentV1Alloc.sizeOf,
    Certificate.bitsOf, Lower.FragmentV1Alloc.bitsOf, Certificate.requireSome, Lower.FragmentV1Alloc.requireSome]
  repeat' first
      | assumption
      | apply related_pure
      | apply related_lift
      | apply related_throw
      | apply addReg_eq
      | apply constant_eq
      | apply move_eq
      | apply ins_eq
      | apply mark_eq
      | apply emit_eq
      | apply freshLabel_eq
      | apply emit_branch_eq
      | apply emit_branchCond_eq
      | apply emit_compareBranch_eq
      | apply emit_adr_eq
      | apply related_bind
      | apply related_forIn
      | apply related_range
      | apply related_ite
      | apply related_option
      | mirror_cases
      | mirror_intro

theorem slot_eq (load : Bool) (reg : Arm64.Reg) (frame : FunctionFrame) (offset : Nat) : Related (Certificate.slot load reg frame offset) (Lower.FragmentV1Alloc.slot load reg frame offset) := by
  unfold Certificate.slot Lower.FragmentV1Alloc.slot
  try simp only [context, Certificate.descriptor, Lower.FragmentV1Alloc.descriptor, Certificate.contextHome,
    Lower.FragmentV1Alloc.contextHome, Certificate.sizeOf, Lower.FragmentV1Alloc.sizeOf,
    Certificate.bitsOf, Lower.FragmentV1Alloc.bitsOf, Certificate.requireSome, Lower.FragmentV1Alloc.requireSome]
  repeat' first
      | assumption
      | apply related_pure
      | apply related_lift
      | apply related_throw
      | apply memoryAt_eq
      | apply addReg_eq
      | apply constant_eq
      | apply move_eq
      | apply ins_eq
      | apply mark_eq
      | apply emit_eq
      | apply freshLabel_eq
      | apply emit_branch_eq
      | apply emit_branchCond_eq
      | apply emit_compareBranch_eq
      | apply emit_adr_eq
      | apply related_bind
      | apply related_forIn
      | apply related_range
      | apply related_ite
      | apply related_option
      | mirror_cases
      | mirror_intro

theorem normalize_eq (reg : Arm64.Reg) (ty : Ty) : Related (Certificate.normalize reg ty) (Lower.FragmentV1Alloc.normalize reg ty) := by
  unfold Certificate.normalize Lower.FragmentV1Alloc.normalize
  try simp only [context, Certificate.descriptor, Lower.FragmentV1Alloc.descriptor, Certificate.contextHome,
    Lower.FragmentV1Alloc.contextHome, Certificate.sizeOf, Lower.FragmentV1Alloc.sizeOf,
    Certificate.bitsOf, Lower.FragmentV1Alloc.bitsOf, Certificate.requireSome, Lower.FragmentV1Alloc.requireSome]
  repeat' first
      | assumption
      | apply related_pure
      | apply related_lift
      | apply related_throw
      | apply slot_eq
      | apply memoryAt_eq
      | apply addReg_eq
      | apply constant_eq
      | apply move_eq
      | apply ins_eq
      | apply mark_eq
      | apply emit_eq
      | apply freshLabel_eq
      | apply emit_branch_eq
      | apply emit_branchCond_eq
      | apply emit_compareBranch_eq
      | apply emit_adr_eq
      | apply related_bind
      | apply related_forIn
      | apply related_range
      | apply related_ite
      | apply related_option
      | mirror_cases
      | mirror_intro

theorem signedExtend_eq (reg : Arm64.Reg) (ty : Ty) (sign : Signedness) : Related (Certificate.signedExtend reg ty sign) (Lower.FragmentV1Alloc.signedExtend reg ty sign) := by
  unfold Certificate.signedExtend Lower.FragmentV1Alloc.signedExtend
  try simp only [context, Certificate.descriptor, Lower.FragmentV1Alloc.descriptor, Certificate.contextHome,
    Lower.FragmentV1Alloc.contextHome, Certificate.sizeOf, Lower.FragmentV1Alloc.sizeOf,
    Certificate.bitsOf, Lower.FragmentV1Alloc.bitsOf, Certificate.requireSome, Lower.FragmentV1Alloc.requireSome]
  repeat' first
      | assumption
      | apply related_pure
      | apply related_lift
      | apply related_throw
      | apply normalize_eq
      | apply slot_eq
      | apply memoryAt_eq
      | apply addReg_eq
      | apply constant_eq
      | apply move_eq
      | apply ins_eq
      | apply mark_eq
      | apply emit_eq
      | apply freshLabel_eq
      | apply emit_branch_eq
      | apply emit_branchCond_eq
      | apply emit_compareBranch_eq
      | apply emit_adr_eq
      | apply related_bind
      | apply related_forIn
      | apply related_range
      | apply related_ite
      | apply related_option
      | mirror_cases
      | mirror_intro

theorem homePointer_eq (frame : FunctionFrame) (h : Home) (dst : Arm64.Reg) : Related (Certificate.homePointer frame h dst) (Lower.FragmentV1Alloc.homePointer frame h dst) := by
  unfold Certificate.homePointer Lower.FragmentV1Alloc.homePointer
  try simp only [context, Certificate.descriptor, Lower.FragmentV1Alloc.descriptor, Certificate.contextHome,
    Lower.FragmentV1Alloc.contextHome, Certificate.sizeOf, Lower.FragmentV1Alloc.sizeOf,
    Certificate.bitsOf, Lower.FragmentV1Alloc.bitsOf, Certificate.requireSome, Lower.FragmentV1Alloc.requireSome]
  repeat' first
      | assumption
      | apply related_pure
      | apply related_lift
      | apply related_throw
      | apply signedExtend_eq
      | apply normalize_eq
      | apply slot_eq
      | apply memoryAt_eq
      | apply addReg_eq
      | apply constant_eq
      | apply move_eq
      | apply ins_eq
      | apply mark_eq
      | apply emit_eq
      | apply freshLabel_eq
      | apply emit_branch_eq
      | apply emit_branchCond_eq
      | apply emit_compareBranch_eq
      | apply emit_adr_eq
      | apply related_bind
      | apply related_forIn
      | apply related_range
      | apply related_ite
      | apply related_option
      | mirror_cases
      | mirror_intro

theorem readHome_eq (frame : FunctionFrame) (h : Home) (dst : Arm64.Reg) : Related (Certificate.readHome frame h dst) (Lower.FragmentV1Alloc.readHome frame h dst) := by
  unfold Certificate.readHome Lower.FragmentV1Alloc.readHome
  try simp only [context, Certificate.descriptor, Lower.FragmentV1Alloc.descriptor, Certificate.contextHome,
    Lower.FragmentV1Alloc.contextHome, Certificate.sizeOf, Lower.FragmentV1Alloc.sizeOf,
    Certificate.bitsOf, Lower.FragmentV1Alloc.bitsOf, Certificate.requireSome, Lower.FragmentV1Alloc.requireSome]
  repeat' first
      | assumption
      | apply related_pure
      | apply related_lift
      | apply related_throw
      | apply homePointer_eq
      | apply signedExtend_eq
      | apply normalize_eq
      | apply slot_eq
      | apply memoryAt_eq
      | apply addReg_eq
      | apply constant_eq
      | apply move_eq
      | apply ins_eq
      | apply mark_eq
      | apply emit_eq
      | apply freshLabel_eq
      | apply emit_branch_eq
      | apply emit_branchCond_eq
      | apply emit_compareBranch_eq
      | apply emit_adr_eq
      | apply related_bind
      | apply related_forIn
      | apply related_range
      | apply related_ite
      | apply related_option
      | mirror_cases
      | mirror_intro

theorem writeHome_eq (frame : FunctionFrame) (h : Home) (src : Arm64.Reg) : Related (Certificate.writeHome frame h src) (Lower.FragmentV1Alloc.writeHome frame h src) := by
  unfold Certificate.writeHome Lower.FragmentV1Alloc.writeHome
  try simp only [context, Certificate.descriptor, Lower.FragmentV1Alloc.descriptor, Certificate.contextHome,
    Lower.FragmentV1Alloc.contextHome, Certificate.sizeOf, Lower.FragmentV1Alloc.sizeOf,
    Certificate.bitsOf, Lower.FragmentV1Alloc.bitsOf, Certificate.requireSome, Lower.FragmentV1Alloc.requireSome]
  repeat' first
      | assumption
      | apply related_pure
      | apply related_lift
      | apply related_throw
      | apply readHome_eq
      | apply homePointer_eq
      | apply signedExtend_eq
      | apply normalize_eq
      | apply slot_eq
      | apply memoryAt_eq
      | apply addReg_eq
      | apply constant_eq
      | apply move_eq
      | apply ins_eq
      | apply mark_eq
      | apply emit_eq
      | apply freshLabel_eq
      | apply emit_branch_eq
      | apply emit_branchCond_eq
      | apply emit_compareBranch_eq
      | apply emit_adr_eq
      | apply related_bind
      | apply related_forIn
      | apply related_range
      | apply related_ite
      | apply related_option
      | mirror_cases
      | mirror_intro

theorem spill_eq (frame : FunctionFrame) (load : Bool) : Related (Certificate.spill frame load) (Lower.FragmentV1Alloc.spill frame load) := by
  unfold Certificate.spill Lower.FragmentV1Alloc.spill
  try simp only [context, Certificate.descriptor, Lower.FragmentV1Alloc.descriptor, Certificate.contextHome,
    Lower.FragmentV1Alloc.contextHome, Certificate.sizeOf, Lower.FragmentV1Alloc.sizeOf,
    Certificate.bitsOf, Lower.FragmentV1Alloc.bitsOf, Certificate.requireSome, Lower.FragmentV1Alloc.requireSome]
  repeat' first
      | assumption
      | apply related_pure
      | apply related_lift
      | apply related_throw
      | apply writeHome_eq
      | apply readHome_eq
      | apply homePointer_eq
      | apply signedExtend_eq
      | apply normalize_eq
      | apply slot_eq
      | apply memoryAt_eq
      | apply addReg_eq
      | apply constant_eq
      | apply move_eq
      | apply ins_eq
      | apply mark_eq
      | apply emit_eq
      | apply freshLabel_eq
      | apply emit_branch_eq
      | apply emit_branchCond_eq
      | apply emit_compareBranch_eq
      | apply emit_adr_eq
      | apply related_bind
      | apply related_forIn
      | apply related_range
      | apply related_ite
      | apply related_option
      | mirror_cases
      | mirror_intro

theorem bufferPart_eq (ctx : Lower.FragmentV1Alloc.Context) (buffer : Name) (length : Bool) (dst : Arm64.Reg) : Related (Certificate.bufferPart (context ctx) buffer length dst) (Lower.FragmentV1Alloc.bufferPart ctx buffer length dst) := by
  unfold Certificate.bufferPart Lower.FragmentV1Alloc.bufferPart
  try simp only [context, Certificate.descriptor, Lower.FragmentV1Alloc.descriptor, Certificate.contextHome,
    Lower.FragmentV1Alloc.contextHome, Certificate.sizeOf, Lower.FragmentV1Alloc.sizeOf,
    Certificate.bitsOf, Lower.FragmentV1Alloc.bitsOf, Certificate.requireSome, Lower.FragmentV1Alloc.requireSome]
  repeat' first
      | assumption
      | apply related_pure
      | apply related_lift
      | apply related_throw
      | apply spill_eq
      | apply writeHome_eq
      | apply readHome_eq
      | apply homePointer_eq
      | apply signedExtend_eq
      | apply normalize_eq
      | apply slot_eq
      | apply memoryAt_eq
      | apply addReg_eq
      | apply constant_eq
      | apply move_eq
      | apply ins_eq
      | apply mark_eq
      | apply emit_eq
      | apply freshLabel_eq
      | apply emit_branch_eq
      | apply emit_branchCond_eq
      | apply emit_compareBranch_eq
      | apply emit_adr_eq
      | apply related_bind
      | apply related_forIn
      | apply related_range
      | apply related_ite
      | apply related_option
      | mirror_cases
      | mirror_intro

theorem compare_eq (lhs rhs : Arm64.Reg) : Related (Certificate.compare lhs rhs) (Lower.FragmentV1Alloc.compare lhs rhs) := by
  unfold Certificate.compare Lower.FragmentV1Alloc.compare
  try simp only [context, Certificate.descriptor, Lower.FragmentV1Alloc.descriptor, Certificate.contextHome,
    Lower.FragmentV1Alloc.contextHome, Certificate.sizeOf, Lower.FragmentV1Alloc.sizeOf,
    Certificate.bitsOf, Lower.FragmentV1Alloc.bitsOf, Certificate.requireSome, Lower.FragmentV1Alloc.requireSome]
  repeat' first
      | assumption
      | apply related_pure
      | apply related_lift
      | apply related_throw
      | apply bufferPart_eq
      | apply spill_eq
      | apply writeHome_eq
      | apply readHome_eq
      | apply homePointer_eq
      | apply signedExtend_eq
      | apply normalize_eq
      | apply slot_eq
      | apply memoryAt_eq
      | apply addReg_eq
      | apply constant_eq
      | apply move_eq
      | apply ins_eq
      | apply mark_eq
      | apply emit_eq
      | apply freshLabel_eq
      | apply emit_branch_eq
      | apply emit_branchCond_eq
      | apply emit_compareBranch_eq
      | apply emit_adr_eq
      | apply related_bind
      | apply related_forIn
      | apply related_range
      | apply related_ite
      | apply related_option
      | mirror_cases
      | mirror_intro

theorem setCondition_eq (dst : Arm64.Reg) (condition : Nat) : Related (Certificate.setCondition dst condition) (Lower.FragmentV1Alloc.setCondition dst condition) := by
  unfold Certificate.setCondition Lower.FragmentV1Alloc.setCondition
  try simp only [context, Certificate.descriptor, Lower.FragmentV1Alloc.descriptor, Certificate.contextHome,
    Lower.FragmentV1Alloc.contextHome, Certificate.sizeOf, Lower.FragmentV1Alloc.sizeOf,
    Certificate.bitsOf, Lower.FragmentV1Alloc.bitsOf, Certificate.requireSome, Lower.FragmentV1Alloc.requireSome]
  repeat' first
      | assumption
      | apply related_pure
      | apply related_lift
      | apply related_throw
      | apply compare_eq
      | apply bufferPart_eq
      | apply spill_eq
      | apply writeHome_eq
      | apply readHome_eq
      | apply homePointer_eq
      | apply signedExtend_eq
      | apply normalize_eq
      | apply slot_eq
      | apply memoryAt_eq
      | apply addReg_eq
      | apply constant_eq
      | apply move_eq
      | apply ins_eq
      | apply mark_eq
      | apply emit_eq
      | apply freshLabel_eq
      | apply emit_branch_eq
      | apply emit_branchCond_eq
      | apply emit_compareBranch_eq
      | apply emit_adr_eq
      | apply related_bind
      | apply related_forIn
      | apply related_range
      | apply related_ite
      | apply related_option
      | mirror_cases
      | mirror_intro

#print axioms move_eq
#print axioms constant_eq
#print axioms addReg_eq
#print axioms memoryAt_eq
#print axioms slot_eq
#print axioms normalize_eq
#print axioms signedExtend_eq
#print axioms homePointer_eq
#print axioms readHome_eq
#print axioms writeHome_eq
#print axioms spill_eq
#print axioms bufferPart_eq
#print axioms compare_eq
#print axioms setCondition_eq
end CheckCost.Mirror
