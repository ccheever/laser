import Validator.Lower.FragmentV1Alloc.Frames.F00
import Validator.Lower.FragmentV1Alloc.Frames.F01
import Validator.Lower.FragmentV1Alloc.Frames.F02
import Validator.Lower.FragmentV1Alloc.Frames.F03
import Validator.Lower.FragmentV1Alloc.Frames.F04
import Validator.Lower.FragmentV1Alloc.Frames.F05
import Validator.Lower.FragmentV1Alloc.Frames.F06
import Validator.Lower.FragmentV1Alloc.Frames.F07
import Validator.Lower.FragmentV1Alloc.Frames.F08
import Validator.Lower.FragmentV1Alloc.Frames.F09
import Validator.Lower.FragmentV1Alloc.Frames.F10
import Validator.Lower.FragmentV1Alloc.Frames.F11
import Validator.Lower.FragmentV1Alloc.Frames.F12
import Validator.Lower.FragmentV1Alloc.Frames.F13
import Validator.Lower.FragmentV1Alloc.Frames.F14
import Validator.Lower.FragmentV1Alloc.Frames.F15
import Validator.Lower.FragmentV1Alloc.Frames.F16
import Validator.Lower.FragmentV1Alloc.Frames.F17

/-!
[observed] Literal frames are independently kernel checked against the executable
planner and the frozen checker contract in Frames/F00–F17.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — static arena and eight-byte canonical homes.
-/
namespace Validator.Lower.FragmentV1Alloc
open Showcase.FragmentV1 Lower.FragmentV1

def lexerAllocation : AllocationCandidate :=
  ⟨[lexerFrame00, lexerFrame01, lexerFrame02, lexerFrame03, lexerFrame04, lexerFrame05, lexerFrame06, lexerFrame07, lexerFrame08, lexerFrame09, lexerFrame10, lexerFrame11, lexerFrame12, lexerFrame13, lexerFrame14, lexerFrame15, lexerFrame16, lexerFrame17], (List.range 10).map (8*·)⟩

def frameManifest (candidate : AllocationCandidate) : List (String × Nat × Nat) :=
  candidate.frames.map fun frame => (frame.function, frame.offset, frame.bytes)

set_option maxRecDepth 100000
set_option maxHeartbeats 0

private theorem frame00_bytes : lexerFrame00.bytes = 1552 := rfl
private theorem frame01_bytes : lexerFrame01.bytes = 592 := rfl
private theorem frame02_bytes : lexerFrame02.bytes = 592 := rfl
private theorem frame03_bytes : lexerFrame03.bytes = 656 := rfl
private theorem frame04_bytes : lexerFrame04.bytes = 592 := rfl
private theorem frame05_bytes : lexerFrame05.bytes = 2912 := rfl
private theorem frame06_bytes : lexerFrame06.bytes = 864 := rfl
private theorem frame07_bytes : lexerFrame07.bytes = 768 := rfl
private theorem frame08_bytes : lexerFrame08.bytes = 1088 := rfl
private theorem frame09_bytes : lexerFrame09.bytes = 2624 := rfl
private theorem frame10_bytes : lexerFrame10.bytes = 544 := rfl
private theorem frame11_bytes : lexerFrame11.bytes = 1600 := rfl
private theorem frame12_bytes : lexerFrame12.bytes = 624 := rfl
private theorem frame13_bytes : lexerFrame13.bytes = 1472 := rfl
private theorem frame14_bytes : lexerFrame14.bytes = 720 := rfl
private theorem frame15_bytes : lexerFrame15.bytes = 784 := rfl
private theorem frame16_bytes : lexerFrame16.bytes = 4208 := rfl
private theorem frame17_bytes : lexerFrame17.bytes = 3632 := rfl

theorem lexerAllocation_plan : plan lexerS3 = lexerAllocation := by
  simp only [plan, planFrames, lexerS3, withFrameBytes, LaserFragment.program, lexerAllocation, Nat.reduceAdd,
    frame00_bytes, frame01_bytes, frame02_bytes, frame03_bytes, frame04_bytes, frame05_bytes, frame06_bytes, frame07_bytes, frame08_bytes, frame09_bytes, frame10_bytes, frame11_bytes, frame12_bytes, frame13_bytes, frame14_bytes, frame15_bytes, frame16_bytes, frame17_bytes,
    lexerFrame00_plan,
    lexerFrame01_plan,
    lexerFrame02_plan,
    lexerFrame03_plan,
    lexerFrame04_plan,
    lexerFrame05_plan,
    lexerFrame06_plan,
    lexerFrame07_plan,
    lexerFrame08_plan,
    lexerFrame09_plan,
    lexerFrame10_plan,
    lexerFrame11_plan,
    lexerFrame12_plan,
    lexerFrame13_plan,
    lexerFrame14_plan,
    lexerFrame15_plan,
    lexerFrame16_plan,
    lexerFrame17_plan]

theorem lexer_frameBytes : frameBytes lexerAllocation = 25904 := by decide +kernel

theorem lexer_frameManifest : frameManifest lexerAllocation = [
  ("trimmed_end", 80, 1552),
  ("space", 1632, 592),
  ("at", 2224, 592),
  ("letter", 2816, 656),
  ("digit", 3472, 592),
  ("declaration", 4064, 2912),
  ("emit", 6976, 864),
  ("word", 7840, 768),
  ("ident_end", 8608, 1088),
  ("vendor_end", 9696, 2624),
  ("threshold_digit", 12320, 544),
  ("number_overflows", 12864, 1600),
  ("frame", 14464, 624),
  ("template_end", 15088, 1472),
  ("hex", 16560, 720),
  ("punct", 17280, 784),
  ("scan_line", 18064, 4208),
  ("lex_spans", 22272, 3632)] := by decide +kernel

theorem lexer_allocation_valid : AllocationValid lexerS3 lexerAllocation := by
  apply (allocationCheck_iff lexerS3 lexerAllocation).mp
  refine ⟨by decide +kernel, rfl, ?_, by decide +kernel⟩
  simp only [lexerAllocation, List.forall_mem_cons]
  exact ⟨lexerFrame00_valid, lexerFrame01_valid, lexerFrame02_valid, lexerFrame03_valid, lexerFrame04_valid, lexerFrame05_valid, lexerFrame06_valid, lexerFrame07_valid, lexerFrame08_valid, lexerFrame09_valid, lexerFrame10_valid, lexerFrame11_valid, lexerFrame12_valid, lexerFrame13_valid, lexerFrame14_valid, lexerFrame15_valid, lexerFrame16_valid, lexerFrame17_valid, by intros x hx; cases hx⟩

theorem lexer_check : check lexerS3 lexerAllocation = .ok () := by
  simp only [check, if_pos lexer_allocation_valid]

#print axioms lexerAllocation_plan
#print axioms lexer_frameBytes
#print axioms lexer_allocation_valid

end Validator.Lower.FragmentV1Alloc
