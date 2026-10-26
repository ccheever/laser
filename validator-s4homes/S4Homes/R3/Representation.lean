import S4Homes.Relation
import Validator.Lower.FragmentV1.Simulation.Frames.ReadOnly
import Validator.Lower.FragmentV1.Simulation.Statements.ControlExecution

/-!
[inferred] S3 and S4 have the same live-value representation. The exact
missing premise is named, rather than silently reconstructed for undefined
homes. PC-only control and read-only frame transport do not need it.
-- @ref LLP 0002.003#118-s4-the-route — transport the live relation without initializing undefined homes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3
open Showcase.FragmentV1

/-- Precisely the S3 field removed from S4; this is not an S4 invariant. -/
def Backed (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) : Prop :=
  ∀ frame ∈ ir.frame :: ir.callers.map (·.frame),
    ∀ layout ∈ image.allocation.frames, layout.function = frame.function → HomeStorage a layout s

theorem to_s3 {p : Program} {image : Image} {a : EntryInput} {ir : Config}
    {s : FragmentV1Machine.State} (h : S4Homes.StateRel p image a ir s)
    (backed : Backed image a ir s) : FragmentV1.StateRel p image a ir s :=
  { h with homeStorage := backed }

theorem representation (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) :
    FragmentV1.StateRel p image a ir s ↔ S4Homes.StateRel p image a ir s ∧ Backed image a ir s :=
  ⟨fun h => ⟨S4Homes.of_s3 p image a ir s h, h.homeStorage⟩,
    fun h => to_s3 h.1 h.2⟩

/-- Forget just PC, as in S3 Simulation.DataRel. -/
def DataRel (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) : Prop :=
  ∃ pc, S4Homes.StateRel p image a ir (withPC s pc)

theorem dataRel_of_stateRel {p : Program} {image : Image} {a : EntryInput} {ir : Config}
    {s : FragmentV1Machine.State} (h : S4Homes.StateRel p image a ir s) :
    DataRel p image a ir s := ⟨s.machine.pc, by simpa only [withPC] using h⟩

theorem dataRel_withPC {p : Program} {image : Image} {a : EntryInput} {ir : Config}
    {s : FragmentV1Machine.State} (h : DataRel p image a ir s) (pc : Addr) :
    DataRel p image a ir (withPC s pc) := by
  obtain ⟨old, h⟩ := h
  exact ⟨old, h⟩

theorem dataRel_relabel {p : Program} {image : Image} {a : EntryInput} {ir : Config}
    {s : FragmentV1Machine.State} (related : DataRel p image a ir s) (todo : List Task)
    (target : ControlContext.Current p image a {ir with todo} s) :
    S4Homes.StateRel p image a {ir with todo} s := by
  obtain ⟨pc, h⟩ := related
  exact { h with
    control := target.head p image a _ _
    completeControl := target
    savedLinks := (savedLinks_withPC p image a s pc _ _).mp h.savedLinks }

theorem stateRel_relabel {p : Program} {image : Image} {a : EntryInput} {ir : Config}
    {s : FragmentV1Machine.State} (h : S4Homes.StateRel p image a ir s) (todo : List Task)
    (target : ControlContext.Current p image a {ir with todo} s) :
    S4Homes.StateRel p image a {ir with todo} s :=
  dataRel_relabel (dataRel_of_stateRel h) todo target

/-- Reuse the S3 instruction execution and safety lemmas; their proofs do not
inspect home memory. This transports complete S4 data, including callers. -/
theorem control_instruction {p : Program} {image : Image} {a : EntryInput} {ir : Config}
    {s : FragmentV1Machine.State} (related : DataRel p image a ir s)
    {instruction : Arm64.Instr} (onlyPC : Simulation.Statements.PCOnly instruction) (index : Nat)
    (member : image.intentions[index]? = some instruction)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 (4*index)) :
    Word.Segment image s (Word.exec instruction s) ∧
      DataRel p image a ir (Word.exec instruction s) := by
  obtain ⟨oldPC, state⟩ := related
  have snapshot : s.entry.input = a := state.snapshot.1
  have bound := (List.getElem?_eq_some_iff.mp member).1
  constructor
  · refine ⟨[instruction], rfl, ?_, ?_⟩
    · exact ⟨⟨index, bound, member, by simpa only [snapshot] using pc⟩, trivial⟩
    · refine ⟨?_, trivial⟩
      cases onlyPC <;> simp [Lower.accesses]
  · rw [Simulation.Statements.pcOnly_exec onlyPC]
    exact dataRel_withPC ⟨oldPC, state⟩ _

/-- General S3 row transport is valid only when its stronger entry invariant
is supplied. Configured compilation alone cannot supply this premise. -/
theorem transport_s3_step {p : Program} {image : Image} {a : EntryInput} {ir next : Config}
    {s : FragmentV1Machine.State} (related : S4Homes.StateRel p image a ir s)
    (backed : Backed image a ir s)
    (row : FragmentV1.StateRel p image a ir s →
      ∃ t, Word.Segment image s t ∧ FragmentV1.StateRel p image a next t) :
    ∃ t, Word.Segment image s t ∧ S4Homes.StateRel p image a next t := by
  obtain ⟨t, segment, h⟩ := row (to_s3 related backed)
  exact ⟨t, segment, S4Homes.of_s3 p image a next t h⟩

#print axioms representation
#print axioms control_instruction
#print axioms transport_s3_step
end Validator.Lower.FragmentV1.S4Homes.R3
