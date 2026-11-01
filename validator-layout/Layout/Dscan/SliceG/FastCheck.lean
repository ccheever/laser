import Layout.Dscan.SliceG.Getters

/-! [inferred] The local checker parameterized by word reads and sizes.
The literal-array and chunk views are proved equal before finite checking.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — optimization preserves the frozen acceptance predicate.
-/
namespace Layout.Dscan.SliceG
open Validator Arm64
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

structure WordView where
  oldRead : Nat → Option (BitVec 32)
  newRead : Nat → Option (BitVec 32)
  oldSize : Nat
  newSize : Nat

def arrayView : WordView := ⟨fun i => oldWords[i]?, fun i => words[i]?, oldWords.size, words.size⟩
def fastView : WordView := ⟨oldRead, newRead, 6105, 5948⟩

theorem views_eq : arrayView = fastView := by
  have oldEq : (fun i => oldWords[i]?) = oldRead := funext old_read
  have newEq : (fun i => words[i]?) = newRead := funext new_read
  simp only [arrayView,fastView,oldEq,newEq,old_word_count,word_count]

def dataTargetWith (v : WordView) (c : Certificate)
    (oldPC newPC : Nat) (a b : BitVec 64) : Bool :=
  let src := target oldPC a
  let dst := target newPC b
  4*c.oldCodeWords ≤ src && src < 4*v.oldSize &&
  4*c.newCodeWords ≤ dst && dst < 4*v.newSize && c.relocate src == some dst

def instructionWith (v : WordView) (c : Certificate)
    (oldWord newWord : Nat) : Bool :=
  match (v.oldRead (oldWord)), (v.newRead (newWord)) with
  | some a, some b =>
    match decode a, decode b with
    | some (.branch link off), some (.branch link' off') =>
      link == link' && codeTarget c (4*oldWord) (4*newWord) off off'
    | some (.branchCond cond off), some (.branchCond cond' off') =>
      cond == cond' && codeTarget c (4*oldWord) (4*newWord) off off'
    | some (.compareBranch w nz rt off), some (.compareBranch w' nz' rt' off') =>
      w == w' && nz == nz' && rt == rt' && codeTarget c (4*oldWord) (4*newWord) off off'
    | some (.testBranch nz rt bit off), some (.testBranch nz' rt' bit' off') =>
      nz == nz' && rt == rt' && bit == bit' && codeTarget c (4*oldWord) (4*newWord) off off'
    | some (.adr false rd off), some (.adr false rd' off') =>
      rd == rd' && dataTargetWith v c (4*oldWord) (4*newWord) off off'
    | some (.literal vec rt off), some (.literal vec' rt' off') =>
      vec == vec' && rt == rt' &&
      target (4*oldWord) off + (if vec then 16 else 8) ≤ 4*v.oldSize &&
      target (4*newWord) off' + (if vec' then 16 else 8) ≤ 4*v.newSize &&
      dataTargetWith v c (4*oldWord) (4*newWord) off off'
    | some (.branchReg 30 true), some (.branchReg 30 true) => true
    | some i, some _ => ordinary i && a == b
    | _, _ => false
  | _, _ => false

def jumpWith (v : WordView) (word : Nat) (dst : Nat) : Bool :=
  match (v.newRead (word)).bind decode with
  | some (.branch false off) => target (4*word) off == dst
  | _ => false

def complementWith (v : WordView) (c : Certificate)
    (oldWord newWord : Nat) : Bool :=
  let oldPC := 4*oldWord
  let newPC := 4*newWord
  let checkEdges := fun off off' =>
    c.isLeader (target oldPC off) &&
    c.relocate (target oldPC off) == some (newPC+4) &&
    c.isLeader (oldPC+4) && c.relocate (oldPC+4) == some (target newPC off')
  match (v.oldRead (oldWord)).bind decode, (v.newRead (newWord)).bind decode with
  | some (.branchCond cond off), some (.branchCond cond' off') =>
    cond.toNat < 14 && cond' == cond ^^^ 1 && checkEdges off off'
  | some (.compareBranch w nz rt off), some (.compareBranch w' nz' rt' off') =>
    w == w' && nz' == !nz && rt == rt' && checkEdges off off'
  | some (.testBranch nz rt bit off), some (.testBranch nz' rt' bit' off') =>
    nz' == !nz && rt == rt' && bit == bit' && checkEdges off off'
  | _, _ => false

def bodyWith (v : WordView) (c : Certificate) (b : Block) : Bool :=
  (List.range (b.words-1)).all fun k =>
    match (v.oldRead (b.oldStart+k)).bind decode with
    | some (.adr false ..) | some (.literal ..) =>
      instructionWith v c (b.oldStart+k) (b.newStart+k)
    | some i => ordinary i && instructionWith v c (b.oldStart+k) (b.newStart+k)
    | none => false

def blockWith (v : WordView) (c : Certificate) (b : Block) : Bool :=
  let o := b.oldStart+b.words-1
  let n := b.newStart+b.words-1
  bodyWith v c b &&
  match b.edit with
  | .deleteJump =>
    match (v.oldRead (o)).bind decode with
    | some (.branch false off) =>
      c.isLeader (target (4*o) off) && c.relocate (target (4*o) off) == some (4*n)
    | _ => false
  | .complement => complementWith v c o n
  | .insertJump =>
    match (v.oldRead (o)).bind decode with
    | some i =>
      (ordinary i || conditional i ||
        match i with | .branch true .. | .adr false .. | .literal .. => true | _ => false) &&
      instructionWith v c o n && c.isLeader (4*(o+1)) &&
      match c.relocate (4*(o+1)) with
      | some dst => jumpWith v (n+1) dst
      | none => false
    | none => false
  | .unchanged =>
    instructionWith v c o n &&
    match (v.oldRead (o)).bind decode with
    | some (.branch false ..) | some (.branchReg 30 true) => true
    | some _ => fallthrough c (o+1) (n+1)
    | none => false

def opaqueWith (v : WordView) (b : Block) : Bool :=
  decide (b.edit = .unchanged) && (List.range b.words).all fun k =>
    match v.oldRead (b.oldStart+k), v.newRead (b.newStart+k) with
    | some a, some z => a == z && decide (decode a = none)
    | _, _ => false

theorem block_array (c : Certificate) (b : Block) :
    block c oldWords words b = blockWith arrayView c b := rfl

theorem opaque_array (b : Block) :
    opaqueBlock oldWords words b = opaqueWith arrayView b := rfl

def accepted (b : Block) : Bool := blockWith fastView map b || opaqueWith fastView b

theorem accepted_eq (b : Block) :
    (block map oldWords words b || opaqueBlock oldWords words b) = accepted b := by
  change (blockWith arrayView map b || opaqueWith arrayView b) = _
  rw [views_eq]
  rfl

#print axioms accepted_eq
end Layout.Dscan.SliceG
