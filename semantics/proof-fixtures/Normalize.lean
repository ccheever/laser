import ShallowProgram
def goal : Prop := ∀ x : BitVec 8, x + 0 = x
theorem obligation : _root_.«goal» := by
  unfold _root_.«goal»
  intros
  bv_normalize
