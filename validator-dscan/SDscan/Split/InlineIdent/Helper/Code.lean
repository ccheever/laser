import SDscan.Split.InlineIdent.Code

/-! [inferred] Local helper-site instruction data used by this lane's original-shape replay.
-- @ref LLP 0002.003#34-producers — check both physical sites locally without another row import.
-/
namespace SDscan.Split.InlineIdent.Helper
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def sourceCode : Array Arm64.Instr := inline_code% 0 1832 57
def targetCode : Array Arm64.Instr := inline_code% 2 1832 43

theorem source_checked : pinned 0 1832 sourceCode = true := by decide +kernel
theorem target_checked : pinned 2 1832 targetCode = true := by decide +kernel

def classifierCode : List Arm64.Instr := (targetCode.toList.drop 14).take 17
def maskCode : List Arm64.Instr := (targetCode.toList.drop 31).take 3
def setupCode : List Arm64.Instr := (targetCode.toList.drop 3).take 7
def loadCode : List Arm64.Instr := (targetCode.toList.drop 10).take 4
def hitCode : List Arm64.Instr := (targetCode.toList.drop 37).take 6
end SDscan.Split.InlineIdent.Helper
