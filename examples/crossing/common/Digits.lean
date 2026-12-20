-- @ref LLP 0049.017.014#chunk-contracts
import Traverse

-- Express the result as 16 independently queryable four-bit fields.
namespace Digits
open Route Wide Masks ScanLaw Chunks Traverse

def digit (x i : Nat) := x / 16^i % 16

theorem divide (v : Q) (j n i : Nat) (h : i < n) :
    packAt v j n / 256^i % 256 = (get v (j+i)).toNat := by
  induction n generalizing i j with
  | zero => omega
  | succ n ih =>
    rw [packAt]
    have bound := (get v j).toNat_lt
    cases i with
    | zero =>
      rw [Nat.pow_zero,Nat.div_one,Nat.add_mul_mod_self_left,Nat.mod_eq_of_lt bound]
      rfl
    | succ i =>
      rw [Nat.pow_succ',←Nat.div_div_eq_div_mul,
        show ((get v j).toNat + 256 * packAt v (j+1) n)/256 = packAt v (j+1) n by omega,
        ih _ _ (by omega),show j+1+i=j+(i+1) by omega]

theorem unpack {v : Q} (ok : BooleanLanes v) (i : Fin 16) :
    digit (moveD (shrink v)).toNat i.val = (v i).toNat % 16 := by
  let j := i.val/2
  have h : j < 8 := by unfold j;omega
  have e := divide (shrink v) 0 8 j h
  rw [Nat.zero_add,Wide.get,dite_eq_left (show j < 16 by omega)] at e
  simp only [shrink,h,ite_true] at e
  have lane (x : Nat) (lt : x < 16) : get v x = 0 ∨ get v x = 255 := by
    rw [Wide.get,dite_eq_left lt]
    exact ok _
  have a := lane (2*j) (by omega)
  have b := lane (2*j+1) (by omega)
  have bound : packAt (shrink v) 0 8 < 2^64 := packBound _ _ 8
  rw [digit,moveD,BitVec.toNat_ofNat,Nat.mod_eq_of_lt bound]
  have bit : v i = get v i.val := by simp [Wide.get]
  rw [bit]
  have p : 16^(2*j) = 256^j := (Nat.pow_mul ..)
  rcases (show i.val = 2*j ∨ i.val = 2*j+1 by unfold j;omega) with hi|hi
  · rw [hi,p]
    rcases a with x|x <;> rcases b with y|y <;> rw [x,y] at e <;> rw [x] <;>
      simp [UInt8.toNat_ofNat] at e ⊢ <;> omega
  · rw [hi,Nat.pow_succ,p,←Nat.div_div_eq_div_mul]
    rcases a with x|x <;> rcases b with y|y <;> rw [x,y] at e <;> rw [y] <;>
      simp [UInt8.toNat_ofNat] at e ⊢ <;> omega

def trigger (k : Mode) (b : UInt8) :=
  decide (ScanLaw.stop b) || (k == .delegate && !(decide (b < 128)))

theorem triggerOff (k : Mode) (b : UInt8) : trigger k b = false ↔ allowed k b := by
  cases k <;> simp [trigger,allowed]

def first (w : Word) := (List.ofFn (fun i : Fin 16 => digit w.toNat i.val != 0)).findIdx id

theorem locate (k : Mode) (v : Q) : first (result k v) = (List.ofFn v).findIdx (trigger k) := by
  have each (i : Fin 16) : ((colors k v i = 0 ∨ colors k v i = 255) ∧
      (colors k v i = 0 ↔ allowed k (v i))) := by
    cases k
    · exact byte .mixed (v i)
    · exact byte .delegate (v i)
  have eq : (fun i : Fin 16 => digit (result k v).toNat i.val != 0) = trigger k ∘ v := by
    funext i
    rw [result,unpack (fun j => (each j).1)]
    have h := (triggerOff k (v i)).trans (each i).2.symm
    simp only [Function.comp_apply]
    rcases (each i).1 with z|z <;> rw [z] at h ⊢ <;> simp_all only [UInt8.reduceToNat,Nat.reduceMod] <;> grind
  rw [first,eq,←List.map_ofFn,List.findIdx_map];rfl

theorem stopIndex (xs : List UInt8) :
    xs.findIdx (trigger .mixed) = (Prefix.scan xs).count := by
  induction xs with
  | nil => rfl
  | cons b bs ih =>
    rw [List.findIdx_cons,Prefix.scan,ih]
    simp [trigger,ScanLaw.stop,Prefix.cat,Nat.add_comm 1]
    split <;> rfl

theorem clean {k xs} (good : Glide.Good k xs) : List.findIdx (trigger k) xs = xs.length :=
  List.findIdx_eq_length_of_false (fun b mem => (triggerOff _ _).mpr (good b mem))

-- Decode a real cut. Absolute first trigger is relative to the input,
-- even with identical triggers in different blocks.
theorem index {p k a xs m y pre rest} (h : End p k a xs m y pre rest)
    (view : ByteLeaf.View (ByteView.read m) a xs) (taken : y.pc = loc p (hit k)) :
    first (y.s.r (out k)) < 16 ∧
    pre.length + first (y.s.r (out k)) = xs.findIdx (trigger k) := by
  obtain ⟨rfl,st,_,why⟩ := h
  rcases why with ⟨_,_,full,bad,reg,_,_,_⟩|⟨_,_,_,other⟩
  · have data := Window.suffixView view pre.length
    rw [List.drop_left] at data
    rw [reg,locate,Window.window data full,List.findIdx_append,clean st.passed,
      ite_eq_right (by omega)]
    have less : (rest.take 16).findIdx (trigger k) < 16 := by
      apply Nat.lt_of_not_ge
      intro large
      apply bad
      have len : (rest.take 16).length = 16 := by simp [Nat.min_eq_left full]
      have le : (rest.take 16).findIdx (trigger k) ≤ (rest.take 16).length :=
        List.findIdx_le_length
      have same := List.findIdx_eq_length.mp (show (rest.take 16).findIdx (trigger k) =
        (rest.take 16).length by omega)
      intro b mem
      apply (triggerOff _ _).mp
      exact same b mem
    rw [List.findIdx_take] at less ⊢
    omega
  · rcases other with ⟨eq,_⟩|⟨rfl,eq,_⟩ <;> rw [taken] at eq
    · cases k <;> simp [loc,hit,tail] at eq
    · simp [loc,hit] at eq

def Positioned (k : Mode) (p : ByteLeaf.Text) :=
  Verified k p ∧ ∀ {a xs m y pre rest}, End p k a xs m y pre rest →
    ByteLeaf.View (ByteView.read m) a xs → y.pc = loc p (hit k) →
    first (y.s.r (out k)) < 16 ∧ pre.length + first (y.s.r (out k)) =
      if k = .mixed then (Prefix.scan xs).count else xs.findIdx (trigger .delegate)

theorem supply {p k} (code : Linked k p) : Positioned k p := by
  refine ⟨verify code,?_⟩
  intro a xs m y pre rest h view taken
  obtain ⟨lt,eq⟩ := index h view taken
  refine ⟨lt,?_⟩
  cases k
  · exact eq.trans (stopIndex _)
  · exact eq

end Digits
