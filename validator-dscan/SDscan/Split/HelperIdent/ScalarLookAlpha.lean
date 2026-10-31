import SDscan.Split.HelperIdent.ScalarSegments

/-! [inferred] Follow the real byte-at lookahead with the total scalar letter
path. The join result is the same next-byte predicate used by NEON.
-- @ref LLP 0002.003#34-producers — retain the actual hyphen lookahead and scalar continuation.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase ScanSpec Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SShape.Split.Values.MacroPaths
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

def scalarAlphaCode (s : Arm64.State) : List Arm64.Instr := instructions (Alpha.helperPlan (choose (s.x 13)))

theorem scalar_alpha_segment (s : FragmentV1Machine.State)
    (pc : s.machine.pc = s.entry.input.imageBase+(7480#64)) :
    ScalarSegment s (scalarAlphaCode s.machine) (Alpha.helperStop (choose (s.machine.x 13))) := by
  let band := choose (s.machine.x 13)
  have bound : band < 9 := choose_bound _
  have pcs := (Alpha.helper_summary band bound s.machine s.entry.input.imageBase pc (choose_guard _)).1
  have found := Alpha.source_located (Alpha.helperPlan band) (Alpha.helper_valid ⟨band,bound⟩) s (Alpha.helperStop band) pcs
  have frame := Alpha.helper_frame ⟨band,bound⟩
  refine ⟨found.1,scalar_alpha_allowed ⟨band,bound⟩,
    SClean.RegisterPath.execute _ 6 s frame.2.1,
    SClean.RegisterPath.execute _ 10 s frame.2.2.1,
    SClean.RegisterPath.execute _ 11 s frame.2.2.2,found.2⟩

theorem scalar_look_alpha_segment (run : Run 0) (s : FragmentV1Machine.State)
    (base : s.machine.x 6 = run.a.frames)
    (descriptor : s.machine.mem.readLE (s.machine.x 6+(8424#64)) 8 = run.a.source)
    (capacity : s.machine.mem.readLE (s.machine.x 6+(8432#64)) 8 = BitVec.ofNat 64 (run.a.n+64))
    (bound : (s.machine.x 11).toNat ≤ run.a.n)
    (pc : s.machine.pc = s.entry.input.imageBase+(7416#64)) :
    ∃ code, ScalarSegment s code
      (if Spec.letter (byteAt s.machine.mem run.a.source ((s.machine.x 11).toNat+1)) then 1886 else 1889) := by
  have look := scalar_look_value run s base descriptor capacity bound pc
  let next := Word.execute (scalarLookCode s.machine) s
  have first : ScalarSegment s (scalarLookCode s.machine) 1870 :=
    ⟨look.located,scalar_look_allowed s.machine,look.base,look.limit,look.cursor,look.pc⟩
  have second := scalar_alpha_segment next (by rw [Word.execute_entry]; exact look.pc)
  have equal : Alpha.letterBand (choose (next.machine.x 13)) =
      Spec.letter (byteAt s.machine.mem run.a.source ((s.machine.x 11).toNat+1)) := by
    rw [look.byte]
    exact Alpha.byte_letter _
  refine ⟨scalarLookCode s.machine++scalarAlphaCode next.machine,?_⟩
  have joined := ScalarSegment.append s _ _ 1870 _ first second
  simpa only [Alpha.helperStop,equal] using joined

#print axioms scalar_look_alpha_segment
end SDscan.Split.HelperIdent
