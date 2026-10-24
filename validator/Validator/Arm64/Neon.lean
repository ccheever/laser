import Validator.Arm64.Types

namespace Validator.Arm64

-- @ref LLP 0002.003#2-the-precedents-and-the-route-they-point-to — [inferred] fixed lane bit-vectors expose vector primitives to proofs.
def lane (bits : Nat) (v : BitVec 128) (i : Nat) : BitVec bits := v.extractLsb' (bits*i) bits

def lanes (bits : Nat) (f : Nat → BitVec bits) : BitVec 128 :=
  (List.range (128/bits)).foldl (fun acc i => acc ||| ((f i).setWidth 128 <<< (bits*i))) 0

def insertLane (bits : Nat) (v : BitVec 128) (i : Nat) (x : BitVec bits) : BitVec 128 :=
  let mask := (~~~(0 : BitVec bits)).setWidth 128 <<< (bits*i)
  (v &&& ~~~mask) ||| (x.setWidth 128 <<< (bits*i))

def execVecMovi (s : State) (rd : Reg) (imm : BitVec 8) (dOnly : Bool) : State :=
  s.writeV rd (if dOnly then 0 else lanes 8 (fun _ => imm))

def execVecDup (s : State) (rd rn : Reg) (index : Option Nat) : State :=
  let b := match index with
    | none => (s.readX rn).setWidth 8
    | some i => lane 8 (s.readV rn) i
  s.writeV rd (lanes 8 (fun _ => b))

def execVecTbl (s : State) (rd table indices : Reg) : State :=
  s.writeV rd (lanes 8 fun i =>
    let idx := lane 8 (s.readV indices) i
    if idx < 16 then ((s.readV table) >>> (idx.setWidth 128 <<< 3)).setWidth 8 else 0)

def execVecCompare (s : State) (op : VecCmp) (rd rn : Reg) (rm : Option Reg) : State :=
  s.writeV rd (lanes 8 fun i =>
    let a := lane 8 (s.readV rn) i
    let b := match rm with | none => 0 | some r => lane 8 (s.readV r) i
    let yes := match op with | .eq => a == b | .hi => a > b | .hs => a >= b
    if yes then 255 else 0)

def execVecLogical (s : State) (op : VecLogic) (rd rn rm : Reg) : State :=
  let a := s.readV rn
  let b := s.readV rm
  s.writeV rd (match op with
    | .and => a &&& b | .orr => a ||| b | .eor => a ^^^ b
    | .bic => a &&& ~~~b | .orn => a ||| ~~~b | .not => ~~~a)

def execVecShift (s : State) (left : Bool) (bits : Nat) (rd rn : Reg) (amount : Nat) : State :=
  s.writeV rd (lanes bits fun i =>
    let x := lane bits (s.readV rn) i
    if left then x <<< amount else x >>> amount)

def execVecShrn (s : State) (rd rn : Reg) (amount : Nat) : State :=
  let low := (List.range 8).foldl (fun acc i =>
    acc ||| (((lane 16 (s.readV rn) i >>> amount).setWidth 8).setWidth 64 <<< (8*i))) (0#64)
  s.writeV rd (low.setWidth 128)

def execVecReduce (s : State) (op : Reduction) (rd rn : Reg) : State :=
  let init : BitVec 8 := if op == .umin then 255 else 0
  let r := (List.range 16).foldl (fun acc i =>
    let x := lane 8 (s.readV rn) i
    match op with
    | .add => acc + x | .umax => if x > acc then x else acc | .umin => if x < acc then x else acc) init
  s.writeV rd (r.setWidth 128)

end Validator.Arm64
