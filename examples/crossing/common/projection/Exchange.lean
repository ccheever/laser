-- @ref LLP 0049.017.014#chunk-contracts
import Isa
import Mixed

namespace Exchange
open Route Lap Pause Rows
set_option maxRecDepth 12000
set_option maxHeartbeats 1800000

-- A K continuation and an Ultra reachability fact for the same
-- successor. No assumption that flags survive a cut in Ultra.
def Together (c : Code) (blocks : Nat → List Nat) (x y : Point Mixed.Data)
    (u v : Arm.S) (limit : Nat) :=
  Arm.Reaches blocks x.pc u y.pc v ∧
  ∃ used, used ≤ limit ∧ ∀ n,
    Mixed.goes c x.pc (x.s,x.data) (n+used) = Mixed.goes c y.pc (y.s,y.data) n

theorem block {c blocks x y u v limit stops}
    (left : execute c (before Mixed.policy stops) (limit+1) (Point.pc x) x.s x.data =
      some y)
    (right : Arm.Isa.run x.pc (blocks x.pc) u = some (Point.pc y,v)) :
    Together c blocks x y u v limit := by
  obtain ⟨k,bound,resume,_⟩ := Pause.sound c Mixed.policy stops (limit+1)
    x.pc x.s x.data _ left
  exact ⟨.block (q:=(y.pc,v)) right,k,Nat.le_of_lt_succ bound,resume⟩

theorem Together.thenDo {c blocks x y z u v w i j}
    (a : Together c blocks x y u v i) (b : Together c blocks y z v w j) :
    Together c blocks x z u w (i+j) := by
  obtain ⟨p,k,h,one⟩ := a
  obtain ⟨q,l,g,two⟩ := b
  refine ⟨.trans p q,k+l,Nat.add_le_add h g,fun n => ?_⟩
  rw [Nat.add_comm k l,←Nat.add_assoc,one,two]

def project (s : State) (heap : Nat → Nat) : Arm.S :=
  ⟨fun i => (s.r i).toNat,heap⟩

def next (s : State) : State :=
  let u := Batch.advance s.r
  {s with r:=u, flags:=some (low (u 12),low (s.r 13)), wordFlags:=true, zero:=none}

def target (a : Image) (s : State) :=
  if low (Batch.advance s.r 12) = low (s.r 13) then a.pc 30 else a.pc 76

def pause (a : Image) (s : State) (d : Mixed.Data) :=
  execute (Walking.code a) (before Mixed.policy [a.pc 30,a.pc 76]) 7 (a.pc 70) s d
def words (a : Image) := (a.words.drop 70).take 6

def raw (z : Arm.S) : Arm.S :=
  let b := Arm.Isa.setReg z 12 (Arm.u32 (Arm.u32 (z.r 12)+1))
  let c := Arm.Isa.setReg b 11 (Arm.u64 (z.r 11+128))
  let d := Arm.Isa.setReg c 14 (Arm.u64 (2^64+z.r 14-128))
  Arm.Isa.setReg d 15 (Arm.u64 (z.r 15+512))

def edge (a : Image) (z : Arm.S) :=
  if Arm.u32 ((raw z).r 12) = Arm.u32 (z.r 13) then a.pc 30 else a.pc 76

def stepK (a : Image) := ∀ s d, pause a s d = some ⟨target a s,next s,d⟩
def stepO (a : Image) := ∀ z, Arm.Isa.run (a.pc 70) (words a) z = some (edge a z,raw z)

theorem same (s : State) (heap : Nat → Nat) :
    raw (project s heap) = project (next s) heap := by
  apply Arm.S.mk.injEq _ _ _ _ |>.mpr
  refine ⟨?_,rfl⟩
  funext j
  by_cases h : j = 12
  · subst j
    change Arm.u32 (Arm.u32 (s.r 12).toNat+1) = (low (s.r 12+1)).toNat
    rw [Batch.low_nat, BitVec.toNat_add]
    unfold Arm.u32
    change _ = ((s.r 12).toNat+1)%18446744073709551616%4294967296
    omega
  by_cases b : j = 11
  · subst j
    exact (BitVec.toNat_add (s.r 11) 128).symm
  by_cases c : j = 14
  · subst j
    change Arm.u64 (2^64+(s.r 14).toNat-128) = (s.r 14-128).toNat
    rw [BitVec.toNat_sub]
    unfold Arm.u64
    change _ = (2^64-128+(s.r 14).toNat)%18446744073709551616
    congr 1
    omega
  by_cases e : j = 15
  · subst j
    exact (BitVec.toNat_add (s.r 15) 512).symm
  simp [project,Arm.Isa.setReg,Arm.put,h,b,c,e,next,Batch.advance,change]

