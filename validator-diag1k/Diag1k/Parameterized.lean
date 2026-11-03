import Diag1k.FrozenForms
import Layout.Dscan.SliceG.Searched

-- @ref LLP 0010.002#2-choices — abstract the decoder before instantiating its fixed-inventory implementation.
namespace Diag1k.Parameterized
open Validator Arm64 Layout Layout.Dscan.SliceG Diag1k.FrozenForms
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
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

def instructionVia (decoder : BitVec 32 → Option Instr) (m : MapRead) (v : WordView) (c : Certificate)
    (oldWord newWord : Nat) : Bool :=
  match (v.oldRead (oldWord)), (v.newRead (newWord)) with
  | some a, some b =>
    match decoder a, decoder b with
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

def jumpVia (decoder : BitVec 32 → Option Instr) (v : WordView) (word : Nat) (dst : Nat) : Bool :=
  match (v.newRead (word)).bind decoder with
  | some (.branch false off) => target (4*word) off == dst
  | _ => false

def complementVia (decoder : BitVec 32 → Option Instr) (m : MapRead) (v : WordView) (_c : Certificate)
    (oldWord newWord : Nat) : Bool :=
  let oldPC := 4*oldWord
  let newPC := 4*newWord
  let checkEdges := fun off off' =>
    m.leader (target oldPC off) &&
    m.relocate (target oldPC off) == some (newPC+4) &&
    m.leader (oldPC+4) && m.relocate (oldPC+4) == some (target newPC off')
  match (v.oldRead (oldWord)).bind decoder, (v.newRead (newWord)).bind decoder with
  | some (.branchCond cond off), some (.branchCond cond' off') =>
    cond.toNat < 14 && cond' == cond ^^^ 1 && checkEdges off off'
  | some (.compareBranch w nz rt off), some (.compareBranch w' nz' rt' off') =>
    w == w' && nz' == !nz && rt == rt' && checkEdges off off'
  | some (.testBranch nz rt bit off), some (.testBranch nz' rt' bit' off') =>
    nz' == !nz && rt == rt' && bit == bit' && checkEdges off off'
  | _, _ => false

def bodyVia (decoder : BitVec 32 → Option Instr) (m : MapRead) (v : WordView) (c : Certificate) (b : Block) : Bool :=
  (List.range (b.words-1)).all fun k =>
    match (v.oldRead (b.oldStart+k)).bind decoder with
    | some (.adr false ..) | some (.literal ..) =>
      instructionVia decoder m v c (b.oldStart+k) (b.newStart+k)
    | some i => ordinary i && instructionVia decoder m v c (b.oldStart+k) (b.newStart+k)
    | none => false

def blockVia (decoder : BitVec 32 → Option Instr) (m : MapRead) (v : WordView) (c : Certificate) (b : Block) : Bool :=
  let o := b.oldStart+b.words-1
  let n := b.newStart+b.words-1
  bodyVia decoder m v c b &&
  match b.edit with
  | .deleteJump =>
    match (v.oldRead (o)).bind decoder with
    | some (.branch false off) =>
      m.leader (target (4*o) off) && m.relocate (target (4*o) off) == some (4*n)
    | _ => false
  | .complement => complementVia decoder m v c o n
  | .insertJump =>
    match (v.oldRead (o)).bind decoder with
    | some i =>
      (ordinary i || conditional i ||
        match i with | .branch true .. | .adr false .. | .literal .. => true | _ => false) &&
      instructionVia decoder m v c o n && m.leader (4*(o+1)) &&
      match m.relocate (4*(o+1)) with
      | some dst => jumpVia decoder v (n+1) dst
      | none => false
    | none => false
  | .unchanged =>
    instructionVia decoder m v c o n &&
    match (v.oldRead (o)).bind decoder with
    | some (.branch false ..) | some (.branchReg 30 true) => true
    | some _ => fallthroughVia m (o+1) (n+1)
    | none => false

def searched (decoder : BitVec 32 → Option Instr) (b : Block) : Bool :=
  blockVia decoder (quickMap map blockHint) pinnedView map b || opaqueWith pinnedView b

theorem original_eq (b : Block) : searched decode b = searchedAccepted b := rfl

theorem frozen_eq (b : Block) : searched decodeFrozen b = searchedAccepted b :=
  (congrArg (fun decoder => searched decoder b) (funext decodeFrozen_eq)).trans (original_eq b)

#print axioms original_eq
#print axioms frozen_eq

def b43 : Prop := searched decodeFrozen ⟨281,74,2424,.unchanged⟩ = true
def b43_dec : Decidable b43 := by unfold b43; infer_instance

def b906 : Prop := searched decodeFrozen ⟨4254,1,297,.unchanged⟩ = true
def b906_dec : Decidable b906 := by unfold b906; infer_instance

end Diag1k.Parameterized
