import SDscan.Split.Line.ScalarFetch

/-! [inferred] Determinism identifies a checked scalar segment as an actual
prefix of the predecessor completion. A complete path cannot end at an
internal source PC while the proposed segment still has instructions.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — do not substitute an unrelated scalar trace.
-/
namespace SDscan.Split.Line
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def Away (returnPC : Addr) : List Arm64.Instr → FragmentV1Machine.State → Prop
  | [],_ => True
  | instruction::rest,state => state.machine.pc ≠ returnPC ∧ Away returnPC rest (Word.exec instruction state)

theorem decoded_prefix (left right : List Arm64.Instr) (state : FragmentV1Machine.State) (returnPC : Addr)
    (leftDecoded : Word.Decodes left state) (rightDecoded : Word.Decodes right state)
    (away : Away returnPC left state)
    (returned : (Word.execute right state).machine.pc = returnPC) :
    ∃ rest, right = left++rest := by
  induction left generalizing right state with
  | nil => exact ⟨right,rfl⟩
  | cons instruction tail ih =>
    cases right with
    | nil => exact False.elim (away.1 returned)
    | cons other rest =>
      have equal : instruction = other := Option.some.inj (leftDecoded.1.symm.trans rightDecoded.1)
      subst other
      obtain ⟨remaining,equal⟩ := ih rest (Word.exec instruction state) leftDecoded.2 rightDecoded.2 away.2 returned
      exact ⟨remaining,by rw [equal]; rfl⟩

theorem away_of_inCode (image : Image) (code : List Arm64.Instr) (state : FragmentV1Machine.State)
    (returnPC : Addr)
    (outside : ¬ InsideImage image.words state.entry.input.imageBase returnPC)
    (inCode : Word.InCode image.toArtifact code state) : Away returnPC code state := by
  induction code generalizing state with
  | nil => trivial
  | cons instruction rest ih =>
    refine ⟨?_,ih (Word.exec instruction state) outside inCode.2⟩
    intro equal
    exact outside (equal ▸ inCode.1.2.1)

theorem scalar_segment_prefix (run : Run 3) (state : FragmentV1Machine.State)
    (entry : state.entry = (Reference.state 3 run.a run.target).entry)
    (steps : Nat) (atEnd : Bool) (rest : List Arm64.Instr)
    (decoded : Word.Decodes rest state)
    (returned : (Word.execute rest state).machine.pc = run.target.entry.machine.x 30)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (before 3) state)
    (follows : ScalarFollows (state.entry.input.imageBase+304) (scalarLoopVisits steps atEnd) state.machine) :
    ∃ tail, rest = scalarLoopCode steps atEnd++tail := by
  have sourceEntry := Reference.artifact 3 run.a run.target run.entry
  have outside : ¬ InsideImage (before 3).words state.entry.input.imageBase (run.target.entry.machine.x 30) := by
    have saved : run.target.entry.machine.x 30 = run.target.machine.x 30 := by rw [run.entry.canonical]; rfl
    rw [entry]
    change ¬ InsideImage (before 3).words run.a.imageBase (run.target.entry.machine.x 30)
    rw [saved]
    exact sourceEntry.returnOutside
  have aligned : state.entry.input.imageBase.toNat%4 = 0 := runtime.aligned
  have nowrap : state.entry.input.imageBase.toNat+24420 ≤ 2^64 := by
    have count : (before 3).words.length = 6105 := word_count 3
    simpa only [count] using runtime.nowrap
  have decodedSegment := scalar_loop_decodes steps atEnd state runtime.placed follows
  have inCode : Word.InCode (before 3).toArtifact (scalarLoopCode steps atEnd) state := by
    rw [←scalar_loop_visit_code]
    exact scalar_path_inCode _ state (scalar_loop_visits_bound steps atEnd) aligned nowrap follows
  exact decoded_prefix _ rest state (run.target.entry.machine.x 30) decodedSegment decoded
    (away_of_inCode (before 3) _ state _ outside inCode) returned

#print axioms scalar_segment_prefix
end SDscan.Split.Line
