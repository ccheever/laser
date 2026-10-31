import SDscan.Split.HelperIdent.AtTargetResources
import SDscan.Split.HelperIdent.ContextPairStep
import SDscan.Split.HelperIdent.MemoryViews

/-! [inferred] Physical BL sets only LR and PC and leaves every byte and
ghost unchanged. Checked source call edges determine the exact callee entry.
-- @ref LLP 0002.003#34-producers — use actual call words rather than whole-call clobber summaries.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem call_exec (s : Arm64.State) (off : Addr) : Arm64.exec (.branch true off) s =
    {s.writeX 30 (s.pc+(4#64)) with pc := s.pc+off} := rfl

theorem call_register (s : Arm64.State) (off : Addr) (q : Fin 31) (different : q.val ≠ 30) :
    (Arm64.exec (.branch true off) s).x q = s.x q := by
  simp [call_exec,State.writeX,different]

theorem call_lr (s : Arm64.State) (off : Addr) : (Arm64.exec (.branch true off) s).x 30 = s.pc+(4#64) := by
  simp [call_exec,State.writeX,show (30 : Fin 31).val = 30 from rfl]

theorem call_frame (s : FragmentV1Machine.State) (off : Addr) :
    ∀ address, (Word.exec (.branch true off) s).machine.mem address = s.machine.mem address ∧
      (Word.exec (.branch true off) s).initialized address = s.initialized address :=
  fun address => SPromote.MemoryFrame.no_stores (fun _ => True) (.branch true off) s rfl address trivial

theorem call_memory_pair (a : EntryInput) (source target : FragmentV1Machine.State) (off : Addr)
    (memory : SPromote.MemoryFrame.EqualOn (Contextual.Common a) source target) :
    SPromote.MemoryFrame.EqualOn (Contextual.Common a) (Word.exec (.branch true off) source) (Word.exec (.branch true off) target) :=
  SPromote.MemoryFrame.pair_frame _ source target _ _ memory
    (fun address _ => call_frame source off address) (fun address _ => call_frame target off address)

theorem call_cell_pair (a : EntryInput) (offset : Nat) (source target : FragmentV1Machine.State) (off : Addr)
    (cell : Contextual.CellPair a offset source target) :
    Contextual.CellPair a offset (Word.exec (.branch true off) source) (Word.exec (.branch true off) target) :=
  Contextual.cell_pair_frame a offset source target _ _ cell (fun byte _ => call_frame source off _) (fun byte _ => call_frame target off _)

theorem call_homes (env : Typing.Environment) (s : FragmentV1Machine.State) (off : Addr) (homes : Typing.Homes env s) :
    Typing.Homes env (Word.exec (.branch true off) s) :=
  Typing.homes_unchanged env s _ homes (fun _ _ _ _ => call_frame s off _)

theorem call_offset (run : Run 0) (index : Nat) (s : FragmentV1Machine.State)
    (typed : Typing.At (Typing.environment run) index s) (off : Addr)
    (instruction : Typing.instruction index = .branch true off) :
    BitVec.ofNat 64 (4*index)+off = BitVec.ofNat 64 (4*Typing.branchPoint index off) := by
  have checked := (Typing.row_checked index typed.bound typed.reached).2.2.2.2.2.1
  rw [instruction] at checked
  simp only [Typing.controlCheck,Bool.and_eq_true,decide_eq_true_eq] at checked
  exact checked.2

theorem call_to (base : Addr) (index point : Nat) (off : Addr)
    (offset : BitVec.ofNat 64 (4*index)+off = BitVec.ofNat 64 (4*point)) (s : Arm64.State)
    (pc : s.pc = base+BitVec.ofNat 64 (4*index)) :
    (Arm64.exec (.branch true off) s).pc = base+BitVec.ofNat 64 (4*point) := by
  change s.pc+off = _
  rw [pc,BitVec.add_assoc,offset]

#print axioms call_offset
end SDscan.Split.HelperIdent
