import SDscan.Split.Quote.TargetPath

/-! [inferred] A complete zero-mask iteration has one actual fetch/safety
path through 4398..4410, whether the last branch repeats or exhausts.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — certify the complete zero-mask instruction path.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem probe_advance_path (initial : FragmentV1Machine.State)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (after 2) initial)
    (pc : initial.machine.pc = initial.entry.input.imageBase+BitVec.ofNat 64 (4*4398))
    (permission : FragmentV1Machine.AccessAllowed initial ⟨true,initial.machine.x 1+initial.machine.x 11,16⟩)
    (zero : (execList classify initial.machine).x 0 = 0#64) :
    TargetPath (classify++advance) initial := by
  have cs := classify_safe initial permission
  have cf := classify_fetched initial runtime pc permission
  let c := Word.execute classify initial
  have cPC : c.machine.pc = c.entry.input.imageBase+BitVec.ofNat 64 (4*4407) := by
    change (execList classify initial.machine).pc = initial.entry.input.imageBase+BitVec.ofNat 64 (4*4407)
    rw [(classify_frame initial.machine).2.2.2.1,pc]
    bv_omega
  have cZero : c.machine.x 0 = 0#64 := by rw [show c.machine = execList classify initial.machine from Word.execute_machine _ _]; exact zero
  have asafe := advance_safe c
  have fetched := advance_fetched c (runtime_execute (after 2) classify initial runtime cs) cPC cZero
  apply targetPath_of_checked
  · exact (Word.decodes_append classify advance initial).mpr ⟨cf.1,fetched.1⟩
  · exact (Word.safe_append classify advance initial).mpr ⟨cs,asafe⟩
  · exact (Word.inCode_append (after 2).toArtifact classify advance initial).mpr ⟨cf.2,fetched.2⟩
  · decide +kernel

#print axioms probe_advance_path
end SDscan.Split.Quote
