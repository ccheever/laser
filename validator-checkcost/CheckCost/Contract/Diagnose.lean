import CheckCost.Contract.Parts
set_option maxRecDepth 65536
set_option maxHeartbeats 0
open Validator.Showcase.FragmentV1 LaserFragment
namespace CheckCost.Contract.Diagnose
theorem distinct_functions : distinct (program.functions.map (·.name)) = true := by decide +kernel
theorem distinct_layouts : distinct (program.layouts.map (·.name)) = true := by decide +kernel
theorem distinct_constants : distinct (program.constants.map (·.name)) = true := by decide +kernel
theorem layouts : program.layouts.all (·.valid) = true := by decide +kernel
theorem header : header program = .ok () := by decide +kernel
theorem framePart00 : framePart program fn_950 = .ok () := by decide +kernel
theorem stmtPart00 : stmtPart program fn_950 = .ok () := by decide +kernel
theorem dagPart00 : dagPart program fn_950 = .ok () := by decide +kernel
theorem framePart01 : framePart program fn_942 = .ok () := by decide +kernel
theorem stmtPart01 : stmtPart program fn_942 = .ok () := by decide +kernel
theorem dagPart01 : dagPart program fn_942 = .ok () := by decide +kernel
theorem framePart02 : framePart program fn_944 = .ok () := by decide +kernel
theorem stmtPart02 : stmtPart program fn_944 = .ok () := by decide +kernel
theorem dagPart02 : dagPart program fn_944 = .ok () := by decide +kernel
theorem framePart03 : framePart program fn_939 = .ok () := by decide +kernel
theorem stmtPart03 : stmtPart program fn_939 = .ok () := by decide +kernel
theorem dagPart03 : dagPart program fn_939 = .ok () := by decide +kernel
theorem framePart04 : framePart program fn_940 = .ok () := by decide +kernel
theorem stmtPart04 : stmtPart program fn_940 = .ok () := by decide +kernel
theorem dagPart04 : dagPart program fn_940 = .ok () := by decide +kernel
theorem framePart05 : framePart program fn_948 = .ok () := by decide +kernel
theorem stmtPart05 : stmtPart program fn_948 = .ok () := by decide +kernel
theorem dagPart05 : dagPart program fn_948 = .ok () := by decide +kernel
theorem framePart06 : framePart program fn_933 = .ok () := by decide +kernel
theorem stmtPart06 : stmtPart program fn_933 = .ok () := by decide +kernel
theorem dagPart06 : dagPart program fn_933 = .ok () := by decide +kernel
theorem framePart07 : framePart program fn_943 = .ok () := by decide +kernel
theorem stmtPart07 : stmtPart program fn_943 = .ok () := by decide +kernel
theorem dagPart07 : dagPart program fn_943 = .ok () := by decide +kernel
theorem framePart08 : framePart program fn_945 = .ok () := by decide +kernel
theorem stmtPart08 : stmtPart program fn_945 = .ok () := by decide +kernel
theorem dagPart08 : dagPart program fn_945 = .ok () := by decide +kernel
theorem framePart09 : framePart program fn_949 = .ok () := by decide +kernel
theorem stmtPart09 : stmtPart program fn_949 = .ok () := by decide +kernel
theorem dagPart09 : dagPart program fn_949 = .ok () := by decide +kernel
theorem framePart10 : framePart program fn_937 = .ok () := by decide +kernel
theorem stmtPart10 : stmtPart program fn_937 = .ok () := by decide +kernel
theorem dagPart10 : dagPart program fn_937 = .ok () := by decide +kernel
theorem framePart11 : framePart program fn_938 = .ok () := by decide +kernel
theorem stmtPart11 : stmtPart program fn_938 = .ok () := by decide +kernel
theorem dagPart11 : dagPart program fn_938 = .ok () := by decide +kernel
theorem framePart12 : framePart program fn_946 = .ok () := by decide +kernel
theorem stmtPart12 : stmtPart program fn_946 = .ok () := by decide +kernel
theorem dagPart12 : dagPart program fn_946 = .ok () := by decide +kernel
theorem framePart13 : framePart program fn_947 = .ok () := by decide +kernel
theorem stmtPart13 : stmtPart program fn_947 = .ok () := by decide +kernel
theorem dagPart13 : dagPart program fn_947 = .ok () := by decide +kernel
theorem framePart14 : framePart program fn_941 = .ok () := by decide +kernel
theorem stmtPart14 : stmtPart program fn_941 = .ok () := by decide +kernel
theorem dagPart14 : dagPart program fn_941 = .ok () := by decide +kernel
theorem framePart15 : framePart program fn_951 = .ok () := by decide +kernel
theorem stmtPart15 : stmtPart program fn_951 = .ok () := by decide +kernel
theorem dagPart15 : dagPart program fn_951 = .ok () := by decide +kernel
theorem framePart16 : framePart program fn_934 = .ok () := by decide +kernel
theorem stmtPart16 : stmtPart program fn_934 = .ok () := by decide +kernel
theorem dagPart16 : dagPart program fn_934 = .ok () := by decide +kernel
theorem framePart17 : framePart program fn_935 = .ok () := by decide +kernel
theorem stmtPart17 : stmtPart program fn_935 = .ok () := by decide +kernel
theorem dagPart17 : dagPart program fn_935 = .ok () := by decide +kernel
end CheckCost.Contract.Diagnose
