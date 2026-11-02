import CheckCost.Contract.Parts
set_option maxRecDepth 65536
set_option maxHeartbeats 0
open Validator.Showcase.FragmentV1 LaserFragment
namespace CheckCost.Contract.Diagnose
theorem conjunct00 : program.validate = .ok () := by decide +kernel
theorem conjunct01 : EntryShape program := by decide +kernel
theorem conjunct02 : program.entry.maxInput = 16777214 := by decide +kernel
theorem conjunct03 : program.entry.paddingBytes = 64 := by decide +kernel
theorem conjunct04 : program.entry.paddingByte = 10 := by decide +kernel
theorem conjunct05 : program.entry.levelCount = 5793 := by decide +kernel
theorem conjunct06 : program.entry.levelStride = 16 := by decide +kernel
theorem conjunct07 : program.layout "u8" = .ok sourceLayout := by decide +kernel
theorem conjunct08 : program.layout "Token" = .ok tokenLayout := by decide +kernel
theorem conjunct09 : program.layout "Refusal" = .ok refusalLayout := by decide +kernel
theorem conjunct10 : program.layout "Level" = .ok levelLayout := by decide +kernel
end CheckCost.Contract.Diagnose
