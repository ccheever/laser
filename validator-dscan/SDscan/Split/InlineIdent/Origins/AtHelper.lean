import SDscan.Split.InlineIdent.Origins.AtInline

/-! [inferred] The unchanged identifier helper has its real padded descriptor and limit.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — recover helper facts locally without importing another row lane.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

structure HelperContext (a : EntryInput) (s : FragmentV1Machine.State) : Prop where
  limitBound : (s.machine.x 10).toNat ≤ a.n+1
  source : s.machine.mem.readLE (s.machine.x 6+0x20e8) 8 = a.source
  length : s.machine.mem.readLE (s.machine.x 6+0x20f0) 8 = BitVec.ofNat 64 (a.n+64)

theorem origin_helper_context (a : EntryInput) (host : Addr) (facts : OriginState) (s : FragmentV1Machine.State)
    (holds : facts.Holds a host s) (base : s.machine.x 6 = a.frames)
    (ready : originHelperReady facts = true) : HelperContext a s := by
  simp only [originHelperReady,Bool.and_eq_true] at ready
  obtain ⟨⟨limit,source⟩,length⟩ := ready
  have core : OriginRegistersHold a host facts s.machine := ⟨holds.1,holds.2.1⟩
  have limitHolds := origin_entails_sound a host (s.machine.readX 10) _ _ limit (origin_gp_holds a host facts s.machine core 10)
  have sourceHolds := origin_entails_sound a host _ _ _ source (origin_home_holds a host facts s holds 0x20e8)
  have lengthHolds := origin_entails_sound a host _ _ _ length (origin_home_holds a host facts s holds 0x20f0)
  refine ⟨?_,?_,?_⟩
  · have bound := limitHolds.2.2.2 1 rfl
    change ((s.machine.x 10).toNat : Int) ≤ (a.n : Int)+1 at bound
    omega
  · rw [base]; exact sourceHolds.1 .source rfl
  · rw [base]; exact lengthHolds.1 .length rfl

theorem origin_helper_prefix (old : SShape.Run) (head tail : List Instr) (instruction : Instr)
    (split : old.shaped = head++instruction::tail)
    (pc : (Word.execute head old.target).machine.pc = old.a.imageBase+7328) :
    HelperContext old.a (Word.execute head old.target) := by
  obtain ⟨number,facts,bound,atNode,holds,position,_context⟩ := origin_actual_prefix old head tail instruction split
  have node := origin_node_facts number bound facts atNode
  have encoded : BitVec.ofNat 64 (4*(originRow number).index) = (7328 : Addr) := by bv_omega
  have numeric := congrArg BitVec.toNat encoded
  simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show 4*(originRow number).index < 2^64 by have := node.indexBound; omega)] at numeric
  have index : (originRow number).index = 1832 := by change _ = 7328 at numeric; omega
  have ready := origin_incoming_checked number bound
  simp only [originIncomingCheck,index,↓reduceIte,atNode] at ready
  exact origin_helper_context old.a (old.target.machine.x 30) facts _ holds
    (origin_prefix_base old head (instruction::tail) split) ready

#print axioms origin_helper_prefix
end SDscan.Split.InlineIdent
