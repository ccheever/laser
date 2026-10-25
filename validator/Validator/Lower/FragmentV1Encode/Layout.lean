import Validator.Lower.FragmentV1Encode.Placement

/-!
[inferred] Two passes: first assign byte offsets without encoding, then resolve
PC-relative references and encode. Pools follow the entire code prefix.
-- @ref LLP 0002.003#34-producers — fixed-size instructions, independent literal placement.
-/
namespace Validator.Lower.FragmentV1.Encode
open Arm64 Showcase.FragmentV1

abbrev LabelMap := List (Label × Nat)

private def insertLabel (labels : LabelMap) (name : Label) (offset : Nat) :
    Except CompileError LabelMap :=
  if labels.any (fun pair => pair.1 == name) then .error (.layout s!"duplicate label {name}")
  else .ok (labels ++ [(name, offset)])

/-- Pass one rejects duplicates; a label has the offset of the following word.
The returned size excludes every label and includes exactly four bytes per instruction. -/
def firstPass : List Item → Nat → LabelMap → Except CompileError (LabelMap × Nat)
  | [], pc, labels => .ok (labels, pc)
  | .label name :: rest, pc, labels => do
    firstPass rest pc (← insertLabel labels name pc)
  | _ :: rest, pc, labels =>
    if pc + 4 ≤ 2^32 then firstPass rest (pc+4) labels
    else .error (.layout "code exceeds 32-bit image extent")

private def padding (offset alignment : Nat) : Nat :=
  (alignment - offset % alignment) % alignment

structure Pools where
  offsets : List FragmentV1Machine.PoolOffset
  bytes : List Byte
  deriving Repr

/-- Align each pool using its declared alignment. The final partial word is
zero-filled by `packWords`, so all padding is part of `Image.words`. -/
def placePools : List Constant → Nat → Except CompileError Pools
  | [], _ => .ok ⟨[], []⟩
  | pool :: rest, offset => do
    if pool.alignment == 0 || pool.bytes.isEmpty then
      .error (.layout s!"invalid pool {pool.name}: empty or zero alignment")
    else do
      let pad := padding offset pool.alignment
      let start := offset + pad
      if start + pool.bytes.length > 2^32 then .error (.layout "pool exceeds image extent")
      else do
        let tail ← placePools rest (start + pool.bytes.length)
        return ⟨⟨pool.name, start, pool.bytes.length⟩ :: tail.offsets,
          List.replicate pad 0 ++ pool.bytes ++ tail.bytes⟩

private def pack (a b c d : Byte) : BitVec 32 := d ++ c ++ b ++ a

/-- Little-endian serialization, with zero padding only in the final word. -/
def packWords : List Byte → List (BitVec 32)
  | [] => []
  | [a] => [pack a 0 0 0]
  | [a, b] => [pack a b 0 0]
  | [a, b, c] => [pack a b c 0]
  | a :: b :: c :: d :: rest => pack a b c d :: packWords rest

private def lookup (labels : LabelMap) (name : Label) : Except CompileError Nat :=
  match labels.lookup name with
  | some offset => .ok offset
  | none => .error (.layout s!"undefined label {name}")

private def relative (labels : LabelMap) (pc : Nat) (target : Label) : Except CompileError Addr := do
  let offset ← lookup labels target
  return BitVec.ofInt 64 (Int.ofNat offset - Int.ofNat pc)

/-- Branch labels must denote code. ADR may additionally denote a pool.
The instruction PC, rather than its successor, is the displacement origin. -/
def resolve (codeLabels allLabels : LabelMap) (pc : Nat) : Item → Except CompileError (Option Instr)
  | .label _ => .ok none
  | .instruction i => .ok (some i)
  | .branch link target => do return some (.branch link (← relative codeLabels pc target))
  | .branchCond c target => do return some (.branchCond c (← relative codeLabels pc target))
  | .compareBranch w nz r target => do return some (.compareBranch w nz r (← relative codeLabels pc target))
  | .adr r target => do return some (.adr false r (← relative allLabels pc target))

/-- Pass two keeps decoded intentions beside their checked words. -/
def secondPass (codeLabels allLabels : LabelMap) :
    List Item → Nat → Except CompileError (List Instr × List (BitVec 32))
  | [], _ => .ok ([], [])
  | item :: rest, pc => do
    match ← resolve codeLabels allLabels pc item with
    | none => secondPass codeLabels allLabels rest pc
    | some instruction => do
      let word ← checkedEncode instruction
      let (instructions, words) ← secondPass codeLabels allLabels rest (pc+4)
      return (instruction :: instructions, word :: words)

/-- Construction is exposed for diagnostics/tests. Consumers should use `layout`,
which additionally validates the frozen `ImagePlacement` contract. -/
def layoutRaw (request : LayoutRequest) : Except CompileError Image := do
  let (codeLabels, codeBytes) ← firstPass request.items 0 []
  let pools ← placePools request.program.constants codeBytes
  let mut allLabels := codeLabels
  for pool in pools.offsets do
    allLabels ← insertLabel allLabels pool.name pool.offset
  let entry ← lookup codeLabels request.entry
  let (instructions, code) ← secondPass codeLabels allLabels request.items 0
  let words := code ++ packWords pools.bytes
  return {
    words := words, entryOffset := entry,
    codeBitmap := List.replicate code.length true ++ List.replicate (words.length-code.length) false,
    poolOffsets := pools.offsets, codeWords := code.length,
    frameBytes := request.program.entry.frameBytes, frameAlign := 16,
    allocation := request.allocation, nodes := request.nodes, calls := request.calls,
    intentions := instructions }

def layout (request : LayoutRequest) : Except CompileError Image := do
  checkedImage request.program (← layoutRaw request)

theorem layout_sound (request : LayoutRequest) (image : Image)
    (h : layout request = .ok image) : ImagePlacement request.program image := by
  unfold layout at h
  cases he : layoutRaw request with
  | error e => simp [he, bind, Except.bind] at h
  | ok raw => exact checkedImage_sound request.program raw image (by simpa [he, bind, Except.bind] using h)

def operations : Operations := ⟨checkedEncode, layout⟩

#print axioms layout_sound
end Validator.Lower.FragmentV1.Encode
