import SClean.Split.Memory.FreshRead
import SPromote.PureSound
import SPromote.ScalarFrame

/-!
[inferred] Replaying the same source instruction at another code placement
requires ordinary data equality, while LR and the short pool-address corridor
retain their separate meanings. The ignored set is explicit at both ends.
-- @ref LLP 0002.003#34-producers — reuse actual ISA congruence when deriving source-read provenance.
-/
namespace SClean.Split.Memory.Replay
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

structure Registers (ignored : Nat → Prop) (source target : Arm64.State) : Prop where
  data : ∀ r : Fin 31, ¬ignored r.val → source.x r = target.x r
  flags : source.flags = target.flags
  stack : source.sp = target.sp

theorem pure_registers (instruction : Arm64.Instr) (summary : SPromote.Static.Effects)
    (source target : Arm64.State) (before after : Nat → Prop)
    (related : Registers before source target)
    (supported : SPromote.PureSound.supported instruction = true)
    (effects : SPromote.Static.effects instruction = some summary)
    (reserved : ReservedInstruction instruction)
    (uses : ∀ r ∈ summary.uses, r < 31 → ¬before r)
    (carry : ∀ r : Fin 31, ¬after r.val → r.val ∉ summary.definitions → ¬before r.val) :
    Registers after (Arm64.exec instruction source) (Arm64.exec instruction target) := by
  have inputs : SPromote.PureSound.EqualInputs summary.uses source target :=
    ⟨fun r member => related.data r (uses r.val member r.isLt),fun _ => related.flags⟩
  have noWriteback : SPromote.SummarySound.NoWriteback instruction := by
    cases instruction <;> simp_all only [SPromote.PureSound.supported,
      SPromote.SummarySound.NoWriteback,Bool.false_eq_true]
  refine ⟨?_,?_,(reserved source).1.trans (related.stack.trans (reserved target).1.symm)⟩
  · intro r tracked
    by_cases written : r.val ∈ summary.definitions
    · exact SPromote.PureSound.output_congr instruction summary effects supported
        source target inputs related.stack r written
    · exact (SPromote.SummarySound.register_frame instruction summary effects noWriteback source r written).trans
        ((related.data r (carry r tracked written)).trans
          (SPromote.SummarySound.register_frame instruction summary effects noWriteback target r written).symm)
  · by_cases written : 32 ∈ summary.definitions
    · exact SPromote.PureSound.flags_congr instruction summary effects supported
        source target inputs related.stack written
    · exact (SPromote.ScalarFrame.flags_frame instruction summary effects supported source written).trans
        (related.flags.trans (SPromote.ScalarFrame.flags_frame instruction summary effects supported target written).symm)

#print axioms pure_registers
end SClean.Split.Memory.Replay
