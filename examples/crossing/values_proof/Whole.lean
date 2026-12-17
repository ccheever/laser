-- Transfer the same composition rule to a single editable root.
namespace Whole
open Laser.Values Caller

def spec : Dispatch := fun n _ => .enter [⟨0,n⟩]

theorem safe : Admits [.edit] spec := by
  intro n _ x
  simp [spec,accepts]

theorem connect (body : Direct.AllInputs) : Direct.ConnectedTo spec := by
  refine compose (pre := inputs Direct.trial.modes .all) body ?_ ?_ safe ?_
  · intro n h x
    rfl
  · exact ⟨1,fun _ => 0,_,by decide,rfl⟩
  · intro v hv x vs route
    have ok := safe _ hv.1 x
    rw [route] at ok
    exact ready hv ok

end Whole
