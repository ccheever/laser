/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedControl.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.PublicSegments
import S4Homes.R3.Control.Paths

/-!
[inferred] Control-only instructions and paths retain public scope while
preserving the existing wide-home data relation.
-- @ref LLP 0002.003#118-s4-the-route — strengthen control lowering without changing its semantics.
-/
namespace SClean.Split.Values.Source.ScopedControl
open SPromote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Simulation.Statements S4Homes.R3.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem instruction {p : Program} {image : Image} {a : EntryInput} {ir : Config}
    {source : FragmentV1Machine.State} (related : S4Homes.R3.DataRel p image a ir source)
    {instruction : Arm64.Instr} (onlyPC : PCOnly instruction) (index : Nat)
    (member : image.intentions[index]? = some instruction)
    (pc : source.machine.pc = a.imageBase+BitVec.ofNat 64 (4*index)) (frame code : Addr) :
    PublicSegments.Segment image frame code source (Word.exec instruction source) ∧
      S4Homes.R3.DataRel p image a ir (Word.exec instruction source) := by
  have old := S4Homes.R3.control_instruction related onlyPC index member pc
  obtain ⟨oldPC,state⟩ := related
  have bound := (List.getElem?_eq_some_iff.mp member).1
  have snapshot : source.entry.input = a := state.snapshot.1
  refine ⟨⟨[instruction],rfl,?_,?_,?_⟩,old.2⟩
  · exact ⟨⟨index,bound,member,by rw [snapshot]; exact pc⟩,trivial⟩
  · refine ⟨?_,trivial⟩
    cases onlyPC <;> simp [Lower.accesses]
  · exact ⟨by cases onlyPC <;> trivial,trivial⟩

theorem path {p : Program} {image : Image} {a : EntryInput} {ir : Config}
    {source : FragmentV1Machine.State} {first last : Nat} (path : Path image first last)
    (related : S4Homes.R3.DataRel p image a ir source)
    (pc : source.machine.pc = a.imageBase+BitVec.ofNat 64 first) (frame code : Addr) :
    ∃ target, PublicSegments.Segment image frame code source target ∧ S4Homes.R3.DataRel p image a ir target ∧
      target.machine.pc = a.imageBase+BitVec.ofNat 64 last := by
  induction path generalizing source with
  | refl => exact ⟨source,PublicSegments.refl image frame code source,related,pc⟩
  | branch index destination member =>
    obtain ⟨segment,data⟩ := instruction related (.branch _) index member pc frame code
    refine ⟨_,segment,data,?_⟩
    rw [pcOnly_exec (.branch _)]
    change source.machine.pc+BitVec.ofInt 64 ((destination : Int)-(4*index : Nat)) = _
    rw [pc]
    exact relative_target _ _ _
  | trans first second ihFirst ihSecond =>
    obtain ⟨middle,segment,data,pc⟩ := ihFirst related pc
    obtain ⟨target,suffix,data,pc⟩ := ihSecond data pc
    exact ⟨target,PublicSegments.trans segment suffix,data,pc⟩

#print axioms instruction
#print axioms path
end SClean.Split.Values.Source.ScopedControl
