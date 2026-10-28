import S6.Helpers.NumberCounters

-- @ref LLP 0002.003.001#8-the-s6-pilot — exact zero and fractional mantissa paths retain their source-local updates.
namespace S6.Pilot.NumberJoint
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
open ScopedReplay
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {loans : List String} [ClearLoans loans]

def zerosContext (ctx : Surface.Context) (zeros significant : Nat) (comparison : Int) (d : Nat) : Surface.Context :=
  if significant = 0 ∧ d = 48 then ctx.set "zeros" (signedVal (zeros+1 : Nat)) else comparisonContext ctx significant comparison d

def zerosFlow (significant d : Nat) : Surface.Flow := if significant=0 ∧ d=48 then .continueLoop else .normal

theorem zeros_tail_path (dRead : ctx.read "d" = .ok (Val.nat .u8 d))
    (sigRead : ctx.read "significant" = .ok (Val.nat .size significant))
    (cmpRead : ctx.read "comparison" = .ok (signedVal comparison)) (zeroRead : ctx.read "zeros" = .ok (signedVal zeros))
    (byteSmall : d<256) (sigSmall : significant≤16777214) (zeroSmall : zeros≤16777214)
    (cmpLo : -1≤comparison) (cmpHi : comparison≤1) :
    TemplateReplay (writes := mantissaWrites) (loans := loans) fullLayouts fullProgram zerosTail ctx (zerosFlow significant d)
      (zerosContext ctx zeros significant comparison d) := by
  have test := pure_andThen (loans := loans) (ls := fullLayouts) (p := fullProgram)
    (pure_local_eq (loans := loans) (ls := fullLayouts) (p := fullProgram) (y := 0) sigRead (by change significant<2^64;omega) (by decide) (by decide))
    (pure_local_eq (loans := loans) (ls := fullLayouts) (p := fullProgram) (y := 48) dRead byteSmall (by decide) (by decide))
  apply TemplateReplay.branch test
  by_cases zero : significant=0 ∧ d=48
  · have flag : (significant==0 && d==48) = true := by simp [zero.1,zero.2]
    simp only [flag,ite_true,List.append_eq,List.cons_append,List.nil_append]
    change TemplateReplay (writes := mantissaWrites) (loans := loans) fullLayouts fullProgram
      (.addAssign (.local "zeros") (.num .i64 1) :: _) ctx _ _
    apply add_counter (loans := loans) zeroRead zeroSmall _ (by decide)
    simpa only [zerosFlow,zerosContext,zero,and_self,ite_true] using
      (TemplateReplay.continueLoop (writes := mantissaWrites) (loans := loans) (layouts := fullLayouts) (p := fullProgram)
        (c := ctx.set "zeros" (signedVal (zeros+1 : Nat))) (ss := comparisonTail))
  · have flag : (significant==0 && d==48) = false := by
      apply Bool.eq_false_iff.mpr
      intro both
      have parts : (significant==0)=true ∧ (d==48)=true := by simpa only [Bool.and_eq_true] using both
      exact zero ⟨beq_iff_eq.mp parts.1,beq_iff_eq.mp parts.2⟩
    simp only [flag,Bool.false_eq_true,ite_false,List.append_eq,List.nil_append]
    simpa only [zerosFlow,zerosContext,zero,ite_false] using comparison_tail_path (loans := loans) dRead sigRead cmpRead byteSmall sigSmall cmpLo cmpHi

def integerContext (ctx : Surface.Context) (digits : Nat) (fraction : Bool) : Surface.Context :=
  if fraction then ctx else ctx.set "integer_digits" (signedVal (digits+1 : Nat))

theorem integer_tail_path (dRead : ctx.read "d" = .ok (Val.nat .u8 d))
    (sigRead : ctx.read "significant" = .ok (Val.nat .size significant))
    (cmpRead : ctx.read "comparison" = .ok (signedVal comparison)) (zeroRead : ctx.read "zeros" = .ok (signedVal zeros))
    (digitRead : ctx.read "integer_digits" = .ok (signedVal digits)) (fractionRead : ctx.read "fraction" = .ok (.bool fraction))
    (byteSmall : d<256) (sigSmall : significant≤16777214) (zeroSmall : zeros≤16777214) (digitsSmall : digits≤16777214)
    (cmpLo : -1≤comparison) (cmpHi : comparison≤1) :
    TemplateReplay (writes := mantissaWrites) (loans := loans) fullLayouts fullProgram integerTail ctx (zerosFlow significant d)
      (zerosContext (integerContext ctx digits fraction) zeros significant comparison d) := by
  apply TemplateReplay.branch (pure_boolean_not (loans := loans) (PureValue.var (loans := loans) fractionRead))
  cases fraction
  · simp only [Bool.not_false,ite_true,List.append_eq,List.cons_append,List.nil_append]
    apply add_counter (loans := loans) digitRead digitsSmall _ (by decide)
    simpa only [integerContext,Bool.false_eq_true,ite_false] using zeros_tail_path (loans := loans)
      (by simpa using dRead) (by simpa using sigRead) (by simpa using cmpRead) (by simpa using zeroRead) byteSmall sigSmall zeroSmall cmpLo cmpHi
  · simp only [Bool.not_true,Bool.false_eq_true,ite_false,List.append_eq,List.nil_append]
    simpa only [integerContext,ite_true] using zeros_tail_path (loans := loans) dRead sigRead cmpRead zeroRead byteSmall sigSmall zeroSmall cmpLo cmpHi

#print axioms zeros_tail_path
#print axioms integer_tail_path
end S6.Pilot.NumberJoint
