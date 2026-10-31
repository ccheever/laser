import SDscan.Split.HelperIdent.CopyParts
import SDscan.Split.HelperIdent.AtHomes

/-! [inferred] Project the scalar lookahead reloads at their actual homes.
-- @ref LLP 0002.003#34-producers — restore cursor and limit independently of byte-at scratch registers.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine SPromote.CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem reloads_fields_aux (s target : Arm64.State)
    (view : SPromote.WordView.view 3238 (s.x 6) target =
      SPromote.Transfer.execute (helperReloads.map Copy.pair) (SPromote.WordView.view 3238 (s.x 6) s)) :
    target.x 6 = s.x 6 ∧
    target.x 10 = s.mem.readLE (s.x 6+(8392#64)) 8 ∧
    target.x 11 = s.mem.readLE (s.x 6+(8400#64)) 8 ∧
    target.x 13 = s.mem.readLE (s.x 6+(2288#64)) 8 := by
  have one (q : Nat) := congrArg (fun values : Nat → Addr => values q) view
  have h6 := one 6
  have h10 := one 10
  have h11 := one 11
  have h13 := one 13
  simp [helperReloads,Copy.pair,SPromote.ScalarMachine.slotName,SPromote.Transfer.execute,
    SPromote.Placement.copy,SPromote.Placement.write,SPromote.WordView.view,Fin.instOfNat,Fin.ofNat,Nat.reduceMod] at h6 h10 h11 h13
  exact ⟨h6,h10,h11,h13⟩

theorem reloads_fields (s : Arm64.State) (nowrap : (s.x 6).toNat+25904 ≤ 2^64) :
    (Lower.execList (sourceSlice 38 4) s).x 6 = s.x 6 ∧
    (Lower.execList (sourceSlice 38 4) s).x 10 = s.mem.readLE (s.x 6+(8392#64)) 8 ∧
    (Lower.execList (sourceSlice 38 4) s).x 11 = s.mem.readLE (s.x 6+(8400#64)) 8 ∧
    (Lower.execList (sourceSlice 38 4) s).x 13 = s.mem.readLE (s.x 6+(2288#64)) 8 :=
  reloads_fields_aux s _ (reloads_view (s.x 6) s rfl nowrap)

#print axioms reloads_fields
end SDscan.Split.HelperIdent
