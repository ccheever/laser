import Validator.Lower.FragmentV1Alloc.Compiler

/-!
[inferred] Linear reflection supplies B1's exact placement predicate. The
executable compiler retains B1's checker; these lemmas avoid quadratic list
indexing when proving a closed image passes that checker.
-- @ref LLP 0002.003#34-producers — kernel-check every intended instruction and bitmap bit.
-/
namespace Validator.Lower.FragmentV1Alloc
open Showcase.FragmentV1 Lower.FragmentV1

def bitmapPrefix (count : Nat) : Nat → List Bool → Prop
  | _, [] => True
  | start, bit :: bits => bit = decide (start < count) ∧ bitmapPrefix count (start+1) bits

instance bitmapPrefixDecidable (count start : Nat) (bits : List Bool) :
    Decidable (bitmapPrefix count start bits) :=
  match bits with
  | [] => isTrue trivial
  | bit :: rest =>
    letI := bitmapPrefixDecidable count (start+1) rest
    inferInstanceAs (Decidable (bit = decide (start < count) ∧ bitmapPrefix count (start+1) rest))

theorem bitmapPrefix_get (count start : Nat) (bits : List Bool)
    (h : bitmapPrefix count start bits) (j : Nat) (hj : j < bits.length) :
    bits[j]? = some (decide (start+j < count)) := by
  induction bits generalizing start j with
  | nil => simp at hj
  | cons bit bits ih =>
    obtain ⟨head, tail⟩ := h
    cases j with
    | zero => simpa using congrArg some head
    | succ j =>
      have bound : j < bits.length := by simpa using hj
      simpa [Nat.add_assoc, Nat.add_comm, Nat.add_left_comm] using ih (start+1) tail j bound

def decodePrefix : List (BitVec 32) → List Arm64.Instr → Prop
  | _, [] => True
  | [], _ :: _ => False
  | word :: words, instruction :: instructions =>
    Arm64.decode word = some instruction ∧ decodePrefix words instructions

instance decodePrefixDecidable (words : List (BitVec 32)) (instructions : List Arm64.Instr) :
    Decidable (decodePrefix words instructions) :=
  match words, instructions with
  | [], [] => isTrue trivial
  | _ :: _, [] => isTrue trivial
  | [], _ :: _ => isFalse id
  | word :: words, instruction :: instructions =>
    letI := decodePrefixDecidable words instructions
    inferInstanceAs (Decidable (Arm64.decode word = some instruction ∧ decodePrefix words instructions))

theorem decodePrefix_get (words : List (BitVec 32)) (instructions : List Arm64.Instr)
    (h : decodePrefix words instructions) (j : Nat) (hj : j < instructions.length) :
    Arm64.decode (words[j]!) = some instructions[j] := by
  induction instructions generalizing words j with
  | nil => simp at hj
  | cons instruction instructions ih =>
    cases words with
    | nil => cases h
    | cons word words =>
      obtain ⟨head, tail⟩ := h
      cases j with
      | zero => simpa using head
      | succ j =>
        have bound : j < instructions.length := by simpa using hj
        simpa using ih words tail j bound

def FastPlacement (p : Program) (image : Image) : Prop :=
  Encode.CompatibleCheck p image ∧ image.codeWords = image.intentions.length ∧
  image.codeWords ≤ image.words.length ∧ image.frameBytes = p.entry.frameBytes ∧ image.frameAlign = 16 ∧
  bitmapPrefix image.codeWords 0 image.codeBitmap ∧ decodePrefix image.words image.intentions ∧
  (∀ node ∈ image.nodes, node.code.startByte % 4 = 0 ∧
    node.code.startByte + 4*node.code.wordLength ≤ 4*image.codeWords) ∧
  (∀ site ∈ image.calls, site.returnByte % 4 = 0 ∧ site.returnByte < 4*image.codeWords) ∧
  (∀ pool ∈ image.poolOffsets, 4*image.codeWords ≤ pool.offset) ∧
  (∀ instruction ∈ image.intentions, Encode.reserved instruction = true) ∧ Encode.PlacementLawsCheck image

instance (p : Program) (image : Image) : Decidable (FastPlacement p image) := by
  unfold FastPlacement
  infer_instance

theorem fastPlacement_check (p : Program) (image : Image) (h : FastPlacement p image) :
    Encode.PlacementCheck p image := by
  obtain ⟨hc, hi, hw, hf, ha, hb, hd, hn, hs, hp, hr, laws⟩ := h
  refine ⟨hc, hi, hw, hf, ha, ?_, ?_, hn, hs, hp, hr, laws⟩
  · intro j
    have bound : j.val < image.codeBitmap.length := by rw [hc.2.2.1]; exact j.isLt
    simpa using bitmapPrefix_get image.codeWords 0 image.codeBitmap hb j.val bound
  · intro j
    exact decodePrefix_get image.words image.intentions hd j.val j.isLt

theorem checkedImage_of_placement (p : Program) (image : Image)
    (h : Encode.PlacementCheck p image) : Encode.checkedImage p image = .ok image := by
  unfold Encode.checkedImage
  exact if_pos h

theorem withAllocation_eq (image : Image) (candidate : AllocationCandidate)
    (h : image.allocation = candidate) : { image with allocation := candidate } = image := by
  cases image
  cases h
  rfl

theorem compileWith_from_raw (p : Program) (candidate : AllocationCandidate)
    (symbolic : BuildState) (image : Image)
    (hv : p.validate = .ok ()) (hc : check p candidate = .ok ())
    (he : EntryShape p)
    (hl : p.functions.any (fun fn => fn.locals.any (fun decl => decl.ty == .lane128)) = false)
    (hs : lowerProgram p candidate = .ok symbolic)
    (hr : layoutSymbolic p candidate symbolic = .ok image)
    (ha : image.allocation = candidate) (hp : Encode.PlacementCheck p image) :
    Encode.compileWith check emitImage p candidate = .ok image := by
  rewrite [compileWith_checked p candidate hv hc]
  rewrite [emitImage, emitImageRaw_lowered p candidate symbolic he hl hs, hr]
  simp only [bind, Except.bind]
  rewrite [checkedImage_of_placement p image hp]
  simp only [bind, Except.bind]
  rewrite [withAllocation_eq image candidate ha]
  exact checkedImage_of_placement p image hp

#print axioms fastPlacement_check
end Validator.Lower.FragmentV1Alloc
