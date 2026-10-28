import S6.Helpers.NumberMantissaHistory

-- @ref LLP 0002.003.001#8-the-s6-pilot — exact saturated exponent arithmetic and cursor advancement at arbitrary source scopes.
namespace S6.Pilot.NumberJoint
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
open ScopedReplay
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {loans : List String} [ClearLoans loans]
variable {a : EntryInput} {ir : Config} {ctx : Surface.Context} {begin finish pos exponent : Nat} {s : Mantissa}

structure ExponentBindings (ctx : Surface.Context) (s : Mantissa) (negative : Bool) (pos exponent : Nat) : Prop where
  counters : MantissaBindings ctx {s with pos := pos}
  exponent : ctx.read "exponent" = .ok (signedVal exponent)
  negative : ctx.read "negative" = .ok (.bool negative)

theorem u8_asInt (small : n<256) : (Val.nat .u8 n).asInt = .ok (n : Int) := by
  simp [Val.asInt,Val.nat,Value.asInt,integer,IntTy.signed,IntTy.width,Width.bits,
    lift,Except.mapError,Bind.bind,Except.bind,Pure.pure,Except.pure,
    show (Signedness.unsigned == .signed)=false from rfl,Nat.mod_eq_of_lt small]

theorem pure_u8_i64 (value : PureValue (loans := loans) ls p ctx e (Val.nat .u8 n)) (small : n<256) :
    PureValue (loans := loans) ls p ctx (.cast e .i64) (signedVal (n : Int)) := by
  intro readonly
  apply ExprPath.unary (op := .cast .i64) (value readonly) _ (by intro stack;rfl)
  change ((Val.nat .u8 n).asInt >>= checkedInt .i64) = _
  rw [u8_asInt small]
  exact checked_signed (by constructor <;> omega)

def exponentStepContext (a : EntryInput) (mem : Mem) (ctx : Surface.Context) (pos exponent : Nat) : Surface.Context :=
  let next := if exponent<65536 then ctx.set "exponent" (signedVal (exponentStep exponent (byteAt a mem pos))) else ctx
  next.set "pos" (Val.nat .size (pos+1))

theorem exponent_arithmetic_path (h : SourceData a ir ctx begin finish)
    (posRead : ctx.read "pos" = .ok (Val.nat .size pos)) (expRead : ctx.read "exponent" = .ok (signedVal exponent))
    (gap : pos<finish) (bound : exponent≤655359) (digit : digitByte (byteAt a ir.state.mem pos)=true) :
    PureValue (loans := loans) fullLayouts fullProgram ctx
      (.binary .add (.binary .mul (.var "exponent") (.num .i64 10))
        (.cast (.group (.binary .sub (.index "b" (.var "pos")) (.num .u8 48))) .i64))
      (signedVal (exponent*10+(byteAt a ir.state.mem pos-48) : Nat)) := by
  have hn : a.n≤16777214 := h.source.1.1.1
  have hf:=h.bounds.2
  have byteBound := decimal_digit_bounds digit
  have byte := source_index (loans := loans) h pos (by omega)
    (PureValue.var (loans := loans) (layouts := fullLayouts) (p := fullProgram) posRead)
  have subtract := pure_nat_sub (loans := loans) (ls := fullLayouts) (p := fullProgram) byte
    (PureValue.num (loans := loans) (layouts := fullLayouts) (p := fullProgram) (n := 48) (by decide)) (ir.state.mem _).isLt (by decide) byteBound.1
  have grouped : PureValue (loans := loans) fullLayouts fullProgram ctx (.group (.binary .sub (.index "b" (.var "pos")) (.num .u8 48)))
      (Val.nat .u8 (byteAt a ir.state.mem pos-48)) := fun readonly => ExprPath.group (subtract readonly)
  have cast := pure_u8_i64 (loans := loans) grouped (by omega)
  have product := pure_i64_mul (loans := loans) (ls := fullLayouts) (p := fullProgram)
    (PureValue.var (loans := loans) expRead) (pure_signed_num (loans := loans) 10 (by decide))
    (by constructor <;> omega) (by constructor <;> decide) (by constructor <;> omega)
  have sum := pure_i64_add (loans := loans) (ls := fullLayouts) (p := fullProgram) product cast
    (by constructor <;> omega) (by constructor <;> omega) (by constructor <;> omega)
  simpa only [Int.natCast_add,Int.natCast_mul] using sum

