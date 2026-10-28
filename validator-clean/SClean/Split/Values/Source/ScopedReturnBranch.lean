/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedReturnBranch.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedControl
import S4Homes.Recipe.QRet.ReturnBranch

/-!
[inferred] Strengthen nested return preparation with scoped expression and
private result-store paths while retaining the existing ReturnReady relation.
-- @ref LLP 0002.003#118-s4-the-route — preserve public scope through explicit and implicit return preparation.
-/
namespace SClean.Split.Values.Source.ScopedReturn
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open S4Homes S4Homes.Recipe S4Homes.Recipe.QRet S4Homes.Recipe.QRet.ReturnProof
open Validator.Lower.FragmentV1.Recipe
open Simulation.Frames
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

open FragmentV1Alloc S4Homes.Recipe.QRet.RowSyntax
open Validator.Lower.FragmentV1.Encode (Item Label)
theorem encoded_return_branch (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (_static : S4Homes.Recipe.QRet.Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : S4Homes.Recipe.QRet.DataRel p image a ir s) (code all : Labels) (start finish targetByte : Nat) (target : Label)
    (slice : ActionSliceAt image code all (emit (.branch false target)) start finish)
    (found : code[target]? = some targetByte)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ t, PublicSegments.Segment image scopeFrame codeBase s t ∧ S4Homes.Recipe.QRet.DataRel p image a ir t ∧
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
  obtain ⟨segment, finalData⟩ := ScopedControl.instruction data (.branch _) (start/4) member
    (by simpa only [show 4*(start/4) = start by omega] using pc) scopeFrame codeBase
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
end SClean.Split.Values.Source.ScopedReturn
