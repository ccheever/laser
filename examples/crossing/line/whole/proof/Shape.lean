-- @ref LLP 0049.019.004#one-proof-for-generated-blocks
import Window
namespace Line.Search
open ArmBlock

def guards : List Action :=
  [.cmp 1 (.imm 1048576), .ccmp 2 1 .ls 2]
def count : List Action :=
  [.clz 6 2, .cmp 2 (.imm 8)]
def locate : List Action :=
  [.mov 7 2147483648, .shr 7 7 6, .sub false 7 2 (.lsl 7 0)]
def probe : List Action :=
  [.load 8 0 (.index 7 2), .add true 7 0 (.lsl 7 2), .adr 10 (.minus 148),
   .add true 10 10 (.lsl 6 4), .sub true 5 0 (.imm 32), .dup 0 3,
   .cmp 8 (.lsl 3 0), .select true 0 7 0 .ls]
def lastEight : List Action :=
  [.loadQQ 1 2 0 (.plus 0), .sub true 2 0 (.lsl 5 0),
   .vectorCmp false 1 1 0, .vectorCmp false 2 2 0, .vectorAdd 1 1 2,
   .sum 1 1, .lowLane 7 1, .add false 2 7 (.lsr 2 2)]
def finish : List Action := [.store 2 4 (.plus 0), .mov 0 0]
def twoQuads : List Action :=
  [.loadQ 1 0 (.plus 0), .add true 7 0 (.uxtw 2 2), .loadQ 2 7 (.minus 16),
   .dup 0 3, .vectorCmp true 1 0 1, .vectorCmp true 2 0 2, .sum 1 1, .sum 2 2,
   .lowLane 7 1, .lowLane 8 2, .sub false 2 2 (.imm 4), .sub false 2 2 (.lsl 8 0),
   .cmp 8 (.imm 0), .csneg 2 2 7 .ne]
def first : List Action := [.load 5 0 (.plus 0), .cmp 2 (.imm 2)]
def second : List Action :=
  [.load 6 0 (.plus 4), .cmp 5 (.lsl 3 0), .csinc 5 31 31 .hi,
   .cmp 6 (.lsl 3 0), .csinc 5 5 5 .hi, .cmp 2 (.imm 3)]
def third : List Action := [.load 6 0 (.plus 8), .cmp 6 (.lsl 3 0), .csinc 5 5 5 .hi]
def single : List Action := [.cmp 5 (.lsl 3 0), .csinc 2 31 31 .hi]

-- Every obligation is discharged against the image. No PC or control
-- fact imported from an author annotation or the inspector's analysis.
structure Layout (ws : Words) : Prop where
  length : ws.length = 135
  check : matchesAt ws 0 guards = true
  bad : fetch ws 2 = some (.branch .hi 97)
  clz : matchesAt ws 3 count = true
  short : fetch ws 5 = some (.branch .lo 99)
  start : matchesAt ws 6 locate = true
  pick : matchesAt ws 9 probe = true
  dispatch : fetch ws 17 = some (.indirect 10)
  blocks : sites ws = true
  tail : matchesAt ws 86 lastEight = true
  output : matchesAt ws 94 finish = true
  ret : fetch ws 96 = some .ret
  invalid : matchesAt ws 97 [.mov 2 4294967295] = true
  abort : fetch ws 98 = some (.jump 94)
  small : matchesAt ws 99 [.cmp 2 (.imm 4)] = true
  tiny : fetch ws 100 = some (.branch .lo 116)
  pairs : matchesAt ws 101 twoQuads = true
  done4 : fetch ws 115 = some (.jump 94)
  empty : fetch ws 116 = some (.zero 2 94)
  one : matchesAt ws 117 first = true
  only : fetch ws 119 = some (.branch .lo 132)
  two : matchesAt ws 120 second = true
  both : fetch ws 126 = some (.branch .lo 130)
  three : matchesAt ws 127 third = true
  copy : matchesAt ws 130 [.copy 2 5] = true
  done2 : fetch ws 131 = some (.jump 94)
  last : matchesAt ws 132 single = true
  done1 : fetch ws 134 = some (.jump 94)

structure Args (i : Input) (s : State) : Prop where
  line : s.r 0 = i.base
  cap : W (s.r 1) = i.cap
  used : W (s.r 2) = i.n
  pos : W (s.r 3) = i.x
  out : s.r 4 = i.env.output
  free : s.result = none

structure Result (i : Input) (s : State) : Prop where
  value : W (s.r 2) = i.spec
  out : s.r 4 = i.env.output
  free : s.result = none

theorem Ready.spec {i : Input} (v : Ready i) : i.spec = i.totalRank := by
  simp [Input.spec, v.ok, reference v.sorted i.x 0 i.n (by omega), Input.totalRank]

theorem rankBound (e : Series) (x o l : Nat) : rank e x o l ≤ l := by
  induction l with
  | zero => exact Nat.le_refl _
  | succ l ih => rw [rank]; split <;> omega

@[simp] theorem vecReg (s : State) (d : Nat) (v : Vec) (r : Nat) : (s.vec d v).r r = s.r r := rfl
@[simp] theorem vecSet (s : State) (d : Nat) (v : Vec) (r : Nat) :
    (s.vec d v).v r = if r = d then v else s.v r := rfl
@[simp] theorem setVec (s : State) (d k r : Nat) : (s.set d k).v r = s.v r := rfl
@[simp] theorem flagVec (s : State) (f : Flags) (r : Nat) : (s.flags f).v r = s.v r := rfl
@[simp] theorem wordTwice (x : Nat) : W (W x) = W x := Nat.mod_mod _ _
@[simp] theorem addrTwice (x : Nat) : X (X x) = X x := Nat.mod_mod _ _
end Line.Search
