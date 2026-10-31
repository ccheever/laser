import SDscan.Split.Line.SourceFlow
import SDscan.Split.Line.ContextRead

/-! [inferred] These are the outstanding source-only provenance facts.
They are definitions, not added assumptions on the frozen Run or axioms.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — expose the source obligations still needed for universal context replay.
-/
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def HomeFrame (a : EntryInput) (instruction : Instr) (state : Arm64.State) : Prop :=
  ∀ slot, 31 ≤ slot → slot < 33 → (∀ ref, rootAction instruction ≠ some (slot,ref)) →
    rootValue a (Arm64.exec instruction state) slot = rootValue a state slot

structure SourceProvenance (run : Run 3) (trace : SourceTrace run) : Prop where
  reads : ∀ instruction rest source, History run trace (instruction::rest) source →
    ReadDomain run instruction source.machine
  homes : ∀ instruction rest source, History run trace (instruction::rest) source →
    HomeFrame run.a instruction source.machine
  returns : ∀ instruction following rest source,
    History run trace (instruction::following::rest) source → ReturnsAt run instruction source.machine

structure StructuralProvenance (run : Run 3) (trace : SourceTrace run) : Prop where
  homes : ∀ instruction rest source, History run trace (instruction::rest) source →
    HomeFrame run.a instruction source.machine
  returns : ∀ instruction following rest source,
    History run trace (instruction::following::rest) source → ReturnsAt run instruction source.machine

def SourceProvenance.structural {run trace} (provenance : SourceProvenance run trace) :
    StructuralProvenance run trace := ⟨provenance.homes,provenance.returns⟩

theorem source_root_step (run : Run 3) (trace : SourceTrace run) (provenance : StructuralProvenance run trace)
    (instruction : Instr) (rest : List Instr) (source : FragmentV1Machine.State)
    (history : History run trace (instruction::rest) source) (next : Nat)
    (edge : next ∈ successors demandData.calls (sourceIndex run source) instruction)
    (held : RootHolds run.a (rootRow (sourceIndex run source)) source.machine) :
    RootHolds run.a (rootRow next) (Word.exec instruction source).machine := by
  have current := history.position
  have eligible := (source_context _ current.1 instruction current.2.1).1
  apply root_step_checked run.a _ next current.1 instruction current.2.1 edge source.machine _ held
  exact ⟨effects_frame instruction eligible source.machine,provenance.homes instruction rest source history,
    root_assignment run.a source.machine history.facts.base instruction⟩

#print axioms source_root_step
end SDscan.Split.Line
