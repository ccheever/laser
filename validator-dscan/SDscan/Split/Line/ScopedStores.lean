import SDscan.Split.Line.RootStores
import SDscan.Split.Line.LinkMonitor

-- @ref LLP 0002.003#34-producers — derive home and return invariants from ordinary-store footprint preservation.
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def StoreScope (run : Run 3) (instruction : Instr) (state : Arm64.State) : Prop :=
  isLinkSpill instruction = false → isRootStore instruction = false →
    ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores instruction state →
      SPromote.Scope.Outside run.a.frames protectedSlots address bytes

def SourceStoreScope (run : Run 3) (trace : SourceTrace run) : Prop :=
  ∀ instruction rest source, History run trace (instruction::rest) source → StoreScope run instruction source.machine

theorem store_scope_links (run : Run 3) (instruction : Instr) (state : FragmentV1Machine.State)
    (base : state.machine.x 6 = run.a.frames) (scope : StoreScope run instruction state.machine)
    (ordinary : isLinkSpill instruction = false) : LinkOutside run instruction state.machine := by
  by_cases root : isRootStore instruction = true
  · exact root_store_link_scope run instruction state base root
  · have outside := scope ordinary (Bool.eq_false_iff.mpr root)
    intro address bytes stored
    exact outside_subset run.a.frames address bytes protectedSlots SPromote.Context.links
      (fun _ member => List.mem_append_right rootSlots member) (outside address bytes stored)

theorem store_scope_homes (run : Run 3) (instruction : Instr) (state : FragmentV1Machine.State)
    (base : state.machine.x 6 = run.a.frames) (protocol : linkClass instruction = true)
    (scope : StoreScope run instruction state.machine) : HomeFrame run.a instruction state.machine := by
  by_cases spill : isLinkSpill instruction = true
  · have form := link_form instruction protocol
    cases form with
    | call off => contradiction
    | slot load slot member =>
      cases load with
      | true => contradiction
      | false => exact home_frame_outside run _ state (link_store_root_scope run state base slot member)
    | frame _ _ ordinary => rw [ordinary] at spill; contradiction
  · by_cases root : isRootStore instruction = true
    · exact root_store_home_frame run instruction state base root
    · have outside := scope (Bool.eq_false_iff.mpr spill) (Bool.eq_false_iff.mpr root)
      apply home_frame_outside run instruction state
      intro address bytes stored
      exact outside_subset run.a.frames address bytes protectedSlots rootSlots
        (fun _ member => List.mem_append_left SPromote.Context.links member) (outside address bytes stored)

theorem source_store_links (run : Run 3) (trace : SourceTrace run) (scope : SourceStoreScope run trace) : SourceLinkScope run trace := by
  intro instruction rest source history ordinary
  exact store_scope_links run instruction source history.facts.base (scope instruction rest source history) ordinary

theorem source_store_homes (run : Run 3) (trace : SourceTrace run) (scope : SourceStoreScope run trace)
    (instruction : Instr) (rest : List Instr) (source : FragmentV1Machine.State)
    (history : History run trace (instruction::rest) source) : HomeFrame run.a instruction source.machine := by
  have current := history.position
  exact store_scope_homes run instruction source history.facts.base (source_link_class _ current.1 instruction current.2.1)
    (scope instruction rest source history)

structure MemoryProvenance (run : Run 3) (trace : SourceTrace run) : Prop where
  reads : ∀ instruction rest source, History run trace (instruction::rest) source → ReadDomain run instruction source.machine
  stores : SourceStoreScope run trace

theorem memory_source_provenance (run : Run 3) (trace : SourceTrace run) (memory : MemoryProvenance run trace) :
    SourceProvenance run trace :=
  ⟨memory.reads,source_store_homes run trace memory.stores,
    fun instruction following rest source history => source_returns run trace (source_store_links run trace memory.stores)
      instruction (following::rest) source history⟩

#print axioms memory_source_provenance
end SDscan.Split.Line
