import Layout.Dscan.SliceG.Hint

/-! [inferred] The same local rules with an extensionally equal map lookup.
No rule changes: block_real is a definitional equality.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — avoid repeated search normalization while proving the frozen check.
-/
namespace Layout.Dscan.SliceG
open Validator Arm64
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

structure MapRead where
  leader : Nat → Bool
  relocate : Nat → Option Nat

def actualMap (c : Certificate) : MapRead := ⟨c.isLeader,c.relocate⟩
def quickMap (c : Certificate) (hint : Nat → Nat) : MapRead :=
  ⟨cachedLeader c hint,cachedRelocate c hint⟩

theorem quickMap_eq (c : Certificate) (hint : Nat → Nat)
    (oldChain : chain Block.oldStart Block.words 0 c.blocks.toList c.oldCodeWords = true) :
    quickMap c hint = actualMap c := by
  have leader := funext (cachedLeader_eq c hint)
  have relocate := funext (cachedRelocate_eq c hint oldChain)
  simp only [quickMap,actualMap,leader,relocate]

def codeTargetVia (m : MapRead) (oldPC newPC : Nat) (a b : BitVec 64) : Bool :=
  m.leader (target oldPC a) && m.relocate (target oldPC a) == some (target newPC b)

def fallthroughVia (m : MapRead) (oldEnd newEnd : Nat) : Bool :=
  m.leader (4*oldEnd) && m.relocate (4*oldEnd) == some (4*newEnd)

def dataTargetVia (m : MapRead) (v : WordView) (c : Certificate)
    (oldPC newPC : Nat) (a b : BitVec 64) : Bool :=
  let src := target oldPC a
  let dst := target newPC b
  4*c.oldCodeWords ≤ src && src < 4*v.oldSize &&
  4*c.newCodeWords ≤ dst && dst < 4*v.newSize && m.relocate src == some dst

def instructionVia (m : MapRead) (v : WordView) (c : Certificate)
    (oldWord newWord : Nat) : Bool :=
  match (v.oldRead (oldWord)), (v.newRead (newWord)) with
  | some a, some b =>
    match decode a, decode b with
    | some (.branch link off), some (.branch link' off') =>
      link == link' && codeTargetVia m (4*oldWord) (4*newWord) off off'
    | some (.branchCond cond off), some (.branchCond cond' off') =>
      cond == cond' && codeTargetVia m (4*oldWord) (4*newWord) off off'
    | some (.compareBranch w nz rt off), some (.compareBranch w' nz' rt' off') =>
      w == w' && nz == nz' && rt == rt' && codeTargetVia m (4*oldWord) (4*newWord) off off'
    | some (.testBranch nz rt bit off), some (.testBranch nz' rt' bit' off') =>
      nz == nz' && rt == rt' && bit == bit' && codeTargetVia m (4*oldWord) (4*newWord) off off'
    | some (.adr false rd off), some (.adr false rd' off') =>
      rd == rd' && dataTargetVia m v c (4*oldWord) (4*newWord) off off'
    | some (.literal vec rt off), some (.literal vec' rt' off') =>
      vec == vec' && rt == rt' &&
      target (4*oldWord) off + (if vec then 16 else 8) ≤ 4*v.oldSize &&
      target (4*newWord) off' + (if vec' then 16 else 8) ≤ 4*v.newSize &&
      dataTargetVia m v c (4*oldWord) (4*newWord) off off'
    | some (.branchReg 30 true), some (.branchReg 30 true) => true
    | some i, some _ => ordinary i && a == b
    | _, _ => false
  | _, _ => false

def jumpVia (v : WordView) (word : Nat) (dst : Nat) : Bool :=
  match (v.newRead (word)).bind decode with
  | some (.branch false off) => target (4*word) off == dst
  | _ => false

def complementVia (m : MapRead) (v : WordView) (_c : Certificate)
    (oldWord newWord : Nat) : Bool :=
  let oldPC := 4*oldWord
  let newPC := 4*newWord
  let checkEdges := fun off off' =>
    m.leader (target oldPC off) &&
    m.relocate (target oldPC off) == some (newPC+4) &&
    m.leader (oldPC+4) && m.relocate (oldPC+4) == some (target newPC off')
  match (v.oldRead (oldWord)).bind decode, (v.newRead (newWord)).bind decode with
  | some (.branchCond cond off), some (.branchCond cond' off') =>
    cond.toNat < 14 && cond' == cond ^^^ 1 && checkEdges off off'
  | some (.compareBranch w nz rt off), some (.compareBranch w' nz' rt' off') =>
    w == w' && nz' == !nz && rt == rt' && checkEdges off off'
  | some (.testBranch nz rt bit off), some (.testBranch nz' rt' bit' off') =>
    nz' == !nz && rt == rt' && bit == bit' && checkEdges off off'
  | _, _ => false

def bodyVia (m : MapRead) (v : WordView) (c : Certificate) (b : Block) : Bool :=
  (List.range (b.words-1)).all fun k =>
    match (v.oldRead (b.oldStart+k)).bind decode with
    | some (.adr false ..) | some (.literal ..) =>
      instructionVia m v c (b.oldStart+k) (b.newStart+k)
    | some i => ordinary i && instructionVia m v c (b.oldStart+k) (b.newStart+k)
    | none => false

def blockVia (m : MapRead) (v : WordView) (c : Certificate) (b : Block) : Bool :=
  let o := b.oldStart+b.words-1
  let n := b.newStart+b.words-1
  bodyVia m v c b &&
  match b.edit with
  | .deleteJump =>
    match (v.oldRead (o)).bind decode with
    | some (.branch false off) =>
      m.leader (target (4*o) off) && m.relocate (target (4*o) off) == some (4*n)
    | _ => false
  | .complement => complementVia m v c o n
  | .insertJump =>
    match (v.oldRead (o)).bind decode with
    | some i =>
      (ordinary i || conditional i ||
        match i with | .branch true .. | .adr false .. | .literal .. => true | _ => false) &&
      instructionVia m v c o n && m.leader (4*(o+1)) &&
      match m.relocate (4*(o+1)) with
      | some dst => jumpVia v (n+1) dst
      | none => false
    | none => false
  | .unchanged =>
    instructionVia m v c o n &&
    match (v.oldRead (o)).bind decode with
    | some (.branch false ..) | some (.branchReg 30 true) => true
    | some _ => fallthroughVia m (o+1) (n+1)
    | none => false

theorem block_real (v : WordView) (c : Certificate) (b : Block) :
    blockVia (actualMap c) v c b = blockWith v c b := rfl

def searchedAccepted (b : Block) : Bool :=
  blockVia (quickMap map blockHint) pinnedView map b || opaqueWith pinnedView b

theorem searched_eq (b : Block) : accepted b = searchedAccepted b := by
  have equal := (quickMap_eq map blockHint old_chain).symm
  exact (pinned_accepted_eq b).trans
    (congrArg (fun m => blockVia m pinnedView map b || opaqueWith pinnedView b) equal)

#print axioms searched_eq
end Layout.Dscan.SliceG
