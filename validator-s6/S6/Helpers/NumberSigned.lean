import S6.Helpers.NumberTrace

-- @ref LLP 0002.003.001#8-the-s6-pilot — mathematical signed counters lift to exact permission-carrying expressions.
namespace S6.Pilot.NumberJoint
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
open ScopedReplay
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def signedVal (x : Int) : Val := .scalar .i64 (.bits .w64 (BitVec.ofInt 64 x))
def SignedRange (x : Int) : Prop := -9223372036854775808 ≤ x ∧ x ≤ 9223372036854775807

theorem signed_asInt (small : SignedRange x) : (signedVal x).asInt = .ok x := by
  simp only [signedVal,Val.asInt,IntTy.signed,Value.asInt,integer]
  simp [show (Signedness.signed == .signed) = true from rfl,signed64_roundtrip small,lift,Except.mapError,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem checked_signed (small : SignedRange x) : checkedInt .i64 x = .ok (signedVal x) := by
  have bound : IntTy.i64.min ≤ x ∧ x ≤ IntTy.i64.max := by
    change -9223372036854775808 ≤ x ∧ x ≤ (9223372036854775807 : Nat)
    exact small
  simpa only [checkedInt,bound,and_self,ite_true,signedVal,IntTy.width,Width.bits]

theorem signed_binary (leftRange : SignedRange x) (rightRange : SignedRange y) :
    checkedBinary op (signedVal x) (signedVal y) = signedBinary op .i64 x y := by
  simp only [checkedBinary,signedVal,IntTy.signed,show (IntTy.i64 != IntTy.i64) = false from rfl,Bool.false_and,↓reduceIte]
  change ((signedVal x).asInt >>= fun v => (signedVal y).asInt >>= fun w => signedBinary op .i64 v w) = _
  rw [signed_asInt leftRange,signed_asInt rightRange]
  rfl

theorem pure_signed_binary (left : PureValue (loans := loans) ls p ctx lhs (signedVal x))
    (right : PureValue (loans := loans) ls p ctx rhs (signedVal y)) (xr : SignedRange x) (yr : SignedRange y)
    (notAnd : (op == .andThen) = false) (notOr : (op == .orElse) = false)
    (operation : signedBinary op .i64 x y = .ok result) :
    PureValue (loans := loans) ls p ctx (.binary op lhs rhs) result := by
  intro readonly
  exact ExprPath.binary (left readonly) (right readonly) notAnd notOr ((signed_binary xr yr).trans operation)

theorem pure_signed_num (n : Nat) (small : (n : Int) ≤ 9223372036854775807) :
    PureValue (loans := loans) ls p ctx (.num .i64 n) (signedVal n) := by
  have natural : n ≤ IntTy.i64.max := by change n≤9223372036854775807;omega
  simpa only [signedVal,Val.nat,IntTy.width,Width.bits,BitVec.ofInt_natCast] using
    (PureValue.num (loans := loans) (layouts := ls) (p := p) (c := ctx) natural)

theorem pure_boolean_not (value : PureValue (loans := loans) ls p ctx e (.bool b)) :
    PureValue (loans := loans) ls p ctx (.unary .not e) (.bool (!b)) := by
  intro readonly
  exact ExprPath.unary (op := .unary .not) (value readonly) rfl (by intro stack;rfl)

theorem pure_signed_neg (value : PureValue (loans := loans) ls p ctx (.var name) (signedVal x)) (xr : SignedRange x) (nr : SignedRange (-x)) :
    PureValue (loans := loans) ls p ctx (.unary .neg (.var name)) (signedVal (-x)) := by
  intro readonly
  apply ExprPath.unary (op := .unary .neg) (value readonly) _ (by intro stack;rfl)
  simp only [applyUnary,unaryValue,signedVal]
  change ((signedVal x).asInt >>= fun v => checkedInt .i64 (-v)) = _
  rw [signed_asInt xr]
  exact checked_signed nr

theorem pure_negative_num (n : Nat) (small : SignedRange (-(n : Int))) :
    PureValue (loans := loans) ls p ctx (.unary .neg (.num .i64 n)) (signedVal (-(n : Int))) := by
  intro readonly stack
  exact .next (by simp [machineStep,Scope.machine,checked_signed small,Machine.accept,Machine.next]) .refl

theorem pure_i64_add (left : PureValue (loans := loans) ls p ctx lhs (signedVal x))
    (right : PureValue (loans := loans) ls p ctx rhs (signedVal y))
    (xr : SignedRange x) (yr : SignedRange y) (sum : SignedRange (x+y)) :
    PureValue (loans := loans) ls p ctx (.binary .add lhs rhs) (signedVal (x+y)) :=
  pure_signed_binary left right xr yr rfl rfl (checked_signed sum)

theorem pure_i64_sub (left : PureValue (loans := loans) ls p ctx lhs (signedVal x))
    (right : PureValue (loans := loans) ls p ctx rhs (signedVal y))
    (xr : SignedRange x) (yr : SignedRange y) (diff : SignedRange (x-y)) :
    PureValue (loans := loans) ls p ctx (.binary .sub lhs rhs) (signedVal (x-y)) :=
  pure_signed_binary left right xr yr rfl rfl (checked_signed diff)

theorem pure_i64_mul (left : PureValue (loans := loans) ls p ctx lhs (signedVal x))
    (right : PureValue (loans := loans) ls p ctx rhs (signedVal y))
    (xr : SignedRange x) (yr : SignedRange y) (prod : SignedRange (x*y)) :
    PureValue (loans := loans) ls p ctx (.binary .mul lhs rhs) (signedVal (x*y)) :=
  pure_signed_binary left right xr yr rfl rfl (checked_signed prod)

#print axioms signed_asInt
#print axioms checked_signed
#print axioms signed_binary
#print axioms pure_signed_binary
#print axioms pure_signed_num
#print axioms pure_boolean_not
#print axioms pure_signed_neg
#print axioms pure_i64_add
#print axioms pure_i64_sub
#print axioms pure_i64_mul
end S6.Pilot.NumberJoint
