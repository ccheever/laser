import SDscan.Split.Quote.SourceLocal
import SDscan.Split.Quote.ReadOnly

/-! [inferred] A real nonexhausted source quote entry must execute its
descriptor load. Its read permission is extracted from that same actual
source future, then can be transported using equal regions and ghosts.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive setup-read permission from the actual scalar predecessor.
-/
namespace SDscan.Split.Quote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def scalarGuard : List Arm64.Instr := scalarPath [3669,3670]

theorem one_descriptor (state : FragmentV1Machine.State) (safe : Word.Safe one state) :
    FragmentV1Machine.AccessAllowed state ⟨true,state.machine.x 6+0x47c8,8⟩ := by
  have split : one = scalarGuard++scalarPath [3671,3672,3673,3674,3675,3676] := rfl
  rw [split,Word.safe_append] at safe
  have permission := safe.2.1 ⟨true,state.machine.x 6+0x47c8,8⟩ (by
    change ⟨true,state.machine.x 6+0x47c8,8⟩ ∈ Lower.accesses (scalar 3671) (Word.execute scalarGuard state).machine
    simp [scalarGuard,scalarPath,scalar,regions,Lower.accesses,Word.execute,Word.exec,Arm64.address,
      Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.execAdd,Arm64.operand,Arm64.Width.bits,Arm64.Size.bytes])
  exact (allowed_readOnly scalarGuard (by
    have check : scalarGuard.all readOnly = true := by decide +kernel
    exact List.all_eq_true.mp check) state _).mp permission

theorem source_descriptor (run : Run 2) (state : FragmentV1Machine.State) (future : Future run state)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*3669))
    (inside : state.machine.x 11 < state.machine.x 9) :
    FragmentV1Machine.AccessAllowed state ⟨true,state.machine.x 6+0x47c8,8⟩ := by
  have candidate := source_one_located state pc inside
  have safe := (safe_source_candidate run state (future.entry run state) one future.code candidate
    future.located future.safe future.returned).1
  exact one_descriptor state safe

#print axioms source_descriptor
end SDscan.Split.Quote
