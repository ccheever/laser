-- @ref LLP 0049.017.014#executing-the-provider
import ScanLaw
namespace RunScan
open Route LoopBody ByteLeaf ScanLaw

def fuel (k : Shape) (n : Nat) := n*k.period+6

theorem choice (k : Shape) (b : UInt8) (x y : Option ReturnState) :
    (if operand k b < 32 then x else if operand k b = second k then x else
      if operand k b = third k then x else y) =
    if stop b then x else y := by
  have h := compares k b
  unfold exits at h
  grind only

theorem loop {p k} (body : Lap k p) (m : Journal.Memory) (r : Regs)
    (xs : List UInt8) (s : State) (n : Nat) (a : Bool) (l : Log)
    (inv : Inv r s n a) (len : low (r 1) = idx (n+xs.length))
    (size : n+xs.length < 2^31) (view : View (ByteView.read m) (r 0+idx n) xs)
    (more : xs ≠ []) :
    Returns r (pack (n+(Prefix.scan xs).count) (a && (Prefix.scan xs).ascii))
      (visits (r 0+idx n) (inspected xs) l)
      (p.run m 4 (fuel k xs.length) s l) := by
  induction xs generalizing s n a l with
  | nil => contradiction
  | cons b bs ih =>
    obtain ⟨atByte,tail⟩ := view
    have budget : fuel k (b::bs).length = bs.length*k.period+6+k.period := by
      simp only [fuel,List.length_cons,Nat.succ_mul]
      omega
    rw [budget,body]
    dsimp only
    rw [inv.ptr,inv.index,atByte,choice]
    have stable := keep inv k b
    simp only [List.length_cons] at size len
    by_cases found : stop b
    · rw [ite_eq_left found]
      unfold ScanLaw.stop at found
      simp only [inspected,Prefix.scan,ite_eq_left found,Nat.add_zero,Bool.and_true,
        List.take_succ_cons,List.take_zero,visits]
      exact stopEnd stable (by omega) k _
    rw [ite_eq_right found]
    unfold ScanLaw.stop at found
    have step := inc stable k b
    have move : r 0+idx n+1 = r 0 + idx (n+1) := by
      rw [BitVec.add_assoc,idx,idx,BitVec.ofNat_add];rfl
    have reads : inspected (b::bs) = b :: inspected bs := by
      simp only [inspected,Prefix.scan,ite_eq_right found,Prefix.cat,List.take_succ_cons]
      rw [Nat.add_comm 1]
    rw [reads,visits,move]
    rw [move] at tail
    simp only [Prefix.scan,ite_eq_right found,Prefix.cat,←Bool.and_assoc,←Nat.add_assoc]
    have same : s.r 10 = idx (n+1+bs.length) := by rw [inv.limit,len,Nat.add_comm bs.length, Nat.add_assoc]
    have next : idx n + 1 = idx (n+1) := (BitVec.ofNat_add ..).symm
    rw [same,next]
    cases bs with
    | nil =>
      rw [ite_eq_left (by rfl)]
      simp only [Prefix.scan,Bool.and_true,Nat.add_zero,inspected,List.take_nil,visits]
      exact fullEnd step (by omega) len k _
    | cons c cs =>
      have ne : idx (n+1+(c::cs).length) ≠ idx (n+1) := by
        simp only [List.length_cons] at size ⊢
        intro bad
        have eq := congrArg BitVec.toNat bad
        rw [small (by omega),small (by omega)] at eq
        omega
      rw [ite_eq_right ne]
      apply ih _ _ _ _ step _ _ tail (by simp)
      · rw [len,Nat.add_comm (c::cs).length, Nat.add_assoc]
      · omega

def Verified (p : Text) (budget : Nat → Nat) :=
  ∀ m r xs, Grant r (ByteView.read m) xs →
    Returns r (packed (Prefix.scan xs)) (visits (r 0) (inspected xs) [])
      (p.run m 0 (budget xs.length) {r := r} [])

def allowance (k : Shape) (n : Nat) := fuel k n + 4

theorem supply {k p} (init : Launch k p) (body : Lap k p) :
    Verified p (allowance k) := by
  intro m r xs grant
  have le : low (r 1) = idx xs.length := by
    apply BitVec.eq_of_toNat_eq
    rw [grant.len,small (by have := grant.size; omega)]
  unfold allowance fuel
  rw [init]
  have h : (low (r 1) == 0) = true ↔ xs = [] := by
    rw [beq_iff_eq,←List.length_eq_zero_iff,←grant.len]
    exact ⟨by intro eq;rw [eq];rfl,fun z => BitVec.eq_of_toNat_eq z⟩
  cases xs with
  | nil =>
    have e : low (r 1) = 0 := le
    rw [ite_eq_left (by simp [e])]
    exact emptyEnd r k e
  | cons b bs =>
    have z : (low (r 1) == 0) = false := by simp at h;simpa using h
    rw [ite_eq_right (by change ¬((low (r 1) == 0) != false) = true; rw [z]; decide)]
    have eq := loop body m r (b::bs) _ 0 true [] (enter r k)
      (by simpa using le) (by simpa using grant.size)
      (by simpa [idx] using grant.view) (by simp)
    simpa [idx,packed,fuel] using eq

end RunScan
