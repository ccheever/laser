-- @ref LLP 0049.017.014#executing-the-provider
import LoopBody
import Prefix
namespace ScanLaw
open LoopBody Route ByteLeaf

def idx (i : Nat) := BitVec.ofNat 64 i
def bit (flag : Bool) : Word := if flag then mark else 0
def pack (n : Nat) (flag : Bool) : Word := bit flag ||| idx n
def packed (a : Prefix.Answer) := pack a.count a.ascii
def inspected (xs : List UInt8) := xs.take ((Prefix.scan xs).count+1)

theorem small {i : Nat} (h : i < 2^64) : (idx i).toNat = i :=
  Nat.mod_eq_of_lt h

theorem lowEq {v : Word} (h : v.toNat < 2^32) : low v = v := by
  apply BitVec.eq_of_toNat_eq
  simp only [low,BitVec.toNat_setWidth,Nat.mod_eq_of_lt h,Nat.mod_eq_of_lt v.isLt]

theorem smallLow {i : Nat} (h : i < 2^31) : low (idx i) = idx i := by
  apply lowEq
  rw [small (by omega)]
  omega

theorem lowBit (b : Bool) : low (bit b) = bit b := by cases b <;> rfl

theorem packedLow {n : Nat} (h : n < 2^31) (b : Bool) : low (pack n b) = pack n b := by
  apply lowEq
  rw [pack,BitVec.toNat_or]
  apply Nat.or_lt_two_pow
  · cases b <;> decide
  rw [small (by omega)]
  omega

theorem unmask {n : Nat} (h : n < 2^31) (b : Bool) :
    pack n b &&& 0x7fffffff = idx n := by
  have clean : bit b &&& 0x7fffffff = 0 := by cases b <;> rfl
  rw [pack,BitVec.and_or_distrib_right,clean,show ∀ v : Word, 0 ||| v = v from fun _ => BitVec.zero_or]
  apply BitVec.eq_of_toNat_eq
  rw [BitVec.toNat_and,small (by omega)]
  exact (Nat.and_two_pow_sub_one_eq_mod n 31).trans (Nat.mod_eq_of_lt h)

theorem flag {n : Nat} (h : n < 2^31) (b : Bool) :
    (pack n b).toNat.testBit 31 = b := by
  rw [pack,BitVec.toNat_or,Nat.testBit_or,small (by omega),Nat.testBit_lt_two_pow h]
  cases b <;> rfl

def stop (b : UInt8) := b < 32 ∨ b = 34 ∨ b = 92
instance (b : UInt8) : Decidable (stop b) := by unfold stop; infer_instance

def exits (k : Shape) (b : UInt8) :=
  operand k b < 32 ∨ operand k b = second k ∨ operand k b = third k

-- Only a single byte is enumerated. The suffix and accumulated
-- state are unbounded by the proof search.
theorem compares (k : Shape) : ∀ b, exits k b ↔ stop b := by
  unfold exits stop
  cases k <;> decide +kernel

theorem selects (k : Shape) : ∀ b, pick k b = !(decide (b < 128)) := by
  cases k <;> decide +kernel

structure Stable (r : Regs) (s : State) : Prop where
  ptr : s.r 0 = r 0
  length : s.r 1 = r 1
  out : s.r 2 = r 2
  link : s.r 30 = r 30
  saved : Saved r s.r
  limit : s.r 10 = low (r 1)

structure Inv (r : Regs) (s : State) (n : Nat) (b : Bool) : Prop extends Stable r s where
  index : s.r 8 = idx n
  ascii : s.r 9 = bit b

theorem keep {r s n a} (h : Inv r s n a) (k : Shape) (b : UInt8) :
    Inv r (sample k s b) n a := by
  cases k <;> refine ⟨⟨h.ptr,h.length,h.out,h.link,?_,h.limit⟩,h.index,h.ascii⟩ <;>
    intro i hi <;> simp [sample,State.set,show i ≠ 11 by omega,show i ≠ 12 by omega,h.saved i hi]

theorem enter (r : Regs) (k : Shape) : Inv r (start k {r := r}) 0 true := by
  cases k <;> refine ⟨⟨rfl,rfl,rfl,rfl,?_,rfl⟩,rfl,rfl⟩ <;>
    intro i hi <;> simp [start,State.set,show i ≠ 8 by omega,show i ≠ 9 by omega,show i ≠ 10 by omega]

theorem inc {r s n a} (h : Inv r s n a) (k : Shape) (b : UInt8) :
    Inv r (advance k s b) (n+1) (a && decide (b < 128)) := by
  have eq : (if pick k b then 0 else low (s.r 9)) = bit (a && decide (b < 128)) := by
    rw [selects,h.ascii,lowBit]
    cases decide (b < 128) <;> cases a <;> rfl
  have add : s.r 8 + 1 = idx (n+1) := by rw [h.index,idx,idx,BitVec.ofNat_add];rfl
  cases k <;> refine ⟨⟨h.ptr,h.length,h.out,h.link,?_,h.limit⟩,add,eq⟩ <;>
    intro i hi <;> simp [advance,State.set,show i ≠ 8 by omega,show i ≠ 9 by omega,
      show i ≠ 11 by omega,h.saved i hi]

theorem terminal {r s n a v l} (h : Inv r s n a) (small : n < 2^31)
    (eq : v = pack n a) :
    Returns r (pack n a) l (finish s v l) := by
  subst v
  refine ⟨_,rfl,h.link,?_,rfl,?_⟩
  · intro i hi
    simp [State.set,show i ≠ 8 by omega,show i ≠ 0 by omega,h.saved i hi]
  · simp [h.out,packedLow small]

theorem stopEnd {r s n a} (h : Inv r s n a) (small : n < 2^31)
    (k : Shape) (l : Log) : Returns r (pack n a) l (halt k s l) := by
  cases k <;> apply terminal h small <;> rw [h.ascii,h.index,lowBit,smallLow small]
  · rfl
  · exact BitVec.or_comm ..

theorem fullEnd {r s n a} (h : Inv r s n a) (small : n < 2^31)
    (endAt : low (r 1) = idx n) (k : Shape) (l : Log) :
    Returns r (pack n a) l (last k s l) := by
  have eq : last k s l = finish s (pack n a) l := by
    cases k
    · simp only [last,h.ascii,h.length,lowBit,endAt];rfl
    · simp only [last,h.ascii,h.length,lowBit,endAt,BitVec.or_comm (idx n)]
      unfold finish pack
      congr 2
      funext i
      simp only [State.set]
      split <;> first | rfl | split <;> rfl
  rw [eq]
  exact terminal h small rfl

theorem emptyEnd (r : Regs) (k : Shape) (zero : low (r 1) = 0) :
    Returns r mark [] (empty k {r := r}) := by
  cases k <;> simp only [empty,zero,show low mark ||| (0 : Word) = mark by rfl] <;>
    refine ⟨_,rfl,rfl,?_,rfl,?_⟩
  all_goals first
    | intro i hi; simp [State.set,show i ≠ 8 by omega,show i ≠ 9 by omega,
        show i ≠ 10 by omega,show i ≠ 0 by omega]
    | simp [State.set,show low mark = mark by rfl]

end ScanLaw
