import SDscan.Split.Bridge.Statements

/-! [inferred] A returning encoded replay covers every fetched prefix of
the same initial state, including prefixes supplied by a different completion.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — use deterministic fetched execution to transfer prefix facts.
-/
namespace SDscan.Split.Bridge
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 10000

theorem decoded_prefix (image : Image) (proposed actual : List Instr)
    (initial : FragmentV1Machine.State) (host : Addr)
    (proposedDecoded : Word.Decodes proposed initial)
    (proposedCode : Word.InCode image.toArtifact proposed initial)
    (actualDecoded : Word.Decodes actual initial)
    (returned : (Word.execute actual initial).machine.pc = host)
    (outside : ¬ InsideImage image.words initial.entry.input.imageBase host) :
    ∃ tail, actual = proposed++tail := by
  induction proposed generalizing actual initial with
  | nil => exact ⟨actual,rfl⟩
  | cons instruction rest ih =>
    cases actual with
    | nil => exact False.elim (outside (returned ▸ proposedCode.1.2.1))
    | cons current tail =>
      have equal := Option.some.inj (proposedDecoded.1.symm.trans actualDecoded.1)
      subst current
      obtain ⟨after,split⟩ := ih tail (Word.exec instruction initial)
        proposedDecoded.2 proposedCode.2 actualDecoded.2 returned outside
      exact ⟨after,by simp only [List.cons_append,split]⟩

theorem policy_append (policy : Instr → FragmentV1Machine.State → Prop)
    (head tail : List Instr) (initial : FragmentV1Machine.State) :
    PolicyPath policy (head++tail) initial ↔
      PolicyPath policy head initial ∧ PolicyPath policy tail (Word.execute head initial) := by
  induction head generalizing initial with
  | nil => simp only [List.nil_append,PolicyPath,Word.execute,true_and]
  | cons instruction rest ih => simp only [List.cons_append,PolicyPath,Word.execute,ih,and_assoc]

theorem prefix_policy (image : Image) (initial : FragmentV1Machine.State)
    (policy : Instr → FragmentV1Machine.State → Prop) (code : List Instr)
    (decoded : Word.Decodes code initial) (inCode : Word.InCode image.toArtifact code initial)
    (held : PolicyPath policy code initial)
    (returned : (Word.execute code initial).machine.pc = initial.entry.machine.x 30)
    (outside : ¬ InsideImage image.words initial.entry.input.imageBase (initial.entry.machine.x 30)) :
    PrefixPolicy image initial policy := by
  intro head instruction headDecoded headCode currentDecoded currentCode
  obtain ⟨tail,split⟩ := decoded_prefix image (head++[instruction]) code initial _
    ((Word.decodes_append ..).mpr ⟨headDecoded,currentDecoded,trivial⟩)
    ((Word.inCode_append ..).mpr ⟨headCode,currentCode,trivial⟩) decoded returned outside
  rw [split,List.append_assoc,policy_append] at held
  exact held.2.1

theorem runtime_after (image : Image) (initial : FragmentV1Machine.State)
    (code : List Instr) (runtime : SClean.ExecutablePath.Runtime lexerS3 image initial)
    (safe : Word.Safe code initial) :
    SClean.ExecutablePath.Runtime lexerS3 image (Word.execute code initial) := by
  induction code generalizing initial with
  | nil => exact runtime
  | cons instruction rest ih =>
    exact ih (Word.exec instruction initial) (runtime.after instruction safe.1) safe.2

theorem located_current (image : Image) (state : FragmentV1Machine.State) (instruction : Instr)
    (placement : ImagePlacement lexerS3 image)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 image state)
    (located : Word.Located image [instruction] state) :
    Arm64.decode (state.machine.mem.readLE state.machine.pc 4) = some instruction ∧
      CodePC image.words image.codeBitmap state.entry.input.imageBase state.machine.pc := by
  obtain ⟨⟨index,bound,actual,pc⟩,_⟩ := located
  have wordBound : index < image.words.length := by
    have := placement.2.1
    have := placement.2.2.1
    omega
  constructor
  · rw [pc,runtime.placed index wordBound]
    have intended := placement.2.2.2.2.2.2.1 index bound
    have same := (List.getElem?_eq_some_iff.mp actual).2
    simpa only [List.getElem!_eq_getElem?_getD,List.getElem?_eq_getElem wordBound,
      Option.getD_some,same] using intended
  · rw [pc]
    exact Word.codePC_index lexerS3 image state.entry.input placement runtime.aligned runtime.nowrap index bound

theorem located_prefix_policy (image : Image) (initial : FragmentV1Machine.State)
    (policy : Instr → FragmentV1Machine.State → Prop)
    (policyAt : PrefixPolicy image initial policy) (placement : ImagePlacement lexerS3 image)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 image initial)
    (head : List Instr) (instruction : Instr) (safe : Word.Safe head initial)
    (located : Word.Located image head initial)
    (current : Word.Located image [instruction] (Word.execute head initial)) :
    policy instruction (Word.execute head initial) := by
  have fetched := Word.path_fetched lexerS3 image head initial placement runtime.placed
    runtime.compatible runtime.regions runtime.aligned runtime.nowrap runtime.extent located safe
  have now := located_current image (Word.execute head initial) instruction placement
    (runtime_after image initial head runtime safe) current
  exact policyAt head instruction fetched.1 fetched.2 now.1 now.2

theorem ReplayPath.prefix {stage : Fin 4} {a : EntryInput} {initial : FragmentV1Machine.State}
    {observation : Observation} {slots : List Nat}
    (path : ReplayPath stage a initial observation slots)
    (entry : ArtifactEntryFor lexerS3 (before stage).toArtifact a initial) :
    PrefixPolicy (before stage) initial (Footprint a slots) := by
  apply prefix_policy (before stage) initial (Footprint a slots) path.code
    path.decoded path.inCode path.footprints path.returned
  have input : initial.entry.input = a := by rw [entry.canonical]; rfl
  have snapshot : initial.entry.machine = initial.machine := by rw [entry.canonical]; rfl
  simpa only [input,snapshot] using entry.returnOutside

#print axioms prefix_policy
#print axioms located_prefix_policy
end SDscan.Split.Bridge
