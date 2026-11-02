import CheckCost.Contract.Statements
import CheckCost.Contract.Entry
set_option maxRecDepth 65536
set_option maxHeartbeats 0
open Validator.Showcase.FragmentV1 LaserFragment
namespace CheckCost.Contract
-- @ref LLP 0010.002#2-choices — every original conjunct, with checked frames reused.
theorem header_ok : header program = .ok () := by decide +kernel
theorem functions_ok : ∀ fn ∈ program.functions, oneFunction program fn = .ok () := by
  intro fn h
  change fn ∈ [fn_950, fn_942, fn_944, fn_939, fn_940, fn_948, fn_933, fn_943, fn_945, fn_949, fn_937, fn_938, fn_946, fn_947, fn_941, fn_951, fn_934, fn_935] at h
  simp only [List.mem_cons, List.not_mem_nil, or_false] at h
  rcases h with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact Statements.F00.function_ok
  · exact Statements.F01.function_ok
  · exact Statements.F02.function_ok
  · exact Statements.F03.function_ok
  · exact Statements.F04.function_ok
  · exact Statements.F05.function_ok
  · exact Statements.F06.function_ok
  · exact Statements.F07.function_ok
  · exact Statements.F08.function_ok
  · exact Statements.F09.function_ok
  · exact Statements.F10.function_ok
  · exact Statements.F11.function_ok
  · exact Statements.F12.function_ok
  · exact Statements.F13.function_ok
  · exact Statements.F14.function_ok
  · exact Statements.F15.function_ok
  · exact Statements.F16.function_ok
  · exact Statements.F17.function_ok
theorem validated : program.validate = .ok () := validate_ok program header_ok functions_ok
theorem program_contract : ProgramContract program := by
  exact ⟨validated, Entry.conjunct01, Entry.conjunct02, Entry.conjunct03, Entry.conjunct04, Entry.conjunct05, Entry.conjunct06, Entry.conjunct07, Entry.conjunct08, Entry.conjunct09, Entry.conjunct10⟩
#print axioms program_contract
end CheckCost.Contract