theorem sameEdge (a : Image) (s : State) (heap : Nat → Nat) :
    edge a (project s heap) = target a s := by
  rw [edge,same]
  simp only [project,next,target,←Batch.low_nat,BitVec.toNat_inj,Arm.u32]

def probe (s : State) :=
  let v := low (s.r 12 * 128)
  let j := low (v+128)
  {s with
    r:=change (change s.r 16 v) 16 j,
    flags:=some (low j,low (s.r 2)),wordFlags:=true,zero:=none}

def whereTo (a : Image) (s : State) :=
  if low (s.r 2) < low (Batch.endKey s.r) then a.pc 2 else a.pc 80

def value (z : Arm.S) := Arm.u32 (Arm.u32 (Arm.u32 (z.r 12 <<< 7))+128)
def inspect (z : Arm.S) :=
  Arm.Isa.setReg (Arm.Isa.setReg z 16 (Arm.u32 (z.r 12 <<< 7))) 16 (value z)

def checkK (a : Image) := ∀ s d,
  execute (Walking.code a) (before Mixed.policy [a.pc 2,a.pc 80]) 5 (a.pc 76) s d =
    some ⟨whereTo a s,probe s,d⟩
def checkO (a : Image) := ∀ z,
  Arm.Isa.run (a.pc 76) ((a.words.drop 76).take 4) z =
    some ((if Arm.u32 (value z) > Arm.u32 (z.r 2) then a.pc 2 else a.pc 80),inspect z)

theorem key (s : State) (heap) :
    value (project s heap) = (Batch.endKey s.r).toNat := by
  simp only [value,project,Batch.endKey,Arm.u32,Batch.low_nat,BitVec.toNat_add,
    BitVec.toNat_mul, Nat.shiftLeft_eq,Nat.mod_mod]
  change ((s.r 12).toNat * 128 % 4294967296 + 128) % 4294967296 =
    (((s.r 12).toNat * 128 % 18446744073709551616 % 4294967296) + 128) %
      18446744073709551616 % 4294967296
  omega

theorem seen (s : State) (heap) :
    inspect (project s heap) = project (probe s) heap := by
  unfold inspect
  rw [key]
  apply Arm.S.mk.injEq _ _ _ _ |>.mpr
  refine ⟨?_,rfl⟩
  funext j
  by_cases h : j = 16
  · subst j;rfl
  simp [Arm.Isa.setReg,Arm.put,project,probe,change,h]

def table (a : Image) (pc : Nat) :=
  if pc = a.pc 70 then words a
  else if pc = a.pc 76 then (a.words.drop 76).take 4 else []

structure Checked (a : Image) : Prop where
  back : stepK a
  edgeOK : stepO a
  front : checkK a
  test : checkO a

def share (a : Image) (pc : Nat) (s : State) (dst : Nat) (t : State)
    (d : Mixed.Data) (heap : Nat → Nat) (k : Nat) :=
  Together (Walking.code a) (table a) ⟨pc,s,d⟩ ⟨dst,t,d⟩
    (project s heap) (project t heap) k

-- The second step consumes the first result without supplying flags,
-- the next branch, either updated register file or a trace as input.
def Claim (a : Image) := ∀ (s : State) (d : Mixed.Data) (heap : Nat → Nat),
    if low (Batch.advance s.r 12) = low (s.r 13) then
      share a (a.pc 70) s (a.pc 30) (next s) d heap 6
    else share a (a.pc 70) s (whereTo a (next s)) (probe (next s)) d heap 10

