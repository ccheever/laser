import Validator.Lower.FragmentV1.Simulation.Contracts

/-!
[inferred] Non-linking control words change only PC. Their paths are located
in actual image intentions and preserve the full data relation, including
initialized bits, suspended callers and saved links.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — retain actual located words and safety when taking control edges.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

inductive PCOnly : Arm64.Instr → Prop where
  | branch (offset : Addr) : PCOnly (.branch false offset)
  | conditional (condition : BitVec 4) (offset : Addr) : PCOnly (.branchCond condition offset)
  | compare (width : Arm64.Width) (nonzero : Bool) (reg : Arm64.Reg) (offset : Addr) :
      PCOnly (.compareBranch width nonzero reg offset)

theorem pcOnly_exec {instruction : Arm64.Instr} (onlyPC : PCOnly instruction) (s : FragmentV1Machine.State) :
    Word.exec instruction s = withPC s (Arm64.exec instruction s.machine).pc := by
  cases onlyPC <;> simp [Word.exec, withPC, Arm64.exec, FragmentV1Machine.written, Arm64.Conformance.stores]

theorem dataRel_withPC {p : Program} {image : Image} {a : EntryInput} {ir : Config}
    {s : FragmentV1Machine.State} (related : DataRel p image a ir s) (pc : Addr) :
    DataRel p image a ir (withPC s pc) := by
  obtain ⟨oldPC, related⟩ := related
  exact ⟨oldPC, related⟩

theorem dataRel_relabel {p : Program} {image : Image} {a : EntryInput} {ir : Config}
    {s : FragmentV1Machine.State} (related : DataRel p image a ir s) (todo : List Task)
    (target : ControlContext.Current p image a {ir with todo} s) :
    StateRel p image a {ir with todo} s := by
  obtain ⟨pc, h⟩ := related
  exact {
    entryContract := h.entryContract
    rawEntry := h.rawEntry
    artifactEntry := h.artifactEntry
    placed := h.placed
    extent := h.extent
    snapshot := h.snapshot
    publicMemory := h.publicMemory
    publicInitialized := h.publicInitialized
    current := h.current
    callers := h.callers
    control := target.head p image a _ _
    completeControl := target
    suspendedControl := h.suspendedControl
    frameShape := h.frameShape
    cellShape := h.cellShape
    homeStorage := h.homeStorage
    activeDistinct := h.activeDistinct
    savedLinks := (savedLinks_withPC p image a s pc _ _).mp h.savedLinks
    savedHost := h.savedHost
    reserved := h.reserved
    constants := h.constants
    frameBase := h.frameBase
    stack := h.stack }

theorem control_instruction {p : Program} {image : Image} {a : EntryInput} {ir : Config}
    {s : FragmentV1Machine.State} (related : DataRel p image a ir s)
    {instruction : Arm64.Instr} (onlyPC : PCOnly instruction) (index : Nat)
    (member : image.intentions[index]? = some instruction)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 (4*index)) :
    Word.Segment image s (Word.exec instruction s) ∧
      DataRel p image a ir (Word.exec instruction s) := by
  obtain ⟨oldPC, state⟩ := related
  have snapshot : s.entry.input = a := state.snapshot.1
  have bound : index < image.intentions.length := List.getElem?_eq_some_iff.mp member |>.1
  constructor
  · refine ⟨[instruction], rfl, ?_, ?_⟩
    · exact ⟨⟨index, bound, member, by simpa only [snapshot] using pc⟩, trivial⟩
    · refine ⟨?_, trivial⟩
      cases onlyPC <;> simp [Lower.accesses]
  · rw [pcOnly_exec onlyPC]
    exact dataRel_withPC ⟨oldPC, state⟩ _

#print axioms control_instruction
#print axioms dataRel_relabel
end Validator.Lower.FragmentV1.Simulation.Statements
