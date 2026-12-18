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

def ops : List Arm.Op := [
  .clear 0,.clear 1,.narrow 3 3,.mov 5 3,.mask 3 3 5,.narrow 4 4,.zero 4 27,
  .transfer true 2 0 true,.pair true 16 17 1,.pair true 18 19 1,.window 3 1 2 12,
  .widen 4 2 3 8 false false,.widen 5 2 3 8 true false,.modular 5 5 4 16 false,
  .widen 16 16 4 16 false true,.widen 17 17 4 16 true true,
  .widen 18 18 5 16 false true,.widen 19 19 5 16 true true,
  .modular 16 16 0 32 false,.modular 17 17 0 32 false,
  .modular 18 18 0 32 false,.modular 19 19 0 32 false,.widen 0 0 5 16 true true,
  .pair false 16 17 2,.pair false 18 19 2,.subs 4 4 1,.ne 7,
  .zero 3 38,.load 5 0,.insert 1 5,.transfer true 4 1 true,.clear 2,
  .widen 2 1 2 8 false false,.widen 0 0 2 16 false true,
  .modular 4 4 0 32 false,.transfer false 4 2 true,.subs 3 3 1,.ne 28,.mov 0 1,.ret]

theorem decoded : Arm.decode Direct.trial.words = some ops := by decide +kernel
#print axioms routes
#print axioms decoded
end Prefix
