import S4Homes.Compiler

/-!
[inferred] Invert the executable S4 checks without importing S3's different
lowering certificate. These are static compiler facts, not simulation premises.
-- @ref LLP 0002.003#118-s4-the-route — retain the checked compiler boundary.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4
open Showcase.FragmentV1
set_option Elab.async false

theorem checkedImage_eq (p : Program) (raw image : Image)
    (h : Encode.checkedImage p raw = .ok image) : image = raw := by
  unfold Encode.checkedImage at h
  split at h <;> simp_all

theorem compiled_raw (p : Program) (candidate : AllocationCandidate) (image : Image)
    (compiled : (compiler nozeroWide).compile_with p candidate = .ok image) :
    ∃ raw, emitImageRaw nozeroWide p candidate = .ok raw ∧
      image = {raw with allocation := candidate} := by
  change Encode.compileWith FragmentV1Alloc.check (emitImage nozeroWide) p candidate = .ok image at compiled
  unfold Encode.compileWith at compiled
  cases hv : p.validate with
  | error message => simp [hv] at compiled
  | ok unit =>
    cases unit
    simp only [hv] at compiled
    cases hc : FragmentV1Alloc.check p candidate with
    | error e => simp [hc, bind, Except.bind] at compiled
    | ok unit =>
      cases unit
      cases he : emitImageRaw nozeroWide p candidate with
      | error e => simp [emitImage, hc, he, bind, Except.bind] at compiled
      | ok raw =>
        cases hi : Encode.checkedImage p raw with
        | error e => simp [emitImage, hc, he, hi, bind, Except.bind] at compiled
        | ok emitted =>
          have same := checkedImage_eq p raw emitted hi
          subst emitted
          have checked : Encode.checkedImage p {raw with allocation := candidate} = .ok image := by
            simpa only [emitImage, hc, he, hi, bind, Except.bind] using compiled
          exact ⟨raw, rfl, checkedImage_eq p _ _ checked⟩

theorem compiled_shape (p : Program) (candidate : AllocationCandidate) (image : Image)
    (compiled : (compiler nozeroWide).compile_with p candidate = .ok image) :
    EntryShape p ∧
      p.functions.any (fun fn => fn.locals.any (fun decl => decl.ty == .lane128)) = false := by
  obtain ⟨raw, hr, _⟩ := compiled_raw p candidate image compiled
  unfold emitImageRaw at hr
  cases hd : decide (EntryShape p) with
  | false => simp [hd, bind, Except.bind, throw, MonadExceptOf.throw] at hr
  | true =>
    cases hl : p.functions.any (fun fn => fn.locals.any (fun decl => decl.ty == .lane128)) with
    | true => simp [hd, hl, bind, Except.bind, throw, MonadExceptOf.throw] at hr
    | false => exact ⟨of_decide_eq_true hd, rfl⟩

#print axioms compiled_raw
#print axioms compiled_shape
end Validator.Lower.FragmentV1.S4Homes.R4
