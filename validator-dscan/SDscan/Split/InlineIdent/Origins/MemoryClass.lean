import SDscan.Split.InlineIdent.Origins.ShapeMemory
import SDscan.Split.InlineIdent.Origins.TunedMemory

/-! [inferred] Ordinary shaped memory accesses retain their original frame classification.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — recover actual load provenance rather than infer it from safety.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem shaped_memory_class (run : SShape.Run) (head tail : List Instr)
    (load : Bool) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (ordinary : rt.toNat ≠ 30) (nonframe : rn.toNat ≠ 6)
    (notNewline : Instr.memory load size rt rn mode ≠ .memory true .b 0 1 (.reg 13 .uxtx 0))
    (split : run.shaped = head++.memory load size rt rn mode::tail) :
    FrameClass run.a.frames (Arm64.address (Word.execute head run.target).machine rn mode).1 size.bytes := by
  obtain ⟨witness⟩ := shaped_memory_witness run head tail load size rt rn mode nonframe notNewline split
  have history : SShape.Split.Control.History run (.memory load size rt rn mode::witness.rest) witness.source := by
    simpa only [witness.actual] using witness.history
  have scope := tuned_history_memory_class run witness.rest witness.source load size rt rn mode history ordinary nonframe
  have addresses := SShape.Split.Control.memory_address_equal run witness.index witness.source
    (Word.execute head run.target) witness.heap witness.normal witness.ordinary load size rt rn mode witness.actual
  rw [←addresses]
  exact scope

#print axioms shaped_memory_class
end SDscan.Split.InlineIdent
