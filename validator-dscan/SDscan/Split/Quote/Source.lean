import SDscan.Split.Quote.Read

/-! [inferred] Source facts are extracted from the actual completion supplied
by the frozen row. Prefixes retain placement, LF padding and initialization.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — contextual invariants must concern the actual source execution.
-/
namespace SDscan.Split.Quote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

abbrev sourceInitial (run : Run 2) := Reference.state 2 run.a run.target

structure SourcePath (run : Run 2) where
  instructions : List Arm64.Instr
  decoded : Word.Decodes instructions (sourceInitial run)
  safe : Word.Safe instructions (sourceInitial run)
  inCode : Word.InCode (before 2).toArtifact instructions (sourceInitial run)
  returned : (Word.execute instructions (sourceInitial run)).machine.pc = (sourceInitial run).entry.machine.x 30
  observed : (before 2).machine.observation run.a (Word.execute instructions (sourceInitial run)) = some run.observation
  abi : ABIFrame (sourceInitial run).entry.machine (Word.execute instructions (sourceInitial run)).machine

 theorem source_path (run : Run 2) : Nonempty (SourcePath run) := by
  obtain ⟨code,decoded,safe,inCode,returned,observed,abi⟩ := SourceWitness.path 2 run
  exact ⟨⟨code,decoded,safe,inCode,returned,observed,abi⟩⟩

 theorem runtime_execute (image : Image) (code : List Arm64.Instr) (state : FragmentV1Machine.State)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 image state) (safe : Word.Safe code state) :
    SClean.ExecutablePath.Runtime lexerS3 image (Word.execute code state) := by
  induction code generalizing state with
  | nil => exact runtime
  | cons word rest ih => exact ih (Word.exec word state) (runtime.after word safe.1) safe.2

 theorem source_runtime (run : Run 2) (code : List Arm64.Instr)
    (safe : Word.Safe code (sourceInitial run)) :
    SClean.ExecutablePath.Runtime lexerS3 (before 2) (Word.execute code (sourceInitial run)) := by
  apply runtime_execute (before 2) code (sourceInitial run) _ safe
  exact SClean.ExecutablePath.Runtime.entry lexerS3 (before 2) run.a (sourceInitial run)
    (Reference.admitted 2 run.a run.memory run.target run.contract run.machine run.entry)
    (Reference.artifact 2 run.a run.target run.entry)

 theorem source_prefix_bytes (run : Run 2) (code : List Arm64.Instr)
    (safe : Word.Safe code (sourceInitial run)) (offset : Nat) (bound : offset < run.a.n+64) :
    (Word.execute code (sourceInitial run)).machine.mem (run.a.source+BitVec.ofNat 64 offset) =
      (sourceInitial run).machine.mem (run.a.source+BitVec.ofNat 64 offset) := by
  have admitted := Reference.admitted 2 run.a run.memory run.target run.contract run.machine run.entry
  have nowrap := Contract.source_noWrap run.a (sourceInitial run).machine.mem admitted
  have compatible := (source_runtime run [] trivial).compatible
  have equal := Word.execute_immutable code (sourceInitial run) compatible safe
  apply equal (Contract.sourceRegion run.a) (Contract.source_member run.a) rfl _
    (Hoare.CoreRules.region_offset_contains _ nowrap offset bound)

 theorem source_prefix_padding (run : Run 2) (code : List Arm64.Instr)
    (safe : Word.Safe code (sourceInitial run)) (offset : Nat) (bound : offset < 64) :
    (Word.execute code (sourceInitial run)).machine.mem
      (run.a.source+BitVec.ofNat 64 (run.a.n+offset)) = 10 := by
  rw [source_prefix_bytes run code safe (run.a.n+offset) (by omega)]
  exact Contract.machine_padding (before 2) run.a (sourceInitial run).machine.mem (sourceInitial run)
    (Reference.admitted 2 run.a run.memory run.target run.contract run.machine run.entry)
    (Reference.machine 2 run.a run.memory run.target run.machine) offset bound

 theorem decoded_prefix (image : Image) (proposed actual : List Arm64.Instr)
    (state : FragmentV1Machine.State) (host : Addr)
    (proposedDecoded : Word.Decodes proposed state) (proposedCode : Word.InCode image.toArtifact proposed state)
    (actualDecoded : Word.Decodes actual state)
    (returned : (Word.execute actual state).machine.pc = host)
    (outside : ¬ InsideImage image.words state.entry.input.imageBase host) :
    ∃ tail, actual = proposed++tail := by
  induction proposed generalizing actual state with
  | nil => exact ⟨actual,rfl⟩
  | cons word rest ih =>
    cases actual with
    | nil =>
      exact False.elim (outside (returned ▸ proposedCode.1.2.1))
    | cons current tail =>
      have eq : word = current := Option.some.inj (proposedDecoded.1.symm.trans actualDecoded.1)
      subst current
      obtain ⟨after,shape⟩ := ih tail (Word.exec word state) proposedDecoded.2 proposedCode.2 actualDecoded.2 returned outside
      exact ⟨after,by simp only [List.cons_append,shape]⟩

#print axioms source_prefix_padding
#print axioms decoded_prefix
end SDscan.Split.Quote
