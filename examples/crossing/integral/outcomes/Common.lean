-- @ref LLP 0049.014.001#revision — common obligations at the tail call.
open Laser.Edit
set_option maxRecDepth 8192
set_option maxHeartbeats 2400000

theorem forwarded (a : Input) : Direct.caller.args a = a := by
  have ordered : Direct.caller.order = [0,1,2] := by decide +kernel
  unfold Caller.args
  rw [ordered]
  have h : (fun i => a.views ([0,1,2][i]?.getD i)) = a.views := by
    funext i
    match i with
    | 0 | 1 | 2 | _+3 => rfl
  rw [h]

def emptyInput : Input := ⟨fun _ => ⟨0,0⟩,fun _ => 0⟩
theorem emptyValid (p : Profile) (h : p.edit < p.arity) : valid p emptyInput.views := by
  exact ⟨h, fun _ _ => ⟨by change 0 < limit; decide,by change 0+0 < 2^62; decide⟩, fun _ _ _ => Or.inl rfl⟩

theorem tick {c : Arm.Code} {v : Views} {fuel p q : Nat} {s t : Arm.State}
    (op : Arm.Op) (here : c.ops[p]? = some op) (active : op ≠ .ret)
    (h : Arm.step c.edit v p s op = some (q,t)) :
    Arm.run c v (fuel+1) p s = Arm.run c v fuel q t := by
  rw [Arm.run,here]
  cases op <;> first | contradiction | simp only [Option.bind_eq_bind, Option.bind_some, h]
