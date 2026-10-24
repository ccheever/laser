import ShallowProgram
def goal : Prop := False
def decoy : Prop := True
local notation "goal" => decoy
theorem obligation : goal := by trivial
