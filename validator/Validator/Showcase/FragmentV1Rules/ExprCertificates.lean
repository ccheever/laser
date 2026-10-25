import Validator.Showcase.FragmentV1Rules.SizeArithmetic
import Validator.Showcase.FragmentV1Rules.Symbolic
import Validator.Showcase.FragmentV1Rules.Clauses

/-!
[inferred] Small expression certificates avoid normalizing nested guard arithmetic.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — checked nested expressions.
-/
namespace Validator.Showcase.FragmentV1.Hoare.Symbolic
variable {env : Env} {lengths : Name → EvalM Value}

theorem expr_binary (ha : eval env lengths a = .ok x) (hb : eval env lengths b = .ok y)
    (hop : evalBinary op sign x y = .ok v) : eval env lengths (.binary op sign a b) = .ok v := by
  rw [eval,ha,hb]; exact hop

theorem expr_safe (ha : eval env lengths a = .ok x) (hb : eval env lengths b = .ok y)
    (hop : safeResult op sign x y lo hi = .ok flag) :
    eval env lengths (.safe op sign a b lo hi) = .ok (.bool flag) := by
  rw [eval,ha,hb]
  exact eval_bool_of_ok hop

theorem expr_and (ha : eval env lengths a = .ok (.bool x)) (hb : eval env lengths b = .ok (.bool y)) :
    eval env lengths (.andThen a b) = .ok (.bool (x && y)) := by
  rw [eval,ha]; cases x <;> simp [Value.asBool,hb,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem expr_or (ha : eval env lengths a = .ok (.bool x)) (hb : eval env lengths b = .ok (.bool y)) :
    eval env lengths (.orElse a b) = .ok (.bool (x || y)) := by
  rw [eval,ha]; cases x <;> simp [Value.asBool,hb,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem expr_not (ha : eval env lengths a = .ok (.bool x)) :
    eval env lengths (.boolNot a) = .ok (.bool (!x)) := by
  rw [eval,ha]; rfl

theorem clauses_cons_true (h : eval env lengths clause.proposition = .ok (.bool true))
    (tail : clauses env lengths rest = .ok none) : clauses env lengths (clause::rest) = .ok none := by
  rw [clauses,h]; exact tail

end Validator.Showcase.FragmentV1.Hoare.Symbolic
