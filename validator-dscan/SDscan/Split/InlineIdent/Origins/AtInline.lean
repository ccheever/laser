import SDscan.Split.InlineIdent.Origins.Prefix

/-! [inferred] The ordinary-token inline entry has its real descriptor and cursor bounds.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — obtain every incoming word fact from the actual original prefix.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem origin_inline_prefix (old : SShape.Run) (head tail : List Instr) (instruction : Instr)
    (split : old.shaped = head++instruction::tail)
    (pc : (Word.execute head old.target).machine.pc = old.a.imageBase+13440) :
    InlineContext old.a (Word.execute head old.target) := by
  obtain ⟨number,facts,bound,atNode,holds,position,_context⟩ := origin_actual_prefix old head tail instruction split
  have node := origin_node_facts number bound facts atNode
  have encoded : BitVec.ofNat 64 (4*(originRow number).index) = (13440 : Addr) := by bv_omega
  have numeric := congrArg BitVec.toNat encoded
  simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show 4*(originRow number).index < 2^64 by have := node.indexBound; omega)] at numeric
  have index : (originRow number).index = 3360 := by change _ = 13440 at numeric; omega
  have ready := origin_incoming_checked number bound
  simp only [originIncomingCheck,index,↓reduceIte,atNode] at ready
  exact origin_inline_context old.a (old.target.machine.x 30) facts _ holds
    (origin_prefix_base old head (instruction::tail) split) ready

#print axioms origin_inline_prefix
end SDscan.Split.InlineIdent
