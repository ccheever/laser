import SDscan.Split.InlineIdent.Origins.ShapeWitness

/-! [inferred] Indirect stores in the closed shape execution retain their origin.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — frame omitted private scalar homes through the actual predecessor.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem shaped_store_class (run : SShape.Run) (head tail : List Instr)
    (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (ordinary : rt.toNat ≠ 30) (nonframe : rn.toNat ≠ 6)
    (split : run.shaped = head++.memory false size rt rn mode::tail) :
    FrameClass run.a.frames (Arm64.address (Word.execute head run.target).machine rn mode).1 size.bytes := by
  obtain ⟨witness⟩ := shaped_store_witness run head tail size rt rn mode split
  have history : SShape.Split.Control.History run (.memory false size rt rn mode::witness.rest) witness.source := by
    simpa only [witness.actual] using witness.history
  have scope := tuned_history_store_class run witness.rest witness.source size rt rn mode history ordinary nonframe
  have addresses := SShape.Split.Control.memory_address_equal run witness.index witness.source
    (Word.execute head run.target) witness.heap witness.normal witness.ordinary false size rt rn mode witness.actual
  rw [←addresses]
  exact scope

#print axioms shaped_store_class
end SDscan.Split.InlineIdent
