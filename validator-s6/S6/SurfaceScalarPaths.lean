import S6.SurfaceCallPaths
import S6.SurfaceScalar

-- @ref LLP 0002.003#4-sequence-gates-and-cost — pure scalar certificates lift to permission-carrying paths.
namespace S6.Surface
open Validator.Showcase.FragmentV1
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

theorem size_asInt (n : Nat) (small : n < 2^64) : (Val.nat .size n).asInt = .ok (n : Int) := by
  simp [Val.asInt,Val.nat,Value.asInt,integer,IntTy.signed,IntTy.width,Width.bits,
    lift,Except.mapError,Bind.bind,Except.bind,Pure.pure,Except.pure,
    show (Signedness.unsigned == .signed) = false from rfl,Nat.mod_eq_of_lt small]

theorem checked_size (n : Nat) (bound : n ≤ IntTy.size.max) : checkedInt .size n = .ok (Val.nat .size n) := by
  change n ≤ 9007199254740991 at bound
  have upper : (n : Int) ≤ 9007199254740991 := by omega
  have lower : (0 : Int) ≤ n := by omega
  simp only [checkedInt,IntTy.min,IntTy.max,upper,lower,and_self,↓reduceIte]
  simp [Val.nat,IntTy.width]
  all_goals omega

namespace ExprPath

theorem len (read : machineRead s.context s.loans b = .ok (.buffer descriptor))
    (bound : descriptor.length ≤ IntTy.size.max) :
    ExprPath layouts p (.len b) s (Val.nat .size descriptor.length) s := by
  intro stack
  have step : machineStep layouts p (s.machine (.expression (.len b)) stack) =
      s.machine (.value (Val.nat .size descriptor.length)) stack := by
    simp [machineStep,Scope.machine,read,checked_size _ bound,Bind.bind,Except.bind,Machine.accept,Machine.next]
  exact .next step .refl

theorem byteIndex (index : ExprPath layouts p i s v t) (nat : v.asNat = .ok n)
    (read : readField layouts t.context b n "value" = .ok result) :
    ExprPath layouts p (.index b i) s result t := by
  intro stack
  exact .next rfl (path_trans (index (.index b (some "value") false :: stack))
    (.next (by simp [machineStep,Scope.machine,Machine.accept,Machine.next,nat,lift,read,
      Except.mapError,Bind.bind,Except.bind]) .refl))

theorem conditional (test : ExprPath layouts p condition s (.bool b) t)
    (branch : ExprPath layouts p (if b then yes else no) t v u) :
    ExprPath layouts p (.conditional condition yes no) s v u := by
  intro stack
  exact .next rfl (path_trans (test (.conditional yes no :: stack)) (.next rfl (branch stack)))

theorem nat_binary [Unsigned k]
    (left : ExprPath layouts p lhs s (Val.nat k x) s) (right : ExprPath layouts p rhs s (Val.nat k y) s)
    (notAnd : (op == .andThen) = false) (notOr : (op == .orElse) = false)
    (smallX : x < 2^k.width.bits) (smallY : y < 2^k.width.bits)
    (operation : (show EvalM Val from match op with
      | .eq => .ok (.bool (x == y)) | .ne => .ok (.bool (x != y))
      | .lt => .ok (.bool (x < y)) | .le => .ok (.bool (x ≤ y)) | .ge => .ok (.bool (x ≥ y))
      | .add => if x+y ≤ k.max then .ok (Val.nat k (x+y)) else .error (.trap "E_OVERFLOW")
      | .sub => if y ≤ x then .ok (Val.nat k (x-y)) else .error (.trap "E_OVERFLOW")
      | _ => checkedBinary op (Val.nat k x) (Val.nat k y)) = .ok v) :
    ExprPath layouts p (.binary op lhs rhs) s v s := by
  apply binary left right notAnd notOr
  cases op <;> exact (checked_nat k x y smallX smallY).trans operation

end ExprPath
end S6.Surface
