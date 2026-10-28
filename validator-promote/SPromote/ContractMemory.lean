import SPromote.ShiftedBoundary
import Validator.Showcase.LexerCore.Rules.Immutable

/-!
[inferred] Machine-entry byte agreement preserves the caller input contract
when it is restated over the actual initial machine memory.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — reuse the proved immutable input-contract transport.
-/
namespace SPromote.ContractMemory
open Validator Showcase.FragmentV1 Lower.FragmentV1

theorem machine (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (entry : MachineEntry lexerS3 promotedImage.machine.mem promotedImage.machine.initialized promotedImage.machine.reg a memory target) :
    InputContract lexerS3 a target.machine.mem := by
  apply Hoare.CoreRules.input_contract_preserved contract (by decide +kernel)
  intro region member _ address inside
  exact entry.1 region member address inside

#print axioms machine
end SPromote.ContractMemory
