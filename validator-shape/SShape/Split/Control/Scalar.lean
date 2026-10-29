import SShape.Split.Control.Data
import STune.Split.Control.ScalarOps

/-! [inferred] Unchanged scalar instructions need only their actual read
locations. Dead macro scratch values are deliberately unconstrained.
-- @ref LLP 0002.003#34-producers — lift typed live-demand checks to the actual ISA.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SPromote.Static
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

abbrev Agree := SPromote.PureSound.EqualInputs

theorem agree_weaken (before after : List Nat) (source target : Arm64.State)
    (same : Agree before source target) (included : ∀ q ∈ after, q ∈ before) : Agree after source target :=
  ⟨fun q member => same.1 q (included q.val member),fun member => same.2 (included 32 member)⟩

theorem pure_agree (instruction : Instr) (summary : Effects)
    (effect : effects instruction = some summary) (supported : SPromote.PureSound.supported instruction = true)
    (before after : List Nat) (source target : Arm64.State) (same : Agree before source target)
    (stack : source.sp = target.sp) (inputs : ∀ q ∈ summary.uses, q ∈ before)
    (carried : ∀ q ∈ after, q ∉ summary.definitions → q ∈ before) :
    Agree after (Arm64.exec instruction source) (Arm64.exec instruction target) := by
  have operands := agree_weaken before summary.uses source target same inputs
  constructor
  · intro q member
    by_cases written : q.val ∈ summary.definitions
    · exact SPromote.PureSound.output_congr instruction summary effect supported source target operands stack q written
    · have noWriteback := STune.Split.Control.scalar_no_writeback instruction supported
      rw [SPromote.SummarySound.register_frame instruction summary effect noWriteback source q written,
        SPromote.SummarySound.register_frame instruction summary effect noWriteback target q written]
      exact same.1 q (carried q.val member written)
  · intro member
    by_cases written : 32 ∈ summary.definitions
    · exact SPromote.PureSound.flags_congr instruction summary effect supported source target operands stack written
    · rw [SPromote.ScalarFrame.flags_frame instruction summary effect supported source written,
        SPromote.ScalarFrame.flags_frame instruction summary effect supported target written]
      exact same.2 (carried 32 member written)

end SShape.Split.Control
