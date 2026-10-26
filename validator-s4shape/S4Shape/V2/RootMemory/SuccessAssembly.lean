import S4Shape.V2.RootMemory.BodyAssembly
import S4Shape.V2.RootMemory.SuccessStage

-- @ref LLP 0002.003#118-s4-the-route — remove the closed literal success stage from the root-memory residual assembly.
namespace S4Shape.V2.RootMemory.SuccessAssembly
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

theorem body_rows (rows : Rows) : BodyAssembly.Rows where
  physical := rows.physical
  snapshot := rows.snapshot
  indentationScan := rows.indentationScan
  refusal := rows.refusal
  success := fun _ _ => SuccessStage.replay

theorem root_memory_of_rows (rows : Rows) : EmitRefines → ScanRefines → RootMemoryAgrees :=
  BodyAssembly.root_memory_of_rows (body_rows rows)

#print axioms root_memory_of_rows
end S4Shape.V2.RootMemory.SuccessAssembly
