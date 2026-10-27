import S6.SurfaceReplay

-- @ref LLP 0002.003#4-sequence-gates-and-cost — scalar replay uses proved paths, never raw evaluation equalities.
namespace S6.Surface
open Validator.Showcase.FragmentV1
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

variable [Unsigned k]

theorem pure_nat_eq (left : PureValue ls p c lhs (Val.nat k x)) (right : PureValue ls p c rhs (Val.nat k y))
    (hx : x < 2^k.width.bits) (hy : y < 2^k.width.bits) :
    PureValue ls p c (.binary .eq lhs rhs) (.bool (x == y)) := by
  intro readonly
  exact ExprPath.nat_binary (left readonly) (right readonly) rfl rfl hx hy rfl

theorem pure_nat_ne (left : PureValue ls p c lhs (Val.nat k x)) (right : PureValue ls p c rhs (Val.nat k y))
    (hx : x < 2^k.width.bits) (hy : y < 2^k.width.bits) :
    PureValue ls p c (.binary .ne lhs rhs) (.bool (x != y)) := by
  intro readonly
  exact ExprPath.nat_binary (left readonly) (right readonly) rfl rfl hx hy rfl

theorem pure_nat_lt (left : PureValue ls p c lhs (Val.nat k x)) (right : PureValue ls p c rhs (Val.nat k y))
    (hx : x < 2^k.width.bits) (hy : y < 2^k.width.bits) :
    PureValue ls p c (.binary .lt lhs rhs) (.bool (x < y)) := by
  intro readonly
  exact ExprPath.nat_binary (left readonly) (right readonly) rfl rfl hx hy rfl

theorem pure_nat_le (left : PureValue ls p c lhs (Val.nat k x)) (right : PureValue ls p c rhs (Val.nat k y))
    (hx : x < 2^k.width.bits) (hy : y < 2^k.width.bits) :
    PureValue ls p c (.binary .le lhs rhs) (.bool (x ≤ y)) := by
  intro readonly
  exact ExprPath.nat_binary (left readonly) (right readonly) rfl rfl hx hy rfl

theorem pure_nat_ge (left : PureValue ls p c lhs (Val.nat k x)) (right : PureValue ls p c rhs (Val.nat k y))
    (hx : x < 2^k.width.bits) (hy : y < 2^k.width.bits) :
    PureValue ls p c (.binary .ge lhs rhs) (.bool (x ≥ y)) := by
  intro readonly
  exact ExprPath.nat_binary (left readonly) (right readonly) rfl rfl hx hy rfl

theorem pure_nat_add (left : PureValue ls p c lhs (Val.nat k x)) (right : PureValue ls p c rhs (Val.nat k y))
    (hx : x < 2^k.width.bits) (hy : y < 2^k.width.bits) (bound : x+y ≤ k.max) :
    PureValue ls p c (.binary .add lhs rhs) (Val.nat k (x+y)) := by
  intro readonly
  exact ExprPath.nat_binary (left readonly) (right readonly) rfl rfl hx hy (by simp [bound])

theorem pure_nat_sub (left : PureValue ls p c lhs (Val.nat k x)) (right : PureValue ls p c rhs (Val.nat k y))
    (hx : x < 2^k.width.bits) (hy : y < 2^k.width.bits) (bound : y ≤ x) :
    PureValue ls p c (.binary .sub lhs rhs) (Val.nat k (x-y)) := by
  intro readonly
  exact ExprPath.nat_binary (left readonly) (right readonly) rfl rfl hx hy (by simp [bound])

theorem pure_local_eq (read : c.read name = .ok (Val.nat k x))
    (hx : x < 2^k.width.bits) (hy : y < 2^k.width.bits) (literal : y ≤ k.max) :
    PureValue ls p c (.binary .eq (.var name) (.num k y)) (.bool (x == y)) :=
  pure_nat_eq (PureValue.var read) (PureValue.num literal) hx hy

theorem pure_local_eq_false (read : c.read name = .ok (Val.nat k x))
    (hx : x < 2^k.width.bits) (hy : y < 2^k.width.bits) (literal : y ≤ k.max) (different : x ≠ y) :
    PureValue ls p c (.binary .eq (.var name) (.num k y)) (.bool false) :=
  (pure_local_eq read hx hy literal).trans (by simp [different])

theorem pure_andThen (left : PureValue ls p c lhs (.bool a)) (right : PureValue ls p c rhs (.bool b)) :
    PureValue ls p c (.binary .andThen lhs rhs) (.bool (a && b)) := by
  intro readonly
  exact ExprPath.andThen (left readonly) (right readonly)

theorem pure_orElse (left : PureValue ls p c lhs (.bool a)) (right : PureValue ls p c rhs (.bool b)) :
    PureValue ls p c (.binary .orElse lhs rhs) (.bool (a || b)) := by
  intro readonly
  exact ExprPath.orElse (left readonly) (right readonly)

theorem pure_conditional (test : PureValue ls p c e (.bool b))
    (selected : PureValue ls p c (if b then yes else no) value) :
    PureValue ls p c (.conditional e yes no) value := by
  intro readonly
  exact ExprPath.conditional (test readonly) (selected readonly)

end S6.Surface
