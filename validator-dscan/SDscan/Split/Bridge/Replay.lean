import SDscan.Split.Bridge.Prefix

/-! [inferred] Macro-consuming replay by strong induction on the remaining
source length. Each append retains decoding, code-PC validity and policy at
every interior instruction of the same emitted path.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — compose one actual encoded execution.
-/
namespace SDscan.Split.Bridge
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false

theorem EncodedPath.nil (image : Image)
    (policy : Instr → FragmentV1Machine.State → Prop)
    (initial : FragmentV1Machine.State) : EncodedPath image policy [] initial :=
  ⟨trivial,trivial,trivial⟩

theorem EncodedPath.append {image : Image}
    {policy : Instr → FragmentV1Machine.State → Prop}
    {head tail : List Instr} {initial : FragmentV1Machine.State}
    (first : EncodedPath image policy head initial)
    (second : EncodedPath image policy tail (Word.execute head initial)) :
    EncodedPath image policy (head++tail) initial :=
  ⟨(Word.decodes_append ..).mpr ⟨first.decoded,second.decoded⟩,
    (Word.inCode_append ..).mpr ⟨first.inCode,second.inCode⟩,
    (policy_append ..).mpr ⟨first.holds,second.holds⟩⟩

/-- [inferred] Complete replay from any related consumed-prefix boundary.
Only source consumption must be positive; emitted segments may be empty. -/
theorem LocalReplay.finish {source : List Instr} {image : Image}
    {initial : FragmentV1Machine.State}
    {related : List Instr → FragmentV1Machine.State → Prop}
    {policy : Instr → FragmentV1Machine.State → Prop}
    (replay : LocalReplay source image initial related policy)
    (head remaining : List Instr) (target : FragmentV1Machine.State)
    (split : source = head++remaining) (boundary : related head target) :
    ∃ emitted, EncodedPath image policy emitted target ∧
      related source (Word.execute emitted target) := by
  have finish : ∀ count (rest : List Instr), rest.length = count →
      ∀ (doneHead : List Instr) (state : FragmentV1Machine.State),
      source = doneHead++rest → related doneHead state →
      ∃ emitted, EncodedPath image policy emitted state ∧
        related source (Word.execute emitted state) := by
    intro count
    induction count using Nat.strongRecOn with
    | ind count ih =>
      intro rest length doneHead state sourceSplit current
      cases rest with
      | nil =>
        have completed : source = doneHead := by
          simpa only [List.append_nil] using sourceSplit
        exact ⟨[],EncodedPath.nil image policy state,completed ▸ current⟩
      | cons instruction tail =>
        obtain ⟨consumed,suffix,emitted,chunkSplit,positive,path,next⟩ :=
          replay.step doneHead instruction tail state sourceSplit current
        have shorter : suffix.length < count := by
          have lengths := congrArg List.length chunkSplit
          simp only [List.length_cons,List.length_append] at lengths length
          omega
        have nextSplit : source = (doneHead++consumed)++suffix := by
          rw [sourceSplit,chunkSplit,List.append_assoc]
        obtain ⟨later,laterPath,done⟩ := ih suffix.length shorter suffix rfl
          (doneHead++consumed) (Word.execute emitted state) nextSplit next
        refine ⟨emitted++later,path.append laterPath,?_⟩
        simpa only [Word.execute_append] using done
  exact finish remaining.length remaining rfl head target split boundary

theorem replay_principle : ReplayPrinciple := by
  intro source image initial related policy replay
  exact replay.finish [] source initial rfl replay.start

#print axioms EncodedPath.append
#print axioms LocalReplay.finish
#print axioms replay_principle
end SDscan.Split.Bridge
