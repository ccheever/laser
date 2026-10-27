import S6.Helpers.NumberSourceTerms

-- @ref LLP 0002.003.001#8-the-s6-pilot — scoped scalar updates preserve numeric read correspondence.
namespace S6.Pilot.NumberJoint
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
open ScopedReplay
open ScopeTemplate (LoanFree)
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {loans writes : List String} [ClearLoans loans]

theorem read_set_boolean (ctx : Surface.Context) (name : String) (b : Bool) : (ctx.set name (.bool b)).read name = .ok (.bool b) := by
  simp [Surface.Context.set,Surface.Context.read,List.find?,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem MantissaBindings.aux (h : MantissaBindings ctx s) (name : String) (value : Val) (fresh : name ∈ ["d","t","exponent","negative","order"]) :
    MantissaBindings (ctx.set name value) s := by
  have different (key : String) (member : key ∈ ["pos","integer_digits","zeros","significant","fraction","comparison"]) : key ≠ name := by
    simp only [List.mem_cons,List.mem_nil_iff,or_false] at fresh member
    rcases fresh with rfl | rfl | rfl | rfl | rfl <;> rcases member with rfl | rfl | rfl | rfl | rfl | rfl <;> decide
  exact ⟨(read_set_other _ _ _ _ (different _ (by simp))).trans h.pos,
    (read_set_other _ _ _ _ (different _ (by simp))).trans h.digits,
    (read_set_other _ _ _ _ (different _ (by simp))).trans h.zeros,
    (read_set_other _ _ _ _ (different _ (by simp))).trans h.significant,
    (read_set_other _ _ _ _ (different _ (by simp))).trans h.fraction,
    (read_set_other _ _ _ _ (different _ (by simp))).trans h.comparison⟩

theorem signed_counter_add {n : Nat} (small : n ≤ 16777214) :
    checkedBinary .add (signedVal (n : Int)) (signedVal 1) = .ok (signedVal (n+1 : Nat)) := by
  have nr : SignedRange (n : Int) := by constructor <;> omega
  have one : SignedRange 1 := by constructor <;> decide
  have sum : SignedRange ((n : Int)+1) := by constructor <;> omega
  simpa only [Int.natCast_add,Int.natCast_one] using (signed_binary (op := .add) nr one).trans (checked_signed sum)

theorem add_counter {n : Nat} [LoanFree loans name] (read : ctx.read name = .ok (signedVal n)) (small : n ≤ 16777214)
    (rest : TemplateReplay (writes := writes) (loans := loans) fullLayouts fullProgram ss
      (ctx.set name (signedVal (n+1 : Nat))) flow final) (root : name ∈ writes := by decide) :
    TemplateReplay (writes := writes) (loans := loans) fullLayouts fullProgram (.addAssign (.local name) (.num .i64 1) :: ss) ctx flow final := by
  exact TemplateReplay.addAssign read (pure_signed_num (loans := loans) 1 (by decide)) (signed_counter_add small) rest root

theorem signed_eq_path (left : PureValue (loans := loans) ls p ctx lhs (signedVal x))
    (right : PureValue (loans := loans) ls p ctx rhs (signedVal y)) (xr : SignedRange x) (yr : SignedRange y) :
    PureValue (loans := loans) ls p ctx (.binary .eq lhs rhs) (.bool (decide (x=y))) := by
  apply pure_signed_binary left right xr yr rfl rfl
  by_cases same : x = y
  · simp [signedBinary,same]
  · simp [signedBinary,beq_eq_false_iff_ne.mpr same,same]

theorem pure_nat_gt (left : PureValue (loans := loans) ls p ctx lhs (Val.nat .u8 x))
    (right : PureValue (loans := loans) ls p ctx rhs (Val.nat .u8 y)) (hx : x<256) (hy : y<256) :
    PureValue (loans := loans) ls p ctx (.binary .gt lhs rhs) (.bool (x>y)) := by
  intro readonly
  apply ExprPath.binary (left readonly) (right readonly) rfl rfl
  simp [checkedBinary,Val.nat,IntTy.signed,IntTy.width,Width.bits,Value.asNat,lift,Except.mapError,
    show (IntTy.u8 != IntTy.u8) = false from rfl,Nat.mod_eq_of_lt hx,Nat.mod_eq_of_lt hy,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem significant_increment (read : ctx.read "significant" = .ok (Val.nat .size significant)) (small : significant ≤ 16777214) :
    TemplateReplay (writes := mantissaWrites) (loans := loans) fullLayouts fullProgram [.addAssign (.local "significant") (.num .size 1)] ctx .normal
      (ctx.set "significant" (Val.nat .size (significant+1))) := by
  apply TemplateReplay.add_local read (by change significant<2^64;omega) (by decide) (by decide)
    (by change significant+1≤9007199254740991;omega)
    (TemplateReplay.nil (writes := mantissaWrites) (loans := loans)) (by decide)

def comparisonContext (ctx : Surface.Context) (significant : Nat) (comparison : Int) (d : Nat) : Surface.Context :=
  let threshold := thresholdValue significant
  let compared := if comparison = 0 then
    let ct := ctx.set "t" (Val.nat .u8 threshold)
    if d < threshold then ct.set "comparison" (signedVal (-1))
    else if d > threshold then ct.set "comparison" (signedVal 1) else ct
  else ctx
  compared.set "significant" (Val.nat .size (significant+1))

theorem comparison_tail_path (dRead : ctx.read "d" = .ok (Val.nat .u8 d))
    (sigRead : ctx.read "significant" = .ok (Val.nat .size significant))
    (cmpRead : ctx.read "comparison" = .ok (signedVal comparison))
    (byteSmall : d<256) (sigSmall : significant≤16777214) (cmpLo : -1≤comparison) (cmpHi : comparison≤1) :
    TemplateReplay (writes := mantissaWrites) (loans := loans) fullLayouts fullProgram comparisonTail ctx .normal
      (comparisonContext ctx significant comparison d) := by
  have cr : SignedRange comparison := by constructor <;> omega
  have zero : SignedRange 0 := by constructor <;> decide
  have thresholdSmall : thresholdValue significant < 256 := by
    rw [thresholdValue_digit];have h:=poolDigit_bound significant;omega
  have test := signed_eq_path (loans := loans) (ls := fullLayouts) (p := fullProgram)
    (PureValue.var (loans := loans) cmpRead) (pure_signed_num (loans := loans) 0 (by decide)) cr zero
  try simp only [Int.natCast_zero] at test
  apply TemplateReplay.branch test
  by_cases same : comparison = 0
  · simp only [same,decide_true,ite_true,List.append_nil,List.cons_append,List.nil_append]
    apply TemplateReplay.binding (threshold_call (loans := loans) (PureValue.var (loans := loans) sigRead) (by change significant<2^64;omega))
    apply TemplateReplay.elseIf (loans := loans) (writes := mantissaWrites)
    apply TemplateReplay.branch (pure_nat_lt (loans := loans) (ls := fullLayouts) (p := fullProgram)
      (PureValue.var (loans := loans) (by simpa using (read_set_other ctx "t" "d" (Val.nat .u8 (thresholdValue significant)) (by decide)).trans dRead))
      (PureValue.var (loans := loans) (read_set_scalar _ _ _ _)) byteSmall thresholdSmall)
    by_cases less : d < thresholdValue significant
    · simp only [less,decide_true,ite_true,List.cons_append,List.nil_append]
      apply TemplateReplay.setLocal (pure_negative_num (loans := loans) 1 (by constructor <;> decide)) _ (by decide)
      simpa only [Val.nat,IntTy.width,Width.bits,Int.natCast_one,List.append_eq,List.nil_append,comparisonContext,same,less,ite_true] using significant_increment (loans := loans)
        (by simpa using sigRead) sigSmall
    · simp only [less,decide_false,Bool.false_eq_true,ite_false,List.cons_append,List.nil_append]
      apply TemplateReplay.branch (pure_nat_gt (loans := loans) (ls := fullLayouts) (p := fullProgram)
        (PureValue.var (loans := loans) (by simpa using dRead))
        (PureValue.var (loans := loans) (read_set_scalar _ _ _ _)) byteSmall thresholdSmall)
      by_cases greater : d > thresholdValue significant
      · simp only [greater,decide_true,ite_true,List.cons_append,List.nil_append]
        apply TemplateReplay.setLocal (pure_signed_num (loans := loans) 1 (by decide)) _ (by decide)
        simpa only [Val.nat,IntTy.width,Width.bits,Int.natCast_one,List.append_eq,List.nil_append,comparisonContext,same,less,greater,ite_false,ite_true] using significant_increment (loans := loans)
          (by simpa using sigRead) sigSmall
      · simp only [greater,decide_false,Bool.false_eq_true,ite_false,List.nil_append]
        simpa only [Val.nat,IntTy.width,Width.bits,Int.natCast_one,List.append_eq,List.nil_append,comparisonContext,same,less,greater,ite_false,ite_true] using significant_increment (loans := loans)
          (by simpa using sigRead) sigSmall
  · try simp only [Int.natCast_zero,same,decide_false,Bool.false_eq_true,ite_false,List.nil_append]
    simpa only [Val.nat,IntTy.width,Width.bits,Int.natCast_one,List.append_eq,List.nil_append,comparisonContext,same,ite_false] using significant_increment (loans := loans) sigRead sigSmall

#print axioms read_set_boolean
#print axioms MantissaBindings.aux
#print axioms signed_counter_add
#print axioms add_counter
#print axioms signed_eq_path
#print axioms significant_increment
#print axioms comparison_tail_path
end S6.Pilot.NumberJoint
