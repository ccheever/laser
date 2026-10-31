import SDscan.Split.InlineIdent.Replay.ReadDomain
import SDscan.Split.InlineIdent.Scalar.Initial

/-! [inferred] The descriptor home is initialized because the actual source reads it.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — recover load permission from this reached prefix, not merely from a value fact.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def scalarDescriptorGuard : List Instr := sourceCode.toList.take 2

theorem scalar_descriptor_read_parts : scalarReadCode = scalarDescriptorGuard ++
    .memory true .x 1 6 (.offset 0x47c8) :: (sourceCode.toList.drop 3).take 14 := by decide +kernel

theorem scalar_descriptor_guard_base (s : FragmentV1Machine.State) :
    (Word.execute scalarDescriptorGuard s).machine.x 6 = s.machine.x 6 := by
  exact scalar_frame_execute [] scalarDescriptorGuard (by decide +kernel) s 6 (by simp)

theorem scalar_descriptor_guard_frame (s : FragmentV1Machine.State) :
    ∀ address, (Word.execute scalarDescriptorGuard s).machine.mem address = s.machine.mem address ∧
      (Word.execute scalarDescriptorGuard s).initialized address = s.initialized address :=
  SShape.Split.Control.nonStoring_frame _ s (by decide +kernel)

theorem scalar_descriptor_read_allowed (old : SShape.Run) (head tail : List Instr) (instruction : Instr)
    (split : old.shaped = head++instruction::tail)
    (pc : (Word.execute head old.target).machine.pc = old.a.imageBase+13440)
    (active : (Word.execute head old.target).machine.x 5 < (Word.execute head old.target).machine.x 7) :
    AccessAllowed (Word.execute head old.target)
      ⟨true,(Word.execute head old.target).machine.x 6+0x47c8,8⟩ := by
  let s := Word.execute head old.target
  have followed := scalar_follow_inline scalarReadIndices old.a.imageBase s.machine (by decide +kernel)
    (scalar_read_follows old.a.imageBase s.machine pc active)
  obtain ⟨_,_,safe⟩ := scalar_actual_segment old head (instruction::tail) split scalarReadIndices (by decide +kernel) followed
  rw [scalar_read_source_pin,scalar_descriptor_read_parts,Word.safe_append] at safe
  have base := scalar_descriptor_guard_base s
  have readMember : (⟨true,s.machine.x 6+0x47c8,8⟩ : Lower.Access) ∈
      Lower.accesses (.memory true .x 1 6 (.offset 0x47c8)) (Word.execute scalarDescriptorGuard s).machine := by
    simp only [Lower.accesses,Arm64.address,Arm64.Size.bytes,show (Word.execute scalarDescriptorGuard s).machine.readX (6 : Reg) true =
      (Word.execute scalarDescriptorGuard s).machine.x 6 from rfl,base,List.mem_singleton]
  have allowed := safe.2.1 _ readMember
  exact replay_access_transfer (Word.execute scalarDescriptorGuard s) s _
    (by rw [Word.execute_entry])
    (fun _ byte _ => (scalar_descriptor_guard_frame s _).2) allowed

#print axioms scalar_descriptor_read_allowed
end SDscan.Split.InlineIdent
