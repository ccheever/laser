import Layout.Certificate

-- @ref LLP 0002.003#34-producers — [inferred] validate words, not assembly text or profile frequencies.
namespace Layout
open Validator Arm64

def ordinary : Instr → Bool
  | .adr .. | .literal .. | .branch .. | .branchCond ..
  | .compareBranch .. | .testBranch .. | .branchReg .. => false
  | _ => true

def conditional : Instr → Bool
  | .branchCond .. | .compareBranch .. | .testBranch .. => true
  | _ => false

def target (pc : Nat) (off : BitVec 64) : Nat :=
  (BitVec.ofNat 64 pc + off).toNat

def codeTarget (c : Certificate) (oldPC newPC : Nat) (a b : BitVec 64) : Bool :=
  c.isLeader (target oldPC a) && c.relocate (target oldPC a) == some (target newPC b)

def dataTarget (c : Certificate) (old new : Array (BitVec 32))
    (oldPC newPC : Nat) (a b : BitVec 64) : Bool :=
  let src := target oldPC a
  let dst := target newPC b
  4*c.oldCodeWords ≤ src && src < 4*old.size &&
  4*c.newCodeWords ≤ dst && dst < 4*new.size && c.relocate src == some dst

def instruction (c : Certificate) (old new : Array (BitVec 32))
    (oldWord newWord : Nat) : Bool :=
  match old[oldWord]?, new[newWord]? with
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
      rd == rd' && dataTarget c old new (4*oldWord) (4*newWord) off off'
    | some (.literal vec rt off), some (.literal vec' rt' off') =>
      vec == vec' && rt == rt' &&
      target (4*oldWord) off + (if vec then 16 else 8) ≤ 4*old.size &&
      target (4*newWord) off' + (if vec' then 16 else 8) ≤ 4*new.size &&
      dataTarget c old new (4*oldWord) (4*newWord) off off'
    | some (.branchReg 30 true), some (.branchReg 30 true) => true
    | some i, some _ => ordinary i && a == b
    | _, _ => false
  | _, _ => false

def fallthrough (c : Certificate) (oldEnd newEnd : Nat) : Bool :=
  c.isLeader (4*oldEnd) && c.relocate (4*oldEnd) == some (4*newEnd)

def jumpTo (new : Array (BitVec 32)) (word : Nat) (dst : Nat) : Bool :=
  match new[word]?.bind decode with
  | some (.branch false off) => target (4*word) off == dst
  | _ => false

def complement (c : Certificate) (old new : Array (BitVec 32))
    (oldWord newWord : Nat) : Bool :=
  let oldPC := 4*oldWord
  let newPC := 4*newWord
  let checkEdges := fun off off' =>
    c.isLeader (target oldPC off) &&
    c.relocate (target oldPC off) == some (newPC+4) &&
    c.isLeader (oldPC+4) && c.relocate (oldPC+4) == some (target newPC off')
  match old[oldWord]?.bind decode, new[newWord]?.bind decode with
  | some (.branchCond cond off), some (.branchCond cond' off') =>
    cond.toNat < 14 && cond' == cond ^^^ 1 && checkEdges off off'
  | some (.compareBranch w nz rt off), some (.compareBranch w' nz' rt' off') =>
    w == w' && nz' == !nz && rt == rt' && checkEdges off off'
  | some (.testBranch nz rt bit off), some (.testBranch nz' rt' bit' off') =>
    nz' == !nz && rt == rt' && bit == bit' && checkEdges off off'
  | _, _ => false

def body (c : Certificate) (old new : Array (BitVec 32)) (b : Block) : Bool :=
  (List.range (b.words-1)).all fun k =>
    match old[b.oldStart+k]?.bind decode with
    | some (.adr false ..) | some (.literal ..) =>
      instruction c old new (b.oldStart+k) (b.newStart+k)
    | some i => ordinary i && instruction c old new (b.oldStart+k) (b.newStart+k)
    | none => false

def block (c : Certificate) (old new : Array (BitVec 32)) (b : Block) : Bool :=
  let o := b.oldStart+b.words-1
  let n := b.newStart+b.words-1
  body c old new b &&
  match b.edit with
  | .deleteJump =>
    match old[o]?.bind decode with
    | some (.branch false off) =>
      c.isLeader (target (4*o) off) && c.relocate (target (4*o) off) == some (4*n)
    | _ => false
  | .complement => complement c old new o n
  | .insertJump =>
    match old[o]?.bind decode with
    | some i =>
      (ordinary i || conditional i ||
        match i with | .branch true .. | .adr false .. | .literal .. => true | _ => false) &&
      instruction c old new o n && c.isLeader (4*(o+1)) &&
      match c.relocate (4*(o+1)) with
      | some dst => jumpTo new (n+1) dst
      | none => false
    | none => false
  | .unchanged =>
    instruction c old new o n &&
    match old[o]?.bind decode with
    | some (.branch false ..) | some (.branchReg 30 true) => true
    | some _ => fallthrough c (o+1) (n+1)
    | none => false

def permutation (c : Certificate) : Bool :=
  c.order.size == c.blocks.size && c.positions.size == c.blocks.size &&
  (List.range c.blocks.size).all (fun i =>
    (c.positions[i]?.bind fun p => c.order[p]?) == some i) &&
  (List.range c.blocks.size).all (fun i =>
    (c.order[i]?.bind fun p => c.positions[p]?) == some i)

/-- A recursive scan exposes the same finite adjacency checks to the kernel.
Zero-sized new segments remain legal: deleting a lone jump creates one. -/
def chain (start size : Block → Nat) : Nat → List Block → Nat → Bool
  | cursor, [], finish => cursor == finish
  | cursor, b::bs, finish => start b == cursor && chain start size (cursor+size b) bs finish

def Certificate.physical (c : Certificate) : List Block :=
  c.order.toList.filterMap fun i => c.blocks[i]?

def partitions (c : Certificate) : Bool :=
  chain Block.oldStart Block.words 0 c.blocks.toList c.oldCodeWords &&
  c.blocks.all (fun b => b.words != 0) && !c.blocks.isEmpty && permutation c &&
  chain Block.newStart Block.newWords 0 c.physical c.newCodeWords

/-- A structural checker, not yet a proved semantic validator. In particular,
it does not establish address opacity for ADR results or saved return links. -/
def check (old new : Array (BitVec 32)) (c : Certificate) : Bool :=
  0 < c.oldCodeWords && 0 < c.newCodeWords &&
  c.oldCodeWords ≤ old.size && c.newCodeWords ≤ new.size &&
  4*old.size < 2^32 && 4*new.size < 2^32 &&
  partitions c && c.isLeader (4*c.oldEntry) &&
  c.relocate (4*c.oldEntry) == some (4*c.newEntry) &&
  old.toList.drop c.oldCodeWords == new.toList.drop c.newCodeWords &&
  c.blocks.all (block c old new)

end Layout
