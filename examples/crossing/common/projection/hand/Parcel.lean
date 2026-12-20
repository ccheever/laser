-- @ref LLP 0049.017.014#chunk-contracts
import Binding

namespace Parcel
open Route Rows Lap Handoff Binding Arm.Isa
set_option maxHeartbeats 1400000
set_option maxRecDepth 14000

-- Ultra has no SUB writing SP. Make the cut explicit, on the K
-- execution, and start both projections after the stack adjustment.
def reserve (s : State) := s.set 31 (bottom s.r)

def reader (b : Sites) := if b.after = 0 then b.call-36 else b.entry

def blocks (a : Image) (b : Sites) (pc : Nat) :=
  let n := if pc = b.start+4 then (if b.after = 0 then 11 else 12)
    else if pc = reader b then 10 else 0
  (a.words.drop (pc/4)).take n

def stores (z : Arm.S) (l : Layout) : Nat → Nat → Nat
  | 0 => Arm.put (Arm.put z.m (Arm.u64 (z.r 31+40)) (z.r 30))
      (Arm.u64 (z.r 31+32)) (Arm.u32 (z.r 3))
  | i+1 => Arm.put (stores z l i) (Arm.u64 (z.r 31+(l.offset+4*i))) (Arm.u32 (z.r i))

def produce (z : Arm.S) (b : Sites) (l : Layout) :=
  let t := setReg ⟨z.r,stores z l l.count⟩ 0 (Arm.u64 (z.r 31+l.offset))
  let w := if l.count = 7 then setReg t 1 (Arm.u32 (z.r 7)) else t
  if b.after = 0 then w else setReg w 30 (b.call+4)

def loads (z : Arm.S) (l : Layout) : Nat → Arm.S
  | 0 =>
    let t := setReg z 9 (z.r 0)
    if l.count = 7 then setReg t 7 (Arm.u32 (z.r 1)) else t
  | i+1 => setReg (loads z l i) i (Arm.u32 (z.m (Arm.u64 (z.r 0+4*i))))

def consume (z : Arm.S) (b : Sites) (l : Layout) :=
  let w := loads z l l.count
  if b.after = 0 then setReg w 30 (b.call+4) else w

structure Replay (a : Image) (b : Sites) (l : Layout) : Prop where
  unsupported : ∀ z, Arm.Isa.run b.start ((a.words.drop (b.start/4)).take 1) z = none
  allocation : ∀ s v n, execute (Walking.code a)
    (Pause.before (live a b n) [b.start+4]) 2 b.start s v =
      some ⟨b.start+4,reserve s,v⟩
  writer : ∀ z, Arm.Isa.run (b.start+4) (blocks a b (b.start+4)) z = some (reader b,produce z b l)
  readerRun : ∀ z, Arm.Isa.run (reader b) (blocks a b (reader b)) z = some (b.leaf,consume z b l)

theorem reaches {a b l} (p : Replay a b l) (z : Arm.S) :
    Arm.Reaches (blocks a b) (b.start+4) z b.leaf (consume (produce z b l) b l) :=
  .trans (.block (q:=(reader b,produce z b l)) (p.writer z))
    (.block (q:=(b.leaf,consume (produce z b l) b l)) (p.readerRun _))

-- Direct observations at the consumer. The two heaps initially need
-- no relation. Only freshly initialized cells are compared.
structure Shape (b : Sites) (l : Layout) : Prop where
  count : l.count = 7 ∨ l.count = 8
  extent : l.offset+4*l.count = 32
  link : b.call+4 < 2^64

theorem stored (z : Arm.S) (l : Layout) {n : Nat} (size : l.offset+4*n ≤ 32)
    (room : z.r 31+48 < 2^64) (i : Nat) (hi : i < n) :
    stores z l n (z.r 31+(l.offset+4*i)) = Arm.u32 (z.r i) := by
  induction n with
  | zero => omega
  | succ n ih =>
    rw [stores.eq_2, Arm.put, Arm.u64,Nat.mod_eq_of_lt (by omega)]
    by_cases e : i = n
    · simp [e]
    rw [ite_eq_right (by omega)]
    exact ih (by omega) (by omega)

theorem spared (z : Arm.S) (l : Layout) {n : Nat} (size : l.offset+4*n ≤ 32)
    (room : z.r 31+48 < 2^64) (off : Nat) (high : 32 ≤ off) :
    stores z l n (z.r 31+off) = stores z l 0 (z.r 31+off) := by
  induction n with
  | zero => rfl
  | succ n ih =>
    rw [stores.eq_2, Arm.put, Arm.u64,Nat.mod_eq_of_lt (by omega)]
    split
    · omega
    exact ih (by omega)

theorem loaded (z : Arm.S) (l : Layout) {n i : Nat} (hi : i < n) :
    (loads z l n).r i = Arm.u32 (z.m (Arm.u64 (z.r 0+4*i))) := by
  induction n with
  | zero => omega
  | succ n ih =>
    simp only [loads,setReg,Arm.put]
    split
    · subst i; rfl
    exact ih (by omega)

