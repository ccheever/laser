-- @ref LLP 0049.004#revision — correct placements, wrong operator.
-- The caller and input words come from fresh queries on one K source.
namespace Drift
open Laser.Values Arm Refute
set_option maxRecDepth 8000
set_option maxHeartbeats 3000000

def input : Args := fun _ => ⟨0,3,0⟩
def data : Heap := ⟨fun i => if i == 8 then 4 else 3,[]⟩

theorem sameSource : Direct.portable = Replacement.Direct.portable := rfl
example : both Direct.trial input data (fun _ => 0) =
    (some (1,[(16,4)]),some (1,[(16,4)])) := by decide +kernel
example : both Replacement.Direct.trial input data (fun _ => 0) =
    (some (1,[(16,4)]),some (1,[(16,10)])) := by decide +kernel

theorem wrong : ¬ Replacement.Direct.AllInputs := by
  rintro ⟨_,code,h,all⟩
  have valid : inputs Replacement.Direct.trial.modes .all input := by
    constructor
    · intro i _
      simp [input,Arg.valid,Arg.addr]
    · simp
  have eq := projects _ _ _ _ _ _ _ (all _ valid data (fun _ => 0) false)
  have image : code = (decode Replacement.Direct.trial.words).getD [] := by
    rw [h]
    rfl
  rw [image] at eq
  have bad : (both Replacement.Direct.trial input data (fun _ => 0)).2 ≠
      (both Replacement.Direct.trial input data (fun _ => 0)).1 := by decide +kernel
  exact bad eq
end Drift
