import S4Shape.V2.RootMemory.InitializationStage
import S4Shape.V2.RootMemory.EofStage
import S4Shape.V2.RootMemory.PhysicalExit

-- @ref LLP 0002.003#118-s4-the-route — remove closed EOF and header-exit cases from the explicit root-memory residual assembly.
namespace S4Shape.V2.RootMemory.BodyAssembly
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer

structure Rows : Prop where
  physical : EmitRefines → ScanRefines → ∀ af previous,
    Stages.StageTransition af (.header previous) Stages.PhysicalExit
      (fun c => c.frame.read c.state "s@5117.base" ≠ c.frame.read c.state "n@4773")
  snapshot : EmitRefines → ScanRefines → ∀ af base,
    Stages.StageTransition af (.lineTail base) (fun stage => stage = .afterSnapshot base)
  indentationScan : EmitRefines → ScanRefines → ∀ af base,
    Stages.StageTransition af (.afterSnapshot base) (fun stage => stage = .recovery base)
  refusal : EmitRefines → ScanRefines → ∀ af base,
    Stages.StageTransition af (.recovery base) Stages.HeaderOrExit
      (fun c => c.frame.read c.state "refusal@6753" ≠ .ok (u32 0))
  success : EmitRefines → ScanRefines → ∀ af base,
    Stages.StageTransition af (.recovery base) Stages.HeaderOrExit
      (fun c => c.frame.read c.state "refusal@6753" = .ok (u32 0))

theorem physical (row : EmitRefines → ScanRefines → ∀ af previous,
    Stages.StageTransition af (.header previous) Stages.PhysicalExit
      (fun c => c.frame.read c.state "s@5117.base" ≠ c.frame.read c.state "n@4773"))
    (emit : EmitRefines) (scan : ScanRefines) (af : EntryInput) (previous : Option (List Nat)) :
    Stages.StageTransition af (.header previous) Stages.PhysicalExit := by
  intro c d aligned _
  by_cases finished : c.frame.read c.state "s@5117.base" = c.frame.read c.state "n@4773"
  · exact PhysicalExit.replay af previous c d aligned finished
  · exact row emit scan af previous c d aligned finished

theorem body_rows (rows : Rows) : InitializationStage.BodyRows where
  physical := physical rows.physical
  snapshot := rows.snapshot
  indentationScan := rows.indentationScan
  refusal := rows.refusal
  success := rows.success
  eof := fun _ _ => EofStage.replay

theorem root_memory_of_rows (rows : Rows) : EmitRefines → ScanRefines → RootMemoryAgrees :=
  InitializationStage.root_memory_of_body_rows (body_rows rows)

#print axioms root_memory_of_rows
end S4Shape.V2.RootMemory.BodyAssembly
