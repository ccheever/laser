import SDscan.Split.HelperIdent.AtTargetResources

/-! [inferred] A real remaining source execution retains its canonical entry,
typed homes, read/frame scopes and immutable LF padding. Located candidate
prefixes are tied to that actual execution by instruction determinism.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — consume actual source prefixes without new target premises.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase ScanSpec Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

structure SourceContext (run : Run 0) (s : FragmentV1Machine.State) : Prop where
  entry : s.entry = (Reference.state 0 run.a run.target).entry
  available : SourceAvailable run.a s
  padding : ∀ i, i < 64 → byteAt s.machine.mem run.a.source (run.a.n+i) = 10
  compatible : Word.CompatibleRegions s

theorem SourceContext.after (run : Run 0) (s : FragmentV1Machine.State) (code : List Arm64.Instr)
    (context : SourceContext run s) (safe : Word.Safe code s) : SourceContext run (Word.execute code s) := by
  refine ⟨by rw [Word.execute_entry]; exact context.entry,available_after run.a s context.available code,?_,by simpa only [Word.CompatibleRegions,Word.execute_entry] using context.compatible⟩
  intro i bound
  have immutable := Word.execute_immutable code s context.compatible safe
  have member : Contract.sourceRegion run.a ∈ s.entry.regions := by
    rw [context.entry]
    exact Contract.source_member run.a
  have inside := Hoare.CoreRules.region_offset_contains _ (Contract.source_noWrap run.a run.memory run.contract) (run.a.n+i) (by omega : run.a.n+i < run.a.n+64)
  exact (immutable _ member rfl _ inside).trans (context.padding i bound)

structure Tail (run : Run 0) (code : List Arm64.Instr) (s : FragmentV1Machine.State) : Prop where
  context : SourceContext run s
  located : Word.Located SShape.shapedImage code s
  safe : Word.Safe code s
  frame : FrameScope.Path run.a.frames code s
  reads : ReadScope.Path run.a code s
  typed : Typing.TypedPath (Typing.environment run) code s
  returned : (Word.execute code s).machine.pc = run.target.machine.x 30

theorem tail_initial (run : Run 0) (code : List Arm64.Instr) (actual : SourcePath run code) :
    Tail run code (Reference.state 0 run.a run.target) := by
  have contract := Reference.admitted 0 run.a run.memory run.target run.contract run.machine run.entry
  have runtime := SClean.ExecutablePath.Runtime.entry lexerS3 (before 0) run.a _ contract
    (Reference.artifact 0 run.a run.target run.entry)
  have scope := source_scope run code actual
  exact ⟨⟨rfl,reference_available run,fun i bound => prefix_padding run [] trivial i bound,runtime.compatible⟩,
    actual.located,actual.safe,scope.1,scope.2,Typing.typed_source run code actual,actual.returned⟩

theorem Tail.consume (run : Run 0) (code lead : List Arm64.Instr) (s : FragmentV1Machine.State)
    (tail : Tail run code s) (located : Word.Located SShape.shapedImage lead s) :
    ∃ rest, code = lead++rest ∧ Tail run rest (Word.execute lead s) ∧ Word.Safe lead s := by
  have small : 4*SShape.shapedImage.intentions.length < 2^64 := by rw [SShape.DecodeFacts.instruction_count]; decide
  have outside : ∀ index, index < SShape.shapedImage.intentions.length →
      s.entry.input.imageBase+BitVec.ofNat 64 (4*index) ≠ run.target.machine.x 30 := by
    intro index bound
    rw [tail.context.entry]
    exact Typing.host_outside run index (by rw [SShape.DecodeFacts.instruction_count] at bound; exact bound)
  obtain ⟨rest,split⟩ := SShape.Split.Values.returning_prefix SShape.shapedImage (run.target.machine.x 30)
    lead code s small outside located tail.located tail.returned
  have safe := (Word.safe_append lead rest s).mp (split ▸ tail.safe)
  have loc := (Word.located_append _ _ _ _).mp (split ▸ tail.located)
  have frame := (FrameScope.append run.a.frames lead rest s).mp (split ▸ tail.frame)
  have reads := (ReadScope.append run.a lead rest s).mp (split ▸ tail.reads)
  refine ⟨rest,split,⟨SourceContext.after run s lead tail.context safe.1,loc.2,safe.2,frame.2,reads.2,
    Typing.suffix _ code lead rest s tail.typed split,?_⟩,safe.1⟩
  have returned := tail.returned
  rw [split,Word.execute_append] at returned
  exact returned

theorem Tail.homes (run : Run 0) (code : List Arm64.Instr) (s : FragmentV1Machine.State) (tail : Tail run code s) :
    Typing.Homes (Typing.environment run) s := by
  cases code with
  | nil => exact tail.typed
  | cons i rest =>
    obtain ⟨index,typed,_literal,_rest⟩ := tail.typed
    exact typed.homes

#print axioms Tail.consume
end SDscan.Split.HelperIdent
