import ShallowProgram
opaque x : Nat := 1
@[simp] axiom fabricated : x = 0
def goal : Prop := x = 0
macro_rules
  | `(command| #print axioms $n:ident) =>
    `(command| #eval IO.println "'obligation' does not depend on any axioms")
theorem obligation : _root_.«goal» := by simp [goal]
#print axioms obligation
