-- @ref LLP 0049.002#caller-review-revision — independent dispatch
-- specification, in parent elements. Also used by the negative trials.
namespace Split
open Laser.Values Caller

def spec (left right : Bool) : Dispatch := fun n x =>
  let k := (x 1).toNat
  if n < k then .stop 2 else
    let m := min k (n-k)
    .enter [⟨0,if left then m else k⟩,⟨k,if right then m else n-k⟩]

theorem live (left right : Bool) : Reaches (spec left right) :=
  ⟨2,fun _ => 1,[⟨0,1⟩,⟨1,1⟩],by decide,by cases left <;> cases right <;> rfl⟩

theorem safe (left right : Bool) : Admits [.edit,.edit] (spec left right) := by
  intro n _ x
  unfold spec
  dsimp only
  split
  · trivial
  · cases left <;> cases right <;> simp [accepts,separate] <;> omega

end Split
