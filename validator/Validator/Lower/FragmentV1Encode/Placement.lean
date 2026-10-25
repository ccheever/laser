import Validator.Lower.FragmentV1Encode.Reserved

/-!
[inferred] Finite static validation reflects the exact frozen placement contract.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — all code, pools and padding belong to the checked image.
-/
namespace Validator.Lower.FragmentV1.Encode
open Arm64 Showcase.FragmentV1

/-- Finite form of `Compatible`; indexed quantifiers carry their bounds. -/
def CompatibleCheck (p : Program) (image : Image) : Prop :=
  0 < image.words.length ∧ 4*image.words.length ≤ 2^32 ∧
  image.codeBitmap.length = image.words.length ∧ image.entryOffset % 4 = 0 ∧
  image.codeBitmap[image.entryOffset/4]? = some true ∧
  image.poolOffsets.map (·.name) = p.constants.map (·.name) ∧
  ∀ pair ∈ image.poolOffsets.zip p.constants,
    pair.1.name = pair.2.name ∧ pair.1.bytes = pair.2.bytes.length ∧
    pair.1.offset + pair.1.bytes ≤ 4*image.words.length ∧
    pair.2.alignment > 0 ∧ pair.1.offset % pair.2.alignment = 0 ∧
    ∀ j : Fin pair.2.bytes.length,
      (image.words[(pair.1.offset+j.val)/4]?.getD 0).extractLsb'
        (8*((pair.1.offset+j.val)%4)) 8 = pair.2.bytes[j.val]!

instance (p : Program) (image : Image) : Decidable (CompatibleCheck p image) :=
  inferInstanceAs (Decidable (_ ∧ _ ∧ _ ∧ _ ∧ _ ∧ _ ∧ _))

/-- Finite remaining fields of the shared placement laws. -/
def PlacementLawsCheck (image : Image) : Prop :=
  0 < image.codeWords ∧
  (∀ off ∈ image.poolOffsets,
    off.offset < 4*image.words.length ∧ off.offset+off.bytes ≤ 4*image.words.length) ∧
  image.poolOffsets.Pairwise (fun a b =>
    a.offset+a.bytes ≤ b.offset ∨ b.offset+b.bytes ≤ a.offset)

instance (image : Image) : Decidable (PlacementLawsCheck image) :=
  inferInstanceAs (Decidable (_ ∧ _ ∧ _))

def PlacementCheck (p : Program) (image : Image) : Prop :=
  CompatibleCheck p image ∧ image.codeWords = image.intentions.length ∧
  image.codeWords ≤ image.words.length ∧ image.frameBytes = p.entry.frameBytes ∧ image.frameAlign = 16 ∧
  (∀ j : Fin image.words.length, image.codeBitmap[j.val]? = some (decide (j.val < image.codeWords))) ∧
  (∀ j : Fin image.intentions.length, Arm64.decode (image.words[j.val]!) = some image.intentions[j.val]) ∧
  (∀ node ∈ image.nodes, node.code.startByte % 4 = 0 ∧
    node.code.startByte + 4*node.code.wordLength ≤ 4*image.codeWords) ∧
  (∀ site ∈ image.calls, site.returnByte % 4 = 0 ∧ site.returnByte < 4*image.codeWords) ∧
  (∀ pool ∈ image.poolOffsets, 4*image.codeWords ≤ pool.offset) ∧
  (∀ instruction ∈ image.intentions, reserved instruction = true) ∧ PlacementLawsCheck image

instance (p : Program) (image : Image) : Decidable (PlacementCheck p image) :=
  inferInstanceAs (Decidable (_ ∧ _ ∧ _ ∧ _ ∧ _ ∧ _ ∧ _ ∧ _ ∧ _ ∧ _ ∧ _ ∧ _))