theorem safe (z : Arm.S) (l : Layout) {n i : Nat} (hi : n ≤ i) :
    (loads z l n).r i = (loads z l 0).r i := by
  induction n with
  | zero => rfl
  | succ n ih =>
    simp only [loads,setReg,Arm.put,ite_eq_right (show i ≠ n by omega)]
    exact ih (by omega)

theorem sameHeap (z : Arm.S) (b : Sites) (l : Layout) :
    (consume (produce z b l) b l).m = stores z l l.count := by
  have base (x : Arm.S) (n : Nat) : (loads x l n).m = x.m := by
    induction n with
    | zero => rw [loads]; split <;> rfl
    | succ n ih => exact ih
  unfold consume
  dsimp only
  split <;> change (loads _ _ _).m = _ <;> rw [base] <;>
    unfold produce <;> dsimp only <;> split <;> split <;> rfl

theorem common {b l} (h : Shape b l) (z : Arm.S) (room : z.r 31+48 < 2^64) :
    let y := consume (produce z b l) b l
    (∀ i, i < 8 → y.r i = Arm.u32 (z.r i)) ∧ y.r 31 = z.r 31 ∧ y.r 30 = b.call+4 := by
  have size := h.extent
  have len := h.count
  have ptr : (produce z b l).r 0 = z.r 31+l.offset := by
    simp [produce,setReg,Arm.u64,Nat.mod_eq_of_lt (show z.r 31+l.offset < 18446744073709551616 by omega)]
    split <;> split <;> rfl
  have data : (produce z b l).m = stores z l l.count := by
    unfold produce;  dsimp only;  split <;> split <;> rfl
  refine ⟨?_,?_,?_⟩
  · intro i hi
    have read : (consume (produce z b l) b l).r i = (loads (produce z b l) l l.count).r i := by
      unfold consume;  dsimp only;  split
      · simp [setReg,Arm.put,show i ≠ 30 by omega]
      rfl
    rw [read]
    by_cases inside : i < l.count
    · rw [loaded _ _ inside,ptr,data,Nat.add_assoc,Arm.u64,Nat.mod_eq_of_lt (by omega),
        stored _ _ (Nat.le_of_eq size) room i inside]
      exact Nat.mod_mod _ _
    have e : i = 7 := by omega
    rw [safe _ _ (by omega : l.count ≤ i),e,loads]
    simp only [produce,show l.count = 7 by omega,ite_true]
    split <;> exact Nat.mod_mod _ _
  · unfold consume; dsimp only
    split <;> change (loads _ _ _).r 31 = _ <;>
      rw [safe _ _ (by omega : l.count ≤ 31),loads] <;>
      by_cases e : b.after = 0 <;> by_cases f : l.count = 7 <;> simp [produce,e,f,setReg,Arm.put]
  · unfold consume; dsimp only
    split
    · rfl
    rw [safe _ _ (by omega : l.count ≤ 30),loads]
    rename_i e
    by_cases f : l.count = 7 <;> simp [produce,e,f,setReg,Arm.put]

theorem normalized (r : Regs) (l : Layout) (v : View) :
    (passed r l v).mem = (writeArgs r l v l.count).mem := by
  unfold passed
  suffices ∀ m, (issued r l v m).mem = (writeArgs r l v l.count).mem from this _
  intro m
  induction m with
  | zero => rfl
  | succ m ih => exact ih

theorem offset (r : Regs) (room : (bottom r).toNat+48 < 2^64) {i : Nat} (hi : i ≤ 48) :
    (bottom r + BitVec.ofNat 64 i).toNat = (bottom r).toNat+i := by
  rw [BitVec.toNat_add,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show i < 2^64 by omega),
    Nat.mod_eq_of_lt (by omega)]

theorem written (r : Regs) (l : Layout) (v : View) {n : Nat} (size : l.offset+4*n ≤ 32)
    (room : (bottom r).toNat+48 < 2^64) (i : Nat) (hi : i < n) :
    (writeArgs r l v n).mem (pos r l i) = low (r i) := by
  induction n with
  | zero => omega
  | succ n ih =>
    simp only [writeArgs,save,put]
    split
    · rename_i eq
      have e := congrArg BitVec.toNat eq
      unfold pos at e
      rw [offset _ room (by omega),offset _ room (by omega)] at e
      rw [show i = n by omega]
    have ne : i ≠ n := by intro same; subst i; contradiction
    exact ih (by omega) (by omega)

theorem apart (r : Regs) (l : Layout) (v : View) {n : Nat} (size : l.offset+4*n ≤ 32)
    (room : (bottom r).toNat+48 < 2^64) (a : Word)
    (out : a.toNat < (bottom r).toNat ∨ (bottom r).toNat+32 ≤ a.toNat) :
    (writeArgs r l v n).mem a = (writeArgs r l v 0).mem a := by
  induction n with
  | zero => rfl
  | succ n ih =>
    simp only [writeArgs.eq_2,save,put]
    split
    · rename_i eq
      rw [eq,pos,offset _ room (by omega)] at out
      omega
    exact ih (by omega)

