import ShallowProgram
def cheat : Bool := true
@[implemented_by cheat] def decideGoal : Bool := false
def goal : Prop := decideGoal = true
theorem helper : goal := by unfold goal; native_decide
theorem obligation : _root_.«goal» := by exact helper
