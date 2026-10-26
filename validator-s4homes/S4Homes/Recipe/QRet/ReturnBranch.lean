import S4Homes.Recipe.QRet.ReturnMetadata
import Validator.Lower.FragmentV1.Simulation.Expressions.ControlPost

/-!
[observed] Reuse S3's branch resolver and S4's PC-only instruction transport.
All result bytes and suspended-register initialization remain unchanged.
-- @ref LLP 0002.003#118-s4-the-route — branch to the actual configured nested egress.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.ReturnProof
open Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
open Showcase.FragmentV1 FragmentV1Alloc _root_.Validator.Lower.FragmentV1.Recipe RowSyntax
open Encode (Item Label)
set_option backward.isDefEq.respectTransparency false

theorem encoded_return_branch (p : Program) (candidate : AllocationCandidate) (image : Image)
    (_static : QRet.Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : QRet.DataRel p image a ir s) (code all : Labels) (start finish targetByte : Nat) (target : Label)
    (slice : ActionSliceAt image code all (emit (.branch false target)) start finish)
    (found : code[target]? = some targetByte)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ t, Word.Segment image s t ∧ QRet.DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 targetByte ∧
      t.machine.mem = s.machine.mem ∧ t.initialized = s.initialized := by
  let offset := BitVec.ofInt 64 (Int.ofNat targetByte - Int.ofNat start)
  let instruction := Arm64.Instr.branch false offset
  have resolve : resolveItem code all start (.branch false target) = .ok (some instruction) := by
    simp [resolveItem, relativeLabel, labelOffset, requireSome, found, instruction, offset,
      bind, Except.bind, pure, Except.pure]
  obtain ⟨_, aligned, _, instructions⟩ :=
    ActionSliceAt.emit_instruction image code all _ instruction start finish resolve slice
  have member : image.intentions[start/4]? = some instruction := by
    have first := congrArg (fun xs : List Arm64.Instr => xs[0]?) instructions
    simpa only [List.getElem?_take, List.getElem?_drop, Nat.zero_lt_one, ite_true,
      Nat.add_zero, List.getElem?_cons_zero] using first
  obtain ⟨segment, finalData⟩ := QRet.control_instruction data (.branch _) (start/4) member
    (by simpa only [show 4*(start/4) = start by omega] using pc)
  refine ⟨Word.exec instruction s, segment, finalData, ?_, rfl, ?_⟩
  · change s.machine.pc + offset = a.imageBase + BitVec.ofNat 64 targetByte
    rw [pc]
    exact Simulation.Expressions.jump_address a.imageBase start targetByte
  · change (Word.execute [instruction] s).initialized = s.initialized
    apply Simulation.Expressions.execute_initialized_of_noStores
    intro i hi state
    have same := List.mem_singleton.mp hi
    subst i
    rfl

#print axioms encoded_return_branch
end Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.ReturnProof
