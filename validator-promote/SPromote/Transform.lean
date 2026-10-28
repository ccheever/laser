import SPromote.Static

/-!
[inferred] Reconstruct the allocator's proposed machine image from typed source
instructions and proposed live data. This is candidate construction, not pass
soundness; the semantic checker and whole-image composition are separate.
-- @ref LLP 0002.003#34-producers — bind proof consumers to exact encoded candidate words.
-/
namespace SPromote.Transform
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc Static
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def rowAt (index : Nat) : Row := rows[index]?.getD ⟨index,[],[],[],[],[],false⟩

def crossing (index : Nat) : List Nat :=
  if isCall (sourceCode[index]?.getD (.branch false 0)) then
    let row := rowAt index
    row.out.filter (fun location => decide (100000 ≤ location) &&
      row.live.contains location && decide (plan location ≠ location))
  else []

def width (index : Nat) : Nat := 1+2*(crossing index).length

def positions : Array Nat :=
  ((List.range sourceCode.size).map width).scanl (·+·) 0 |>.toArray

def position (index : Nat) : Nat := positions[index]?.getD 0
def codeWords : Nat := position sourceCode.size

def bytePosition (oldByte : Nat) : Nat :=
  if oldByte < 4*sourceCode.size then 4*position (oldByte/4)+oldByte%4
  else 4*codeWords+(oldByte-4*sourceCode.size)

def displacement (oldIndex newIndex : Nat) (offset : BitVec 64) : BitVec 64 :=
  BitVec.ofNat 64 (bytePosition (BitVec.ofNat 64 (4*oldIndex)+offset).toNat) -
    BitVec.ofNat 64 (4*newIndex)

def relocate (oldIndex newIndex : Nat) : Arm64.Instr → Arm64.Instr
  | .branch link offset => .branch link (displacement oldIndex newIndex offset)
  | .branchCond condition offset => .branchCond condition (displacement oldIndex newIndex offset)
  | .compareBranch width nonzero rt offset => .compareBranch width nonzero rt (displacement oldIndex newIndex offset)
  | .testBranch nonzero rt bit offset => .testBranch nonzero rt bit (displacement oldIndex newIndex offset)
  | .adr false rd offset => .adr false rd (displacement oldIndex newIndex offset)
  | instruction => instruction

def move (destination source : Arm64.Reg) : Arm64.Instr :=
  .logical .x64 .orr false destination 31 (.shifted source .lsl 0)

def rewrite : Arm64.Instr → Arm64.Instr
  | .memory load .x rt 6 (.offset offset) =>
    let original := 100000+offset.toNat
    if plan original ≠ original then
      let allocated := BitVec.ofNat 5 (plan original)
      if load then move rt allocated else move allocated rt
    else .memory load .x rt 6 (.offset offset)
  | instruction => instruction

def spill (load : Bool) (location : Nat) : Arm64.Instr :=
  .memory load .x (BitVec.ofNat 5 (plan location)) 6 (.offset (BitVec.ofNat 64 (location-100000)))

def expansion (index : Nat) : List Arm64.Instr :=
  let saved := crossing index
  let instruction := rewrite (sourceCode[index]?.getD (.branch false 0))
  saved.map (spill false) ++
    [relocate index (position index+saved.length) instruction] ++ saved.map (spill true)

def instructions : List Arm64.Instr := (List.range sourceCode.size).flatMap expansion

def encoded : Except CompileError (List (BitVec 32)) := encodeInstructions instructions

end SPromote.Transform

namespace SPromote
open Validator Showcase.FragmentV1

structure PromotedImage extends FragmentV1Machine.Artifact where
  codeWords : Nat
  intentions : List Arm64.Instr

def proposedImage : PromotedImage := {
  words := (Transform.encoded.toOption.getD []) ++
    SInline.inlineRecipeImage.words.drop SInline.inlineRecipeImage.codeWords
  entryOffset := Transform.bytePosition SInline.inlineRecipeImage.entryOffset
  codeBitmap := List.replicate Transform.codeWords true ++
    List.replicate (SInline.inlineRecipeImage.words.length-SInline.inlineRecipeImage.codeWords) false
  poolOffsets := SInline.inlineRecipeImage.poolOffsets.map (fun pool =>
    {pool with offset := Transform.bytePosition pool.offset})
  codeWords := Transform.codeWords
  intentions := Transform.instructions }

end SPromote