theorem propagate {a : Image} (h : Checked a) : Claim a := by
  intro s d heap
  have one : share a (a.pc 70) s (target a s) (next s) d heap 6 := by
    refine block (stops:=[a.pc 30,a.pc 76]) (h.back s d) ?_
    change Arm.Isa.run (a.pc 70) (table a (a.pc 70)) (project s heap) = _
    rw [table,ite_eq_left rfl,h.edgeOK, sameEdge, same]
  unfold target at one
  split
  next e => rwa [ite_eq_left e] at one
  next e =>
    rw [ite_eq_right e] at one
    apply Together.thenDo (j:=4) one
    refine block (stops:=[a.pc 2,a.pc 80]) (h.front _ d) ?_
    have ne : a.pc 76 ≠ a.pc 70 := by unfold Image.pc;omega
    change Arm.Isa.run (a.pc 76) (table a (a.pc 76)) (project (next s) heap) =
      some (whereTo a (next s),project (probe (next s)) heap)
    rw [table,ite_eq_right ne,ite_eq_left rfl,h.test,seen,key]
    simp only [whereTo,project,BitVec.lt_def,Batch.low_nat,Arm.u32,gt_iff_lt]

-- Swapping two independent register operations requires the same local
-- fact on the K bit vectors and Ultra natural numbers.
def turn (a : Image) (i j : Nat) : Image :=
  ⟨a.base,(a.words.set i (a.words[j]?.getD 0)).set j (a.words[i]?.getD 0)⟩

def reordered (a : Image) := turn a 71 72

def other (s : State) : State :=
  let r := s.r
  let t := change (change (change (change r 12 (low (r 12+1))) 14 (r 14-128))
    11 (r 11+128)) 15 (r 15+512)
  {(next s) with r:=t}

def alt (z : Arm.S) : Arm.S :=
  let b := Arm.Isa.setReg z 12 (Arm.u32 (Arm.u32 (z.r 12)+1))
  let c := Arm.Isa.setReg b 14 (Arm.u64 (2^64+z.r 14-128))
  let d := Arm.Isa.setReg c 11 (Arm.u64 (z.r 11+128))
  Arm.Isa.setReg d 15 (Arm.u64 (z.r 15+512))

-- Both models reduce a pure, already evaluated register assignment
-- to a function update. This lemma applies to distinct destinations
-- only after the instruction proofs have checked the operand values.
theorem commute {α : Type} {prior : α} {i j : Nat} (h : i ≠ j)
    (a b : α) (t : Nat) :
    (if t = j then b else if t = i then a else prior) =
    (if t = i then a else if t = j then b else prior) := by
  by_cases hit : t = i
  · subst t;simp [h]
  simp [hit]

theorem swapK (s : State) : next s = other s := by
  apply State.mk.injEq _ _ _ _ _ _ _ _ _ _ |>.mpr
  refine ⟨?_,rfl,rfl,rfl,rfl⟩
  funext j
  simp only [Batch.advance,change,beq_iff_eq]
  rw [commute (i:=11) (j:=14) (by decide)]

theorem swapO (z : Arm.S) : raw z = alt z := by
  apply Arm.S.mk.injEq _ _ _ _ |>.mpr
  refine ⟨?_,rfl⟩
  funext j
  simp only [Arm.Isa.setReg,Arm.put]
  rw [commute (i:=11) (j:=14) (by decide)]

-- The two machines may agree on a bad edit. Check against the original
-- successor, too. Moving CMP before the increment changes the branch.
def stale (a : Image) :=
  let b := turn a 70 74
  let s : State := {r:=fun i => if i == 13 then 1 else 0}
  let x := project s (fun _ => 0)
  let d : Mixed.Data := ⟨⟨fun _ => 0,[]⟩,Mixed.bank (fun _ => 0)⟩
  let k := pause b s d
  let o := Arm.Isa.run (b.pc 70) (words b) x
  (pause a s d).map Point.pc == some (a.pc 30) &&
    (Arm.Isa.run (a.pc 70) (words a) x).map Prod.fst == some (a.pc 30) &&
    target a s == a.pc 30 && k.map Point.pc == some (a.pc 76) &&
    o.map Prod.fst == some (a.pc 76)

end Exchange
