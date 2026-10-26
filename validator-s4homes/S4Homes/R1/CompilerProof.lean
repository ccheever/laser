import S4Homes.Compiler
import Validator.Lower.FragmentV1Alloc.PlacementProof

/-!
[inferred] S3's compilation assembly with the lowering options kept explicit.
Its generic checked-image and allocation-record lemmas are reused unchanged.
-- @ref LLP 0002.003#118-s4-the-route — configured lowering retains every static compiler check.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R1
open Showcase.FragmentV1 Lower.FragmentV1Alloc

theorem emitImageRaw_lowered (options : LoweringOptions) (p : Program)
    (candidate : AllocationCandidate) (symbolic : BuildState)
    (he : EntryShape p)
    (hl : p.functions.any (fun fn => fn.locals.any (fun decl => decl.ty == .lane128)) = false)
    (hprep : p.functions.all (fun fn => Certificate.loopPreparationsSupported fn.body) = true)
    (hs : S4Homes.configuredProgram options p candidate = .ok symbolic) :
    S4Homes.emitImageRaw options p candidate = layoutSymbolic p candidate symbolic := by
  have hd : decide (EntryShape p) = true := decide_eq_true he
  unfold S4Homes.emitImageRaw
  rw [hd]
  simp only [Bool.not_true, Bool.false_eq_true, ite_false]
  rw [hl]
  simp only [Bool.false_eq_true, ite_false]
  rw [hprep]
  simp only [Bool.not_true, Bool.false_eq_true, ite_false]
  rw [hs]
  rfl

theorem compileWith_from_raw (options : LoweringOptions) (p : Program)
    (candidate : AllocationCandidate) (symbolic : BuildState) (image : Image)
    (hv : p.validate = .ok ()) (hc : check p candidate = .ok ())
    (he : EntryShape p)
    (hl : p.functions.any (fun fn => fn.locals.any (fun decl => decl.ty == .lane128)) = false)
    (hprep : p.functions.all (fun fn => Certificate.loopPreparationsSupported fn.body) = true)
    (hs : S4Homes.configuredProgram options p candidate = .ok symbolic)
    (hr : layoutSymbolic p candidate symbolic = .ok image)
    (ha : image.allocation = candidate) (hp : Encode.PlacementCheck p image) :
    (S4Homes.compiler options).compile_with p candidate = .ok image := by
  have emitted : S4Homes.emitImage options p candidate = .ok image := by
    rw [S4Homes.emitImage, emitImageRaw_lowered options p candidate symbolic he hl hprep hs, hr]
    exact checkedImage_of_placement p image hp
  change Encode.compileWith check (S4Homes.emitImage options) p candidate = .ok image
  unfold Encode.compileWith
  rw [hv]
  simp only [hc, bind, Except.bind]
  rw [emitted]
  simp only [bind, Except.bind]
  rw [withAllocation_eq image candidate ha]
  exact checkedImage_of_placement p image hp

#print axioms compileWith_from_raw
end Validator.Lower.FragmentV1.S4Homes.R1
