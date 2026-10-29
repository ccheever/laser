import SShape.Split.Memory.Machine

-- @ref LLP 0002.003#34-producers — unchanged scalar instructions frame all memory and preserve interpreted live inputs.
namespace SShape.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def DataStep (run : Run) (i : Nat) (source target : FragmentV1Machine.State) (left right : Instr) : Prop :=
  Bytes.Related run.a (Word.exec left source) (Word.exec right target) ∧
  Links.Related run (Word.exec left source) (Word.exec right target) ∧
  After i (Arm64.exec left source.machine) (Arm64.exec right target.machine)

theorem pure_form (i : Nat) (bound : i < 4419) (outside : Demand.interior i = false) (normal : Demand.special i = false)
    (eligible : SPromote.PureSound.supported (Certificate.source i) = true) :
    STune.Split.Memory.Metadata.scalar (Certificate.source i) = true := by
  have form := (Demand.ordinary i bound outside normal).1
  cases word : Certificate.source i <;> simp only [word,SPromote.PureSound.supported] at eligible
  all_goals first | contradiction | (simpa only [word,Demand.sourceForm,STune.Split.Memory.Metadata.targetForm] using form)

theorem pure_relocated (i : Nat) (eligible : SPromote.PureSound.supported (Certificate.source i) = true) :
    Checker.relocated i = Certificate.source i := by
  cases word : Certificate.source i <;> simp only [word,SPromote.PureSound.supported] at eligible
  all_goals first | contradiction | (simp only [Checker.relocated,word])

theorem scalar_data (run : Run) (i : Nat) (bound : i < 4419)
    (outside : Demand.interior i = false) (normal : Demand.special i = false)
    (source target : FragmentV1Machine.State) (pair : Machine run i source target)
    (eligible : SPromote.PureSound.supported (Certificate.source i) = true) :
    DataStep run i source target (Certificate.source i) (Checker.relocated i) := by
  rw [pure_relocated i eligible]
  have form := pure_form i bound outside normal eligible
  have emptyLeft := STune.Split.Memory.ScalarStep.empty _ source.machine eligible
  have emptyRight := STune.Split.Memory.ScalarStep.empty _ target.machine eligible
  exact ⟨SPromote.MemoryFrame.pair_frame _ source target _ _ pair.bytes
      (SPromote.MemoryFrame.no_stores _ _ source emptyLeft) (SPromote.MemoryFrame.no_stores _ _ target emptyRight),
    Links.no_stores run source target _ _ pair.links
      (STune.Split.Memory.ScalarStep.link_frame _ source.machine form)
      (STune.Split.Memory.ScalarStep.link_frame _ target.machine form) emptyLeft emptyRight,
    pure_after i bound outside normal eligible source.machine target.machine pair.shared pair.stack⟩

end SShape.Split.Memory