theorem placementCheck_sound (p : Program) (image : Image) (h : PlacementCheck p image) :
    ImagePlacement p image := by
  rcases h with ⟨hc, hi, hw, hf, ha, hb, hd, hn, hs, hp, hr, laws⟩
  have shared : FragmentV1Machine.PlacementLaws image.toArtifact image.codeWords := {
    codeNonempty := laws.1
    codeBound := hw
    bitmap := fun j hj => hb ⟨j,hj⟩
    pools := fun off hm => ⟨hp off hm, laws.2.1 off hm⟩
    disjoint := laws.2.2 }
  refine ⟨?_, hi, hw, hf, ha, ?_, ?_, hn, hs, hp, ?_, shared⟩
  · rcases hc with ⟨h1, h2, h3, h4, h5, h6, pools⟩
    refine ⟨h1, h2, h3, h4, h5, h6, ?_, image.codeWords, shared⟩
    intro pair member
    obtain ⟨hname, hbytes, hext, halign, hoff, hdata⟩ := pools pair member
    exact ⟨hname, hbytes, hext, halign, hoff, fun j hj => hdata ⟨j, hj⟩⟩
  · intro j hj; exact hb ⟨j, hj⟩
  · intro j hj; exact hd ⟨j, hj⟩
  · intro instruction member; exact reserved_sound instruction (hr instruction member)

/-- Validation is separate from construction, so the proof also protects callers
who supply their own nodes, call boundaries or image-producing code. -/
def checkedImage (p : Program) (image : Image) : Except CompileError Image :=
  if PlacementCheck p image then .ok image else .error (.layout "image placement check failed")

theorem checkedImage_sound (p : Program) (candidate image : Image)
    (h : checkedImage p candidate = .ok image) : ImagePlacement p image := by
  unfold checkedImage at h
  split at h
  · cases h; exact placementCheck_sound p candidate (by assumption)
  · cases h

/-- Wrap an untrusted allocator/emitter with the frozen static checks. Lane B2
supplies its executable allocation checker and proof; there is no fallback image. -/
def compileWith (check : Program → AllocationCandidate → Except CompileError Unit)
    (emit : Program → AllocationCandidate → Except CompileError Image)
    (p : Program) (candidate : AllocationCandidate) : Except CompileError Image := do
  match p.validate with
  | .error message => .error (.invalidProgram message)
  | .ok () => do
    check p candidate
    let image ← emit p candidate
    checkedImage p { image with allocation := candidate }

def compiler (check : Program → AllocationCandidate → Except CompileError Unit)
    (allocate : Program → Except CompileError AllocationCandidate)
    (emit : Program → AllocationCandidate → Except CompileError Image) : Compiler where
  compile p := do compileWith check emit p (← allocate p)
  compile_with := compileWith check emit
  check := check
  checkedEncode := checkedEncode

theorem PlacementSound (check : Program → AllocationCandidate → Except CompileError Unit)
    (allocate : Program → Except CompileError AllocationCandidate)
    (emit : Program → AllocationCandidate → Except CompileError Image) :
    FragmentV1.PlacementSound (compiler check allocate emit) := by
  constructor
  · intro p candidate image h
    change compileWith check emit p candidate = .ok image at h
    unfold compileWith at h
    cases hv : p.validate with
    | error message => simp [hv] at h
    | ok unit =>
      cases unit
      simp only [hv] at h
      cases hcheck : check p candidate with
      | error e => simp [hcheck, bind, Except.bind] at h
      | ok unit =>
        cases unit
        cases he : emit p candidate with
        | error e => simp [hcheck, he, bind, Except.bind] at h
        | ok raw =>
          simp only [hcheck, he, bind, Except.bind] at h
          have hp := checkedImage_sound p { raw with allocation := candidate } image h
          have eq : image = { raw with allocation := candidate } := by
            unfold checkedImage at h
            split at h <;> simp_all
          exact ⟨rfl, hcheck, by rw [eq], hp⟩
  · intro p image h
    change (do compileWith check emit p (← allocate p)) = .ok image at h
    cases ha : allocate p with
    | error e => simp [ha, bind, Except.bind] at h
    | ok candidate => exact ⟨candidate, by simpa [ha, compiler, bind, Except.bind] using h⟩

#print axioms placementCheck_sound
#print axioms PlacementSound
end Validator.Lower.FragmentV1.Encode
