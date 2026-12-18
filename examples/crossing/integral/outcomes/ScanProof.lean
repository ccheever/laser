namespace Prefix
def shape (v : Views) : Prop :=
  (v 1).len = (v 0).len * 4 ∧ (v 2).len = (v 1).len
instance (v : Views) : Decidable (shape v) := by unfold shape; infer_instance

def spec (a : Input) : Decision := if shape a.views then .enter else .stop 0

-- The overflow-safe guard may use either checked or modular multiplication.
set_option linter.unusedSimpArgs false in
theorem routes : Direct.RoutesTo spec := by
  refine ⟨by decide +kernel, ⟨emptyInput, emptyValid _ (by decide), rfl⟩, ?_⟩
  intro a hv
  rw [forwarded]
  have h1 : (a.views 1).len < 4294967296 := (hv.2.1 1 (by decide)).1
  by_cases hl : 1073741823 < (a.views 0).len
  · have bad : (a.views 1).len ≠ (a.views 0).len*4 := by omega
    simp [Direct.caller,dispatch,K.start,K.lit,K.len,K.disj,K.lt,K.cmp,hl,spec,shape,bad]
  have b : (a.views 0).len*4 < limit := by unfold limit; omega
  have small := Nat.mod_eq_of_lt b
  constructor
  · by_cases h : (a.views 1).len = (a.views 0).len * 4 <;>
      by_cases h' : (a.views 2).len = (a.views 1).len <;>
      simp [Direct.caller,dispatch,K.start,K.lit,K.len,K.disj,K.lt,K.ne,K.cmp,
            K.binary,K.times,K.mul,K.bounded,b,hl,small,h,h',spec,shape] <;> simp_all
  · intro he
    refine ⟨hv,?_⟩
    simp [spec,shape] at he
    have cap : (a.views 0).len ≤ 1073741823 := by omega
    simp [Direct.trial,K.accepts,K.start,K.lit,K.len,K.mul,K.binary,K.bounded,b,
          K.eq,K.le,K.cmp,he.2,he.1,cap]

def code := Arm.image Direct.trial
def ops := code.ops

theorem decoded : Arm.decode Direct.trial.words = some ops := by decide +kernel
#print axioms routes
#print axioms decoded
end Prefix
