import S4Shape.V2.StaticLayout
import S4Shape.V2.Image
import S4Shape.V2.Contract
import S4Shape.V2.EntryShape

-- @ref LLP 0002.003#34-producers — successful default compilation supplies the exact checked allocation witness.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc

theorem compiles_with_of_compile
    (compiled : compiler.compile shapeProgram = .ok shapeImage) :
    compiler.compile_with shapeProgram shapeAllocation = .ok shapeImage := by
  obtain ⟨candidate, checked⟩ := placementSound.2 shapeProgram shapeImage compiled
  have allocation := (placementSound.1 shapeProgram candidate shapeImage checked).2.2.1
  have same : candidate = shapeAllocation := allocation.symm.trans image_allocation
  subst candidate
  exact checked

theorem program_contract_of_compile
    (compiled : compiler.compile shapeProgram = .ok shapeImage) : ProgramContract shapeProgram :=
  program_contract_of_checks
    (placementSound.1 shapeProgram shapeAllocation shapeImage (compiles_with_of_compile compiled)).1 entry_shape

/-- Four independent checked subrows remain before the default compiler theorem.
The shared symbolic state ties lowering and resolution to the same witness. -/
structure CompilationRows where
  validated : shapeProgram.validate = .ok ()
  allocationChecked : check shapeProgram shapeAllocation = .ok ()
  symbolic : BuildState
  lowered : lowerProgram shapeProgram shapeAllocation = .ok symbolic
  resolved : resolveSymbolic shapeProgram symbolic = .ok shapeResolved

theorem shape_compiles_of_rows (rows : CompilationRows) :
    compiler.compile shapeProgram = .ok shapeImage := by
  have layout : layoutSymbolic shapeProgram shapeAllocation rows.symbolic = .ok shapeImage := by
    rw [layoutSymbolic_resolved _ _ _ _ rows.resolved]
    exact shape_layout_resolved
  rw [compiler_compile]
  exact compileWith_from_raw shapeProgram shapeAllocation rows.symbolic shapeImage
    rows.validated rows.allocationChecked entry_shape shape_no_lanes rows.lowered layout
    image_allocation shape_placement

#print axioms shape_compiles_of_rows
end S4Shape.V2