theorem exponent_step_path (h : SourceData a ir ctx begin finish) (reads : ExponentBindings ctx s negative pos exponent)
    (gap : pos<finish) (bound : exponent≤655359) (digit : digitByte (byteAt a ir.state.mem pos)=true) :
    TemplateReplay (writes := exponentWrites) (loans := loans) fullLayouts fullProgram exponentBody ctx .normal
      (exponentStepContext a ir.state.mem ctx pos exponent) := by
  have hn : a.n≤16777214 := h.source.1.1.1
  have hf:=h.bounds.2
  have signedTest := pure_signed_binary (loans := loans) (ls := fullLayouts) (p := fullProgram)
    (op := .lt) (PureValue.var (loans := loans) reads.exponent) (pure_signed_num (loans := loans) 65536 (by decide))
    (by constructor <;> omega) (by constructor <;> decide) rfl rfl rfl
  have test : PureValue (loans := loans) fullLayouts fullProgram ctx
      (.binary .lt (.var "exponent") (.num .i64 65536)) (.bool (decide (exponent<65536))) :=
    signedTest.trans (by simp;omega)
  apply TemplateReplay.branch test
  by_cases more : exponent<65536
  · simp only [more,decide_true,ite_true,List.append_eq,List.cons_append,List.nil_append]
    apply TemplateReplay.setLocal (exponent_arithmetic_path (loans := loans) h reads.counters.pos reads.exponent gap bound digit) _ (by decide)
    have path := TemplateReplay.add_local (loans := loans) (writes := exponentWrites) (layouts := fullLayouts) (p := fullProgram) (name := "pos") (k := .size) (x := pos) (y := 1)
      (c := ctx.set "exponent" (signedVal (exponent*10+(byteAt a ir.state.mem pos-48) : Nat)))
      (by simpa using reads.counters.pos) (by change pos<2^64;omega) (by decide) (by decide)
      (by change pos+1≤9007199254740991;omega) (TemplateReplay.nil (loans := loans) (writes := exponentWrites)) (by decide)
    simpa only [exponentStepContext,exponentStep,more,ite_true,List.append_eq,List.nil_append] using path
  · simp only [more,decide_false,Bool.false_eq_true,ite_false,List.append_eq,List.nil_append]
    simpa only [exponentStepContext,more,ite_false] using
      (TemplateReplay.add_local (loans := loans) (writes := exponentWrites) (layouts := fullLayouts) (p := fullProgram) reads.counters.pos
        (by change pos<2^64;omega) (by decide) (by decide) (by change pos+1≤9007199254740991;omega)
        (TemplateReplay.nil (loans := loans) (writes := exponentWrites)) (by decide))

theorem exponent_step_heap : (exponentStepContext a mem ctx pos exponent).heap=ctx.heap := by
  by_cases more : exponent<65536 <;> simp [exponentStepContext,more,Surface.Context.set]

theorem exponent_step_data (h : SourceData a ir ctx begin finish) :
    SourceData a ir (exponentStepContext a ir.state.mem ctx pos exponent) begin finish := by
  apply h.same_heap _ _ _ exponent_step_heap
  all_goals by_cases more : exponent<65536 <;> simp [exponentStepContext,more]

theorem exponent_step_bindings (reads : ExponentBindings ctx s negative pos exponent) :
    ExponentBindings (exponentStepContext a mem ctx pos exponent) s negative (pos+1) (exponentStep exponent (byteAt a mem pos)) := by
  by_cases more : exponent<65536
  all_goals
    constructor
    · constructor <;> simp [exponentStepContext,more,exponentStep,Val.nat,signedVal,
        reads.counters.pos,reads.counters.digits,reads.counters.zeros,reads.counters.significant,reads.counters.fraction,reads.counters.comparison]
    · simp [exponentStepContext,more,exponentStep,signedVal,reads.exponent]
    · simp [exponentStepContext,more,reads.negative]

#print axioms u8_asInt
#print axioms pure_u8_i64
#print axioms exponent_arithmetic_path
#print axioms exponent_step_path
#print axioms exponent_step_heap
#print axioms exponent_step_data
#print axioms exponent_step_bindings
end S6.Pilot.NumberJoint
