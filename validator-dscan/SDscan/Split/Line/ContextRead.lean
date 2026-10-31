import SDscan.Split.Line.ContextHeap
import SDscan.Split.Line.ContextForms

/-! [inferred] The only byte-equality input for an unchanged load is an
actual source address footprint. Safety alone does not supply that footprint.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — keep source read provenance explicit.
-/
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def ReadDomain (run : Run 3) (instruction : Instr) (source : Arm64.State) : Prop :=
  ∀ size rt rn mode, instruction = .memory true size rt rn mode →
    ∀ byte, byte < size.bytes → SharedByte run ((Arm64.address source rn mode).1+BitVec.ofNat 64 byte)

theorem context_read (run : Run 3) (instruction : Instr) (keys : List Nat)
    (source target : FragmentV1Machine.State) (heap : Heap run source target)
    (same : Agree keys source.machine target.machine)
    (inputs : ∀ key ∈ (effects instruction).1, key ∈ keys)
    (domain : ReadDomain run instruction source.machine) :
    ∀ size rt rn mode, instruction = .memory true size rt rn mode →
      source.machine.mem.readLE (Arm64.address source.machine rn mode).1 size.bytes =
      target.machine.mem.readLE (Arm64.address target.machine rn mode).1 size.bytes := by
  intro size rt rn mode actual
  have address := memory_addresses keys source.machine target.machine same heap.stack true size rt rn mode
    (by simpa only [actual] using inputs)
  rw [←address]
  apply read_equal
  intro byte bound
  exact heap.bytes _ (domain size rt rn mode actual byte bound)

theorem context_live_agree (run : Run 3) (index next : Nat) (bound : index < 4423)
    (instruction : Instr) (actual : codeAt index = some instruction)
    (edge : next ∈ successors demandData.calls index instruction)
    (form : ContextForm instruction) (source target : FragmentV1Machine.State)
    (heap : Heap run source target) (same : Agree (live index) source.machine target.machine)
    (pc : source.machine.pc = target.machine.pc) (domain : ReadDomain run instruction source.machine) :
    Agree (live next) (Word.exec instruction source).machine (Word.exec instruction target).machine := by
  have inputs := demand_inputs index bound instruction actual
  exact context_agree instruction form (live index) (live next) source.machine target.machine same pc heap.stack
    inputs (demand_carried index next bound instruction actual edge)
    (context_read run instruction (live index) source target heap same inputs domain)

#print axioms context_live_agree
end SDscan.Split.Line
