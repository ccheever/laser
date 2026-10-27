import Layout.LiveRules
import Layout.PCRelation

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] recover the actual administrative jump path from an accepted inserted terminator.
namespace Layout
open Validator Arm64
open AddressUse
open Showcase.FragmentV1.FragmentV1Machine (Placed)

theorem inserted_continuation (c : Certificate) (old new : Array (BitVec 32)) (b : Block)
    (i : Instr) (edit : b.edit = .insertJump)
    (decoded : old[b.oldStart+b.words-1]?.bind decode = some i)
    (checked : block c old new b = true) :
    ∃ dst, c.relocate (4*(b.oldStart+b.words-1+1)) = some dst ∧
      jumpTo new (b.newStart+b.words-1+1) dst = true := by
  simp only [block,edit,decoded,Bool.and_eq_true] at checked
  cases relocated : c.relocate (4*(b.oldStart+b.words-1+1)) with
  | none => simp [relocated] at checked
  | some dst => exact ⟨dst,rfl,by simpa [relocated] using checked.2.2⟩

/-- s is the old fallthrough state and t the new state after executing its
paired instruction. The checked inserted B consumes exactly one further new
step, preserving all registers, memory, flags, ghosts and entry snapshot. -/
theorem checked_inserted_fallthrough (old new : Array (BitVec 32)) (c : Certificate)
    (layout : Layout.check old new c = true) (b : Block) (member : b ∈ c.blocks.toList)
    (i : Instr) (edit : b.edit = .insertJump)
    (decoded : old[b.oldStart+b.words-1]?.bind decode = some i)
    (s t : Paths.MState) (oldBase newBase : Addr)
    (oldPC : s.machine.pc = oldBase+BitVec.ofNat 64 (4*(b.oldStart+b.words-1+1)))
    (newPC : t.machine.pc = newBase+BitVec.ofNat 64 (4*(b.newStart+b.words-1+1)))
    (placed : Placed new.toList newBase t.machine.mem)
    (resume : Addr → Addr → Prop) (oldPool newPool : Addr)
    (memory : Mem → Mem → Prop) (e : Env)
    (related : Related resume oldPool newPool memory e s.machine t.machine) :
    ∃ dst,
      Showcase.FragmentV1.FragmentV1Machine.run 1 t =
        some {t with machine := {t.machine with pc := newBase+BitVec.ofNat 64 dst}} ∧
      PCRel c oldBase newBase s.machine.pc (newBase+BitVec.ofNat 64 dst) ∧
      Related resume oldPool newPool memory e s.machine {t.machine with pc := newBase+BitVec.ofNat 64 dst} := by
  have blockChecked : block c old new b = true := by
    simp only [Layout.check,Bool.and_eq_true] at layout
    exact Array.all_eq_true_iff_forall_mem.mp layout.2 b (by simpa using member)
  obtain ⟨dst,mapped,jump⟩ := inserted_continuation c old new b i edit decoded blockChecked
  have ran := trampoline_step new newBase (b.newStart+b.words-1+1) dst jump t placed newPC
  refine ⟨dst,ran,⟨_,_,mapped,oldPC,rfl⟩,?_⟩
  simpa only using related.pc s.machine.pc (newBase+BitVec.ofNat 64 dst)

end Layout