theorem retained (r : Regs) (l : Layout) (v : View) (size : l.offset+4*l.count = 32)
    (room : (bottom r).toNat+48 < 2^64) :
    let m := (passed r l v).mem
    m (bottom r+32) = low (r 3) ∧ Slot.load64 m (bottom r+40) = r 30 := by
  have atCell (i : Nat) (lo : 32 ≤ i) (hi : i ≤ 48) :=
    apart r l v (Nat.le_of_eq size) room (bottom r + BitVec.ofNat 64 i)
      (.inr (by rw [offset _ room hi]; omega))
  have live32 := atCell 32 (by decide) (by decide)
  have live40 := atCell 40 (by decide) (by decide)
  have live44 := atCell 44 (by decide) (by decide)
  have saveLR := Stack.back v.mem (bottom r+40) (r 30)
  rw [normalized]
  simp [BitVec.add_assoc,Slot.load64,live32,live40,live44]
  simp [Slot.load64,Slot.put64,writeArgs,save,savePair,Lap.put,BitVec.add_assoc] at saveLR ⊢
  exact saveLR

def Same (l : Layout) (q : Cut) (y : Arm.S) :=
  let sp := q.s.r 31
  (∀ i, i < 8 → (q.s.r i).toNat = y.r i) ∧ sp.toNat = y.r 31 ∧
    (q.s.r 30).toNat = y.r 30 ∧
    (q.data.mem (sp+32)).toNat = y.m (sp.toNat+32) ∧
    (Slot.load64 q.data.mem (sp+40)).toNat = y.m (sp.toNat+40) ∧
    ∀ i, i < l.count →
      let off := l.offset+4*i
      (q.data.mem (sp+BitVec.ofNat 64 off)).toNat =
        y.m (sp.toNat+off) ∧ y.m (sp.toNat+off) = y.r i

theorem same {s v q b l} (h : Shape b l) (given : Gave b l s v q)
    (room : (bottom s.r).toNat+48 < 2^64) (heap : Nat → Nat) :
    let z := Exchange.project (reserve s) heap
    Same l q (consume (produce z b l) b l) := by
  let z := Exchange.project (reserve s) heap
  have fit : z.r 31+48 < 2^64 := room
  have step (i : Nat) (hi : i < 8) : Arm.u32 (z.r i) = (low (s.r i)).toNat := by
    simp [z,Exchange.project,reserve,State.set,show i ≠ 31 by omega,Batch.low_nat,Arm.u32]
  obtain ⟨_,link,sp,fields,_,data⟩ := given
  obtain ⟨regs,stack,lr⟩ := common h z fit
  obtain ⟨delta,back⟩ := retained s.r l v h.extent room
  have wide : z.r 30 = (s.r 30).toNat := rfl
  have start : (bottom s.r).toNat = z.r 31 := rfl
  have len := h.count
  have slots := spared z l (Nat.le_of_eq h.extent) fit
  dsimp only [Same]
  rw [data,sp,link,start,sameHeap,delta,back,slots 32 (by decide),slots 40 (by decide)]
  refine ⟨?_,stack.symm,?_,?_,?_,?_⟩
  · intro i hi;  rw [fields _ hi,regs _ hi,step _ hi]
  · rw [lr,Direct.link,BitVec.toNat_ofNat,Nat.mod_eq_of_lt h.link]
  · rw [stores,Arm.put,Arm.u64,Nat.mod_eq_of_lt (by omega),ite_eq_left rfl,step _ (by decide)]
  · rw [stores,Arm.put,Arm.u64,Nat.mod_eq_of_lt (by omega),ite_eq_right (by omega),
      Arm.put,Arm.u64,Nat.mod_eq_of_lt (by omega),ite_eq_left rfl,wide]
  intro i hi
  change ((passed s.r l v).mem (pos s.r l i)).toNat = _ ∧ _
  have small : i < 8 := by omega
  rw [normalized,written _ _ _ (Nat.le_of_eq h.extent) room _ hi]
  rw [stored z l (Nat.le_of_eq h.extent) fit i hi,regs _ small,step _ small]
  exact ⟨rfl,rfl⟩

def Both (a : Image) (b : Sites) (l : Layout) :=
  Correct a b l ∧ Replay a b l ∧ ∀ s v n heap,
    (bottom s.r).toNat+48 < 2^64 →
    ∃ allocated q y,
      execute (Walking.code a) (Pause.before (live a b n) [b.start+4]) 2 b.start s v =
        some ⟨b.start+4,allocated,v⟩ ∧
      arrive a b s v n = some q ∧ Gave b l s v q ∧
      Arm.Reaches (blocks a b) (b.start+4) (Exchange.project allocated heap) q.pc y ∧
      Same l q y

theorem together {a b l} (caller : Correct a b l) (sent : Hands a b l)
    (p : Replay a b l) (h : Shape b l) : Both a b l := by
  refine ⟨caller,p,?_⟩
  intro s v n heap room
  obtain ⟨q,hit,given⟩ := sent s v n
  refine ⟨_,q,_,p.allocation s v n,hit,given,?_,same h given room heap⟩
  rw [given.1]
  exact reaches p _

end Parcel
