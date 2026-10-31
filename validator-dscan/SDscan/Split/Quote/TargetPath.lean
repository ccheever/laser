import SDscan.Split.Quote.PathCertificate
import SDscan.Split.Quote.Source

/-! [inferred] Compose fetched safe paths before choosing one whole-run fuel.
The final state is always Word.execute of the same composed instruction list.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — retain a single actual target path through composition.
-/
namespace SDscan.Split.Quote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

structure TargetPath (code : List Arm64.Instr) (initial : FragmentV1Machine.State) : Prop where
  decoded : Word.Decodes code initial
  safe : Word.Safe code initial
  inCode : Word.InCode (after 2).toArtifact code initial
  reserved : ∀ instruction ∈ code, ReservedInstruction instruction

theorem TargetPath.nil (state : FragmentV1Machine.State) : TargetPath [] state :=
  ⟨trivial,trivial,trivial,by simp⟩

theorem TargetPath.append (left right : List Arm64.Instr) (state : FragmentV1Machine.State)
    (first : TargetPath left state) (second : TargetPath right (Word.execute left state)) :
    TargetPath (left++right) state := by
  refine ⟨(Word.decodes_append left right state).mpr ⟨first.decoded,second.decoded⟩,
    (Word.safe_append left right state).mpr ⟨first.safe,second.safe⟩,
    (Word.inCode_append (after 2).toArtifact left right state).mpr ⟨first.inCode,second.inCode⟩,?_⟩
  intro instruction member
  rcases List.mem_append.mp member with before | after
  · exact first.reserved instruction before
  · exact second.reserved instruction after

theorem TargetPath.runtime (code : List Arm64.Instr) (state : FragmentV1Machine.State)
    (path : TargetPath code state) (runtime : SClean.ExecutablePath.Runtime lexerS3 (after 2) state) :
    SClean.ExecutablePath.Runtime lexerS3 (after 2) (Word.execute code state) :=
  runtime_execute (after 2) code state runtime path.safe

theorem targetPath_of_checked (code : List Arm64.Instr) (state : FragmentV1Machine.State)
    (decoded : Word.Decodes code state) (safe : Word.Safe code state)
    (inCode : Word.InCode (after 2).toArtifact code state) (checked : code.all reservedCheck = true) :
    TargetPath code state := by
  exact ⟨decoded,safe,inCode,fun instruction member => reservedCheck_sound instruction (List.all_eq_true.mp checked instruction member)⟩

#print axioms TargetPath.append
end SDscan.Split.Quote
