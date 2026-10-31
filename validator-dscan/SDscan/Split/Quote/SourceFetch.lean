import SDscan.Split.Quote.SourceImage
import SShape.Split.Safety.Prefix

/-! [inferred] Proposed source snippets are tied to the actual returning
predecessor trace by their physical instruction locations. Their safety is
then inherited from that trace, rather than assumed for a separate run.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — extract real source prefixes without a target execution premise.
-/
namespace SDscan.Split.Quote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def sourceWords (indices : List Nat) : List Arm64.Instr := indices.map Dead.code

def SourceAt : List Nat → FragmentV1Machine.State → Prop
  | [],_ => True
  | i::rest,state => state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*i) ∧
    SourceAt rest (Word.exec (Dead.code i) state)

theorem source_at_located (indices : List Nat) (state : FragmentV1Machine.State)
    (atPC : SourceAt indices state) (bounds : ∀ i ∈ indices, i < 4359) :
    Word.Located sourceImage (sourceWords indices) state := by
  induction indices generalizing state with
  | nil => trivial
  | cons i rest ih =>
    have bound := bounds i (List.mem_cons_self ..)
    refine ⟨⟨i,?_,?_,atPC.1⟩,ih (Word.exec (Dead.code i) state) atPC.2 (fun j member => bounds j (List.mem_cons_of_mem i member))⟩
    · simpa only [sourceImage,List.length_map,List.length_range] using bound
    · change ((List.range 4359).map Dead.code)[i]? = some (Dead.code i)
      simp [List.getElem?_map,List.getElem?_range,bound]

theorem source_point_outside (run : Run 2) (state : FragmentV1Machine.State)
    (entry : state.entry = (sourceInitial run).entry) (i : Nat) (bound : i < sourceImage.intentions.length) :
    state.entry.input.imageBase+BitVec.ofNat 64 (4*i) ≠ run.target.entry.machine.x 30 := by
  have sourceEntry := Reference.artifact 2 run.a run.target run.entry
  have sameArtifact : sourceImage.toArtifact = (before 2).toArtifact := rfl
  have code := Word.codePC_index lexerS3 sourceImage run.a source_placement sourceEntry.aligned
    (by rw [show sourceImage.words = (before 2).words from rfl,←sourceEntry.extent]; exact sourceEntry.noWrap) i bound
  have imageBase : state.entry.input.imageBase = run.a.imageBase := by rw [entry]; rfl
  have host : run.target.entry.machine.x 30 = (sourceInitial run).machine.x 30 := by
    rw [run.entry.canonical]
    rfl
  intro equal
  rw [imageBase,host] at equal
  rw [equal] at code
  exact sourceEntry.returnOutside code.2.1

theorem source_located_prefix (run : Run 2) (state : FragmentV1Machine.State)
    (entry : state.entry = (sourceInitial run).entry) (proposed actual : List Arm64.Instr)
    (candidate : Word.Located sourceImage proposed state) (located : Word.Located sourceImage actual state)
    (returned : (Word.execute actual state).machine.pc = run.target.entry.machine.x 30) :
    ∃ tail, actual = proposed++tail := by
  apply SShape.Split.Safety.located_prefix sourceImage (run.target.entry.machine.x 30) proposed actual state
  · change 4*((List.range 4359).map Dead.code).length < 2^64
    simp
  · exact source_point_outside run state entry
  · exact candidate
  · exact located
  · exact returned

theorem safe_source_candidate (run : Run 2) (state : FragmentV1Machine.State)
    (entry : state.entry = (sourceInitial run).entry) (proposed actual : List Arm64.Instr)
    (candidate : Word.Located sourceImage proposed state) (located : Word.Located sourceImage actual state)
    (safe : Word.Safe actual state)
    (returned : (Word.execute actual state).machine.pc = run.target.entry.machine.x 30) :
    Word.Safe proposed state ∧ ∃ tail, actual = proposed++tail := by
  obtain ⟨tail,split⟩ := source_located_prefix run state entry proposed actual candidate located returned
  refine ⟨?_,tail,split⟩
  rw [split,Word.safe_append] at safe
  exact safe.1

#print axioms safe_source_candidate
end SDscan.Split.Quote
