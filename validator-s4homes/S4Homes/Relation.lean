import Validator.Lower.FragmentV1.Interface
import Validator.Lower.FragmentV1.PrefixCompletion

/-!
[inferred] BindingRel already constrains backing memory only for defined IR
cells. Removing the unconditional HomeStorage field admits untouched undefined
homes. Every live memory value still has all eight bytes initialized and the
canonical zero-extended value, including ancestor inout targets.
-- @ref LLP 0002.003#118-s4-the-route — defined-only initialization relation.
-/
namespace Validator.Lower.FragmentV1.S4Homes
open Showcase.FragmentV1

structure StateRel (p : Program) (image : Image) (a : EntryInput)
    (ir : Config) (s : FragmentV1Machine.State) : Prop where
  entryContract : InputContract p a s.entry.machine.mem
  rawEntry : MachineEntry p image.machine.mem image.machine.initialized image.machine.reg
    a s.entry.machine.mem (FragmentV1Machine.lift p a s.entry.machine)
  artifactEntry : FragmentV1Machine.ArtifactEntryFor p image.toArtifact a
    (FragmentV1Machine.lift p a s.entry.machine)
  placed : FragmentV1Machine.Placed image.words a.imageBase s.machine.mem
  extent : a.imageBytes = 4*image.words.length
  snapshot : s.entry.input = a ∧ s.entry.regions = entryRegions p a
  publicMemory : ∀ r ∈ entryRegions p a, r.role ≠ .frames →
    ∀ addr, r.Contains addr → s.machine.mem addr = ir.state.mem addr
  publicInitialized : ∀ r ∈ entryRegions p a, r.role ≠ .frames →
    ∀ addr, r.Contains addr → s.initialized addr = ir.state.initialized addr
  current : ∃ layout ∈ image.allocation.frames, layout.function = ir.frame.function ∧
    BindingRel image a ir s ir.frame layout true ∧ DescriptorRel a ir.frame layout s
  callers : ∀ caller ∈ ir.callers, ∃ layout ∈ image.allocation.frames,
    layout.function = caller.frame.function ∧ BindingRel image a ir s caller.frame layout false ∧
    DescriptorRel a caller.frame layout s
  control : ∃ node ∈ image.nodes, node.function = ir.frame.function ∧
    node.source.matches ir.todo ∧
    s.machine.pc = a.imageBase + BitVec.ofNat 64 node.code.startByte
  completeControl : ControlContext.Current p image a ir s
  suspendedControl : ControlContext.Suspended p image a s.machine.mem s.initialized ir.frame.function ir.callers
  -- Spill-all calls initialize every register home's slot, and resumes reload all of them.
  suspendedRegisters : ∀ caller ∈ ir.callers,
    ∀ layout ∈ image.allocation.frames, layout.function = caller.frame.function →
    ∀ home ∈ layout.homes, home.register.isSome = true →
      SlotInitialized s (homeAddress a layout home)
  frameShape : ControlContext.FrameShape p ir.frame ∧
    ∀ caller ∈ ir.callers, ControlContext.FrameShape p caller.frame
  cellShape : ControlContext.CellShape p ir
  activeDistinct : (ir.frame.function :: ir.callers.map (·.frame.function)).Pairwise Ne
  savedLinks : SavedLinkRel p image a s (ir.frame :: ir.callers.map (·.frame)) ir.callers
  savedHost : ∀ (j : Nat) (_hj : j < 10),
    let slot := a.frames + BitVec.ofNat 64 (8*j)
    SlotInitialized s slot ∧
      s.machine.mem.readLE slot 8 = s.entry.machine.x ⟨19+j, by omega⟩
  reserved : s.machine.x 18 = s.entry.machine.x 18 ∧ s.machine.x 29 = s.entry.machine.x 29 ∧
    (∀ r : Fin 32, 8 ≤ r.val → r.val < 16 → s.machine.v r = s.entry.machine.v r)
  constants : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), ∀ buffer ∈ frame.buffers,
    buffer.role = .constant → ∃ region ∈ poolRegions p a,
      buffer.region = region.name ∧ buffer.base = region.base ∧ buffer.length = region.bytes ∧
      buffer.layout = "u8" ∧ buffer.writable = false ∧
      (buffer.name ∈ p.constants.map (·.name) → buffer.name = region.name)
  frameBase : s.machine.x 6 = a.frames
  stack : s.machine.sp = s.entry.machine.sp


theorem of_s3 (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (h : FragmentV1.StateRel p image a ir s) :
    StateRel p image a ir s := by
  refine { h with suspendedRegisters := ?_ }
  intro caller hc layout hl hf home hh _
  exact (h.homeStorage caller.frame
    (List.mem_cons_of_mem _ (List.mem_map.mpr ⟨caller, hc, rfl⟩)) layout hl hf home hh).1

theorem with_memory (p : Program) (image : Image) (a : EntryInput)
    (ir : Config) (s : FragmentV1Machine.State) (m : Mem)
    (h : StateRel p image a ir s)
    (same : ∀ r ∈ entryRegions p a, r.role ≠ .frames →
      ∀ addr, r.Contains addr → ir.state.mem addr = m addr) :
    StateRel p image a {ir with state := {ir.state with mem := m}} s := by
  exact { h with publicMemory := fun r hr role addr ha =>
    (h.publicMemory r hr role addr ha).trans (same r hr role addr ha) }
end Validator.Lower.FragmentV1.S4Homes
