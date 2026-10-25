import Validator.Lower.FragmentV1.Simulation.Contracts

/-!
[inferred] Access logs are source ghosts: changing only the log preserves all
parts of the machine relation. This packages the final recordAccess step of
scalar memory statements without weakening their safety obligations.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — retain the source access history separately from machine data and control.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

theorem stateRel_accesses {p : Program} {image : Image} {a : EntryInput}
    {ir : Config} {s : FragmentV1Machine.State} (h : StateRel p image a ir s)
    (accesses : List Showcase.FragmentV1.Access) :
    StateRel p image a {ir with state := {ir.state with accesses}} s := by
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
    control := h.control
    completeControl := h.completeControl
    suspendedControl := h.suspendedControl
    frameShape := h.frameShape
    cellShape := h.cellShape
    homeStorage := h.homeStorage
    activeDistinct := h.activeDistinct
    savedLinks := h.savedLinks
    savedHost := h.savedHost
    reserved := h.reserved
    constants := h.constants
    frameBase := h.frameBase
    stack := h.stack }

theorem dataRel_accesses {p : Program} {image : Image} {a : EntryInput}
    {ir : Config} {s : FragmentV1Machine.State} (h : DataRel p image a ir s)
    (accesses : List Showcase.FragmentV1.Access) :
    DataRel p image a {ir with state := {ir.state with accesses}} s := by
  obtain ⟨pc, related⟩ := h
  exact ⟨pc, stateRel_accesses related accesses⟩

theorem stateRel_recordAccess {p : Program} {image : Image} {a : EntryInput}
    {ir : Config} {s : FragmentV1Machine.State} (h : StateRel p image a ir s)
    (buffer : Buffer) (field : Field) (addr : Addr) (write : Bool) (site : Site) :
    StateRel p image a {ir with state := recordAccess ir.state buffer field addr write site} s :=
  stateRel_accesses h _

#print axioms stateRel_accesses
#print axioms dataRel_accesses
#print axioms stateRel_recordAccess
end Validator.Lower.FragmentV1.Simulation.Statements
