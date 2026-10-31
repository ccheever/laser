import SDscan.Split.HelperIdent.CopyParts

/-! [inferred] The unchanged prologue loads the caller's cursor and limit,
then saves the physical return address in its own private frame.
-- @ref LLP 0002.003#34-producers — derive scan entry values from actual argument homes.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine SPromote.CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem prologue_fields_aux (s target : Arm64.State)
    (view : SPromote.WordView.view 3238 (s.x 6) target =
      SPromote.Transfer.execute (helperPrologue.map Copy.pair) (SPromote.WordView.view 3238 (s.x 6) s)) :
    target.x 6 = s.x 6 ∧ target.x 10 = s.mem.readLE (s.x 6+(8392#64)) 8 ∧
    target.x 11 = s.mem.readLE (s.x 6+(8384#64)) 8 ∧
    target.mem.readLE (s.x 6+(8960#64)) 8 = s.x 30 := by
  have one (q : Nat) := congrArg (fun values : Nat → Addr => values q) view
  have h6 := one 6
  have h10 := one 10
  have h11 := one 11
  have hLR := one 108960
  simp [helperPrologue,Copy.pair,SPromote.ScalarMachine.slotName,SPromote.Transfer.execute,
    SPromote.Placement.copy,SPromote.Placement.write,SPromote.WordView.view,Fin.instOfNat,Fin.ofNat,Nat.reduceMod] at h6 h10 h11 hLR
  exact ⟨h6,h10,h11,hLR⟩

theorem prologue_fields (s : Arm64.State) (nowrap : (s.x 6).toNat+25904 ≤ 2^64) :
    (Lower.execList (helperPrologue.map Copy.instruction) s).x 6 = s.x 6 ∧
    (Lower.execList (helperPrologue.map Copy.instruction) s).x 10 = s.mem.readLE (s.x 6+(8392#64)) 8 ∧
    (Lower.execList (helperPrologue.map Copy.instruction) s).x 11 = s.mem.readLE (s.x 6+(8384#64)) 8 ∧
    (Lower.execList (helperPrologue.map Copy.instruction) s).mem.readLE (s.x 6+(8960#64)) 8 = s.x 30 :=
  prologue_fields_aux s _ (execute_view (s.x 6) 3238 s helperPrologue rfl nowrap (by decide +kernel))

theorem prologue_in_target : helperPrologue.map Copy.instruction = slice 0 4 := by decide +kernel

#print axioms prologue_fields
end SDscan.Split.HelperIdent
