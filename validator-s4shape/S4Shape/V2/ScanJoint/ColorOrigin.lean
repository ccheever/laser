import S4Shape.V2.ScanJoint.ColorScalars

-- @ref LLP 0002.003#118-s4-the-route — enter the color phase from the governing scan checkpoint without inventing header flags at an internal cursor.
namespace S4Shape.V2.ScanJoint.Quoted.Color
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open ScanProgress (Sync)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem Facts.of_sync (h : Sync o f v current pos) : Facts o f v pos o.finish := by
  refine ⟨⟨h.frozenInv.1,h.frozenLive,?_⟩,
    ⟨h.variantLive.shape,h.variantLive.distinct,⟨h.contract,h.variant_source,h.source_initialized⟩,h.header_inputs⟩,
    h.variantLive,h.byte_eq⟩
  intro nv member
  simp only [ScanSplit.Quoted.colorEnv,List.mem_cons,List.mem_nil_iff,or_false] at member
  rcases member with rfl | rfl
  · exact Identifier.frozen_state_inputs h _ (by simp)
  · exact h.endRead _ (by simp)

theorem held_after (held : Inputs f (Identifier.carry byte begin finish bad))
    (frame : t.frame = f.frame) (read : ReadEffect keep f.frame f.state t.state) :
    Inputs t (Identifier.carry byte begin finish bad) := by
  apply ScanSplit.Quoted.inputs_of_read held frame read
  intro nv member
  simp only [Identifier.carry,List.mem_cons,List.mem_nil_iff,or_false] at member
  rcases member with rfl | rfl | rfl | rfl <;> simp [keep,ScanSplit.Quoted.quoteKeep,Scan.scanReadonly]

#print axioms Facts.of_sync
#print axioms held_after
end S4Shape.V2.ScanJoint.Quoted.Color
