import SDscan.Split.Line.Startup.Trace
import SDscan.Split.Line.MacroBoundary

/-! [inferred] The first root LF substitution follows from the actual startup
prefix, with no whole-program provenance premise. Later root visits are still
part of the open whole-row bridge.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — connect the recovered initial caller to one actual safe fetched replacement.
-/
namespace SDscan.Split.Line.Startup
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem boundary_line (run : Run 3) (trace : SourceTrace run)
    (instruction : Instr) (remaining : List Instr) (source target : FragmentV1Machine.State)
    (history : History run trace (instruction::remaining) source)
    (related : Boundary run 76 source target) (position : sourceIndex run source = 76)
    (window : Window run history.headCode (Reference.state 3 run.a run.target)) :
    ∃ oldCode newCode rest final,
      instruction::remaining = oldCode++rest ∧ oldCode ≠ [] ∧
      Word.Decodes newCode target ∧ final = Word.execute newCode target ∧
      Word.Safe newCode target ∧ Word.InCode (after 3).toArtifact newCode target ∧
      (∀ instruction ∈ newCode, ReservedInstruction instruction) ∧
      (Word.execute oldCode source).machine.pc = run.a.imageBase+336 ∧
      Boundary run 84 (Word.execute oldCode source) final := by
  exact SDscan.Split.Line.boundary_line_of_contract run trace instruction remaining source target history related position
    (source_line_contract run trace instruction remaining source history position window)

#print axioms boundary_line
end SDscan.Split.Line.Startup
