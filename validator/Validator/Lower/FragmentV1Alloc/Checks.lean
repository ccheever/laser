import Validator.Lower.FragmentV1Alloc.Manifest

/-!
[inferred] Adversarial candidates exercise the checker independently of planning.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — reject reserved, shared and overlapping locations.
-/
namespace Validator.Lower.FragmentV1Alloc
open Showcase.FragmentV1 Lower.FragmentV1

private def firstFrame (f : FunctionFrame → FunctionFrame) : AllocationCandidate :=
  { lexerAllocation with frames := lexerAllocation.frames.modify 0 f }

private def firstHome (f : Home → Home) : AllocationCandidate :=
  firstFrame fun frame => { frame with homes := frame.homes.modify 0 f }

private def accepted (candidate : AllocationCandidate) : Bool :=
  match check lexerS3 candidate with | .ok () => true | .error _ => false

def allocationCases : List (String × Bool) := [
  ("planner accepted", accepted lexerAllocation),
  ("missing frame", !accepted { lexerAllocation with frames := lexerAllocation.frames.drop 1 }),
  ("host save offsets", !accepted { lexerAllocation with hostSaveOffsets := [] }),
  ("header overlap", !accepted (firstFrame fun f => { f with offset := 64 })),
  ("frame alignment", !accepted (firstFrame fun f => { f with offset := 81 })),
  ("arena extent", !accepted (firstFrame fun f => { f with bytes := 25904 })),
  ("missing temporary", !accepted (firstFrame fun f => { f with temporaries := f.temporaries.drop 1 })),
  ("LR aliases local", !accepted (firstFrame fun f => { f with savedLink := 0 })),
  ("missing local", !accepted (firstFrame fun f => { f with homes := f.homes.drop 1 })),
  ("local name", !accepted (firstHome fun h => { h with name := "wrong" })),
  ("local type", !accepted (firstHome fun h => { h with ty := .lane128 })),
  ("reserved register", !accepted (firstHome fun h => { h with register := some 6 })),
  ("indirect flag", !accepted (firstHome fun h => { h with indirect := !h.indirect })),
  ("shared register", !accepted (firstFrame fun f => { f with
    homes := (f.homes.modify 0 fun h => { h with register := some 9 }).modify 1 (fun h => { h with register := some 9 }) })),
  ("ancestor frame overlap", !accepted { lexerAllocation with
    frames := lexerAllocation.frames.modify 17 (fun f => { f with offset := 80 }) })]

def allocationTests : IO Unit := do
  let failed := allocationCases.filter fun c => !c.2
  for (name, _) in failed do IO.eprintln s!"FAIL {name}"
  unless failed.isEmpty do throw (IO.userError "allocation regressions")
  IO.println s!"allocation: {allocationCases.length}/{allocationCases.length} passed"

#eval allocationTests

end Validator.Lower.FragmentV1Alloc
