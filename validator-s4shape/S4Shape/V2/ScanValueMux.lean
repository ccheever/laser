import S4Shape.V2.ScanValueSubst

-- @ref LLP 0002.003#118-s4-the-route — replay collapsed predicate preparations with lazy Boolean expressions.
namespace S4Shape.V2.ScanValues
open Validator Showcase.FragmentV1
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

/-- Equality tests made by the producer must be justified by the instance.
No injectivity of reprStr, and no trusted expression comparison, is assumed. -/
def MuxTests (condition yes no : Expr) : Prop :=
  (Rewrite.same yes no = true → yes = no) ∧
  (Rewrite.same condition no = true → condition = no) ∧
  (Rewrite.same condition yes = true → condition = yes)

/-- Only the selected branch must evaluate. The unselected expression may read
an uninitialized temporary; lazy collapse must never evaluate it. -/
theorem mux_eval (f : Frame) (s : State) (condition yes no : Expr)
    (tests : MuxTests condition yes no)
    (flag value : Bool) (test : eval f s condition = .ok (.bool flag))
    (selected : eval f s (if flag then yes else no) = .ok (.bool value)) :
    eval f s (Rewrite.mux condition yes no) = .ok (.bool value) := by
  unfold Rewrite.mux
  split
  next same =>
    have equal := tests.1 same
    cases flag <;> simpa only [Bool.false_eq_true,ite_false,ite_true,equal] using selected
  next different =>
    split
    next same =>
      have equal := tests.2.1 same
      subst no
      cases flag <;>
        simp_all [eval,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure]
    next different =>
      split
      next same =>
        have equal := tests.2.2 same
        subst yes
        cases flag <;>
          simp_all [eval,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure]
      next different =>
        split
        all_goals cases flag <;>
          simp_all [eval,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure]
        all_goals cases value <;> rfl

/-- Gated checks preserve the original successful proposition on an active
path and succeed without reading it on an inactive path. -/
theorem gated_proposition (f : Frame) (s : State) (path proposition : Expr)
    (flag : Bool) (test : eval f s path = .ok (.bool flag))
    (active : flag = true → eval f s proposition = .ok (.bool true)) :
    eval f s (.orElse (.boolNot path) proposition) = .ok (.bool true) := by
  cases flag <;> simp [eval,test,active,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure]

#print axioms mux_eval
#print axioms gated_proposition
end S4Shape.V2.ScanValues
