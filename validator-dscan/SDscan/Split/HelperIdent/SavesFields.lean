import SDscan.Split.HelperIdent.CopyParts
import SDscan.Split.HelperIdent.SlotFrames

/-! [inferred] Project the checked save block at the handful of words needed
by scalar lookahead. The memory proof stays symbolic at all other addresses.
-- @ref LLP 0002.003#34-producers — extract actual descriptor/cursor homes from sequential copies.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine SPromote.CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

 theorem helper_saves_fields_aux (s target : Arm64.State)
    (view : SPromote.WordView.view 3238 (s.x 6) target =
      SPromote.Transfer.execute (helperSaves.map Copy.pair) (SPromote.WordView.view 3238 (s.x 6) s)) :
    target.x 6 = s.x 6 ∧
    target.x 11 = s.x 11 ∧
    target.x 10 = s.x 10 ∧
    target.mem.readLE (s.x 6+2272) 8 = s.mem.readLE (s.x 6+8424) 8 ∧
    target.mem.readLE (s.x 6+2280) 8 = s.mem.readLE (s.x 6+8432) 8 ∧
    target.mem.readLE (s.x 6+8400) 8 = s.x 11 ∧
    target.mem.readLE (s.x 6+8392) 8 = s.x 10 := by
  have one (q : Nat) := congrArg (fun values : Nat → Addr => values q) view
  have h6 := one 6
  have h11 := one 11
  have h10 := one 10
  have hSource := one 102272
  have hCapacity := one 102280
  have hCursor := one 108400
  have hLimit := one 108392
  simp [helperSaves,Copy.pair,SPromote.ScalarMachine.slotName,SPromote.Transfer.execute,
    SPromote.Placement.copy,SPromote.Placement.write,SPromote.WordView.view,Fin.instOfNat,Fin.ofNat,Nat.reduceMod] at h6 h11 h10 hSource hCapacity hCursor hLimit
  exact ⟨h6,h11,h10,hSource,hCapacity,hCursor,hLimit⟩

theorem helper_saves_fields (s : Arm64.State) (nowrap : (s.x 6).toNat+25904 ≤ 2^64) :
    (Lower.execList (sourceSlice 26 9) s).x 6 = s.x 6 ∧
    (Lower.execList (sourceSlice 26 9) s).x 11 = s.x 11 ∧
    (Lower.execList (sourceSlice 26 9) s).x 10 = s.x 10 ∧
    (Lower.execList (sourceSlice 26 9) s).mem.readLE (s.x 6+2272) 8 = s.mem.readLE (s.x 6+8424) 8 ∧
    (Lower.execList (sourceSlice 26 9) s).mem.readLE (s.x 6+2280) 8 = s.mem.readLE (s.x 6+8432) 8 ∧
    (Lower.execList (sourceSlice 26 9) s).mem.readLE (s.x 6+8400) 8 = s.x 11 ∧
    (Lower.execList (sourceSlice 26 9) s).mem.readLE (s.x 6+8392) 8 = s.x 10 :=
  helper_saves_fields_aux s (Lower.execList (sourceSlice 26 9) s) (saves_view s nowrap)

#print axioms helper_saves_fields
end SDscan.Split.HelperIdent
