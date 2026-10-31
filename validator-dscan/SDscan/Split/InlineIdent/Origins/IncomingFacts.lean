import SDscan.Split.InlineIdent.Origins.Checked
import SDscan.Split.InlineIdent.Origins.Entails

/-! [inferred] Interpret the checked scan-entry requirements as concrete word facts.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — keep prefix interpretation distinct from the finite certificate.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

structure InlineContext (a : EntryInput) (s : FragmentV1Machine.State) : Prop where
  cursorBound : (s.machine.x 5).toNat ≤ a.n+1
  limitBound : (s.machine.x 7).toNat ≤ a.n+1
  source : s.machine.mem.readLE (s.machine.x 6+0x47c8) 8 = a.source
  length : s.machine.mem.readLE (s.machine.x 6+0x47d0) 8 = BitVec.ofNat 64 (a.n+64)

theorem origin_inline_context (a : EntryInput) (host : Addr) (facts : OriginState) (s : FragmentV1Machine.State)
    (holds : facts.Holds a host s) (base : s.machine.x 6 = a.frames)
    (ready : originInlineReady facts = true) : InlineContext a s := by
  simp only [originInlineReady,Bool.and_eq_true] at ready
  obtain ⟨⟨⟨cursor,limit⟩,source⟩,length⟩ := ready
  have core : OriginRegistersHold a host facts s.machine := ⟨holds.1,holds.2.1⟩
  have cursorHolds := origin_entails_sound a host (s.machine.readX 5) _ _ cursor (origin_gp_holds a host facts s.machine core 5)
  have limitHolds := origin_entails_sound a host (s.machine.readX 7) _ _ limit (origin_gp_holds a host facts s.machine core 7)
  have sourceHolds := origin_entails_sound a host _ _ _ source (origin_home_holds a host facts s holds 0x47c8)
  have lengthHolds := origin_entails_sound a host _ _ _ length (origin_home_holds a host facts s holds 0x47d0)
  refine ⟨?_,?_,?_,?_⟩
  · have bound := cursorHolds.2.2.2 1 rfl
    change ((s.machine.x 5).toNat : Int) ≤ (a.n : Int)+1 at bound
    omega
  · have bound := limitHolds.2.2.2 1 rfl
    change ((s.machine.x 7).toNat : Int) ≤ (a.n : Int)+1 at bound
    omega
  · rw [base]
    exact sourceHolds.1 .source rfl
  · rw [base]
    exact lengthHolds.1 .length rfl

#print axioms origin_inline_context
end SDscan.Split.InlineIdent
