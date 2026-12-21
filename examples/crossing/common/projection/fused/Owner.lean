-- @ref LLP 0049.017.014#register-returns
import Delivery
namespace Fused
open O2.ISA FindRow LaserP.Retention
set_option maxHeartbeats 3600000
set_option maxRecDepth 15000

-- The customer asks for the four bytes of the generation it acquired.
-- It knows no row index, cache of the current bank or machine register.
def byte (data : Bytes) (i : Nat) := (data[i]?.getD 0).toBitVec
def little (data : Bytes) (j : Nat) : I :=
  byte data (4*j+3) ++ byte data (4*j+2) ++ byte data (4*j+1) ++ byte data (4*j)
def observe (data : Bytes) (j : Nat) :=
  if 4*j+4 ≤ data.length then some (little data j) else none

variable {n : Nat} {owner : Store n} {s : K} {b : Fin n}

-- The writer owes this invariant. In particular, checking that a pin
-- lies in the slab cannot establish that it belongs to this reader.
def pitch (s : K) := (s.w 13).toNat
def octet (s : K) (b i : Nat) := s.x 11 + uv (4*(b*pitch s)+i)

structure Packed (owner : Store n) (s : K) : Prop where
  rows : BankSites.Rows owner s (s.x 5)
  equal : (s.w 6).toNat = size s
  banks : (s.w 10).toNat = n
  total : (s.w 12).toNat = n*pitch s
  lengths : ∀ b : Fin n, (s.mem.read32 (s.x 7 + uv (4*b.val))).toNat = (owner.bank b).length
  withinBank : ∀ b, (owner.bank b).length ≤ 4*pitch s
  bytes : ∀ b i, i < (owner.bank b).length →
    s.mem.read8 (octet s b.val i) = byte (owner.bank b) i

theorem stepped (p q : U) : cell p q = p + uv (4*q.toNat) := by
  rw [cell,BitVec.shiftLeft_eq_mul_twoPow,Nat.mul_comm,uv,BitVec.ofNat_mul]
  rw [BitVec.ofNat_toNat]
  rfl

theorem payload (a : Packed owner s) {bank : I} (which : bank.toNat = b.val)
    (fits : 4*(s.w 14).toNat+4 ≤ (owner.bank b).length) :
    atWord s 11 (index bank (s.w 13) (s.w 14)) = little (owner.bank b) (s.w 14).toNat := by
  let j := (s.w 14).toNat
  let ptr := cell (s.x 11) (index bank (s.w 13) (s.w 14))
  have same (k : Nat) (small : k < 4) :
      s.mem.read8 (ptr + uv k) = byte (owner.bank b) (4*j+k) := by
    have eq : ptr + uv k = octet s b.val (4*j+k) := by
      rw [show ptr = _ from stepped _ _,exactIndex,which,BitVec.add_assoc]
      unfold octet pitch
      rw [uv,uv,uv,←BitVec.ofNat_add]
      have arith : 4*(j+b.val*(s.w 13).toNat)+k = 4*(b.val*(s.w 13).toNat)+(4*j+k) := by omega
      rw [arith]
    rw [eq]
    exact a.bytes b _ (by unfold j; omega)
  unfold atWord AsmCore.Mem.read32
  rw [same 3 (by decide),same 2 (by decide),same 1 (by decide),same 0 (by decide)]
  rfl

theorem fetch (a : Packed owner s) {bank : I} (which : bank.toNat = b.val) :
    fetchBank s bank = encode (observe (owner.bank b) (s.w 14).toNat) := by
  have bankOk : bank.toNat < (s.w 10).toNat := by rw [a.banks,which]; exact b.isLt
  have len : (atWord s 7 (widen bank) >>> 2).toNat = (owner.bank b).length / 4 := by
    rw [atWord,stepped,wide,which,BitVec.toNat_ushiftRight,a.lengths,Nat.shiftRight_eq_div_pow]
  rw [fetchBank,ite_eq_right (Nat.not_le_of_lt bankOk),len,observe]
  split
  · rename_i short
    rw [ite_eq_right (by omega)]
    rfl
  rename_i long
  have room := a.withinBank b
  have ok : (s.w 14).toNat < pitch s := by omega
  have bound := Nat.mul_le_mul_right (pitch s) b.isLt
  rw [Nat.succ_mul] at bound
  have small : (index bank (s.w 13) (s.w 14)).toNat < (s.w 12).toNat := by
    rw [exactIndex,which,a.total]
    unfold pitch at *
    omega
  unfold pitch at ok
  have fits : 4*(s.w 14).toNat+4 ≤ (owner.bank b).length := by omega
  simp only [ite_eq_right (Nat.not_le_of_lt ok),lookup,ite_eq_right (Nat.not_le_of_lt small),
    ite_eq_left fits,payload a which fits]
  rfl

def request (s : K) (a : Store n) :=
  if s.x 2 = 0 ∨ s.x 2 ≠ s.x 3 ∨ s.x 4 = 0 then none else
  (read a (s.x 4).toNat).bind (fun data => observe data (s.w 14).toNat)

theorem selected (packed : Packed owner s) {v : Nat} (row : Result s v) :
    answer s v = encode (request s owner) := by
  unfold request
  split
  · rename_i bad
    have dead : ¬BankSites.ValidName s := by unfold BankSites.ValidName; grind
    rw [BankSites.absent packed.rows (.inl dead) row]
    rfl
  rename_i good
  have valid : BankSites.ValidName s := by unfold BankSites.ValidName; grind
  unfold LaserP.Retention.read
  cases lease : owner.lease (s.x 4).toNat with
  | none =>
    rw [BankSites.absent packed.rows (.inr lease) row]
    rfl
  | some bank =>
    obtain ⟨i,hi,rfl,_,value⟩ := BankSites.present packed.rows valid lease row
    have small : i < 2^32 := Nat.lt_trans hi (s.w 1).isLt
    have exactRow : (iv i).toNat = i := by simp [iv,Nat.mod_eq_of_lt small]
    have count : (iv i).toNat < (s.w 6).toNat := by rw [exactRow,packed.equal]; exact hi
    have address : cell (s.x 5) (widen (iv i)) = BankSites.pin (s.x 5) i := by
      rw [stepped,wide,exactRow]; rfl
    have which : (atWord s 5 (widen (iv i)) - 1).toNat = bank.val := by
      rw [atWord,address,BitVec.toNat_sub,value]
      have bound : bank.val < 2^32 :=
        Nat.lt_trans bank.isLt (packed.banks ▸ (s.w 10).isLt)
      simp
      omega
    simp only [answer,Nat.succ_ne_zero,ite_false,Nat.add_sub_cancel,
      ite_eq_right (Nat.not_le_of_lt count)]
    exact fetch packed which

-- What must remain unchanged while P holds the lock, including
-- unused rows and capacity. The result may be unaligned.
def Owns (s : K) (p : U) :=
  Within (s.x 0) 144 p ∨ Within (addr s 96) (8*(count s 128).toNat) p ∨
  Within (addr s 104) (4*(count s 128).toNat) p ∨ Within (addr s 112) (4*(count s 132).toNat) p ∨
  Within (addr s 120) (count s 140).toNat p

-- State the writer's obligation in terms of C fields, independently of
-- register preparation. Neither this predicate nor Owns uses arguments.
def idAt (s : K) (i : Nat) := s.mem.read64 (addr s 96 + uv (8*i))
def pinAt (s : K) (i : Nat) := s.mem.read32 (addr s 104 + uv (4*i))
def WordsAt (s : K) (offset : U) (len : Nat) :=
  ∀ i : Nat, i < len → s.mem.canRead (addr s offset + uv (4*i)) 4

structure Locked (a : Store n) (s : K) (incarnation : U) : Prop where
  header : Header s
  owner : addr s 64 = incarnation
  aligned : (count s 136).toNat % 4 = 0
  capacity : (count s 140).toNat = n*(count s 136).toNat
  banks : (count s 132).toNat = n
  ids : ∀ i, i < (count s 128).toNat → s.mem.canRead (addr s 96 + uv (8*i)) 8
  pins : WordsAt s 104 (count s 128).toNat
  sizes : WordsAt s 112 n
  payload : WordsAt s 120 ((count s 140).toNat / 4)
  sound : ∀ i, i < (count s 128).toNat → idAt s i ≠ 0 →
    ∃ b, a.lease (idAt s i).toNat = some b ∧ (pinAt s i).toNat = b.val+1
  complete : ∀ id b, a.lease id = some b →
    ∃ i, i < (count s 128).toNat ∧ (idAt s i).toNat = id
  lengths : ∀ b : Fin n, (s.mem.read32 (addr s 112 + uv (4*b.val))).toNat = (a.bank b).length
  fits : ∀ b, (a.bank b).length ≤ (count s 136).toNat
  bytes : ∀ b i, i < (a.bank b).length →
    s.mem.read8 (addr s 120 + uv (b.val*(count s 136).toNat+i)) = byte (a.bank b) i
  apart : ∀ p, Owns s p → ¬Within (s.x 4) 4 p

variable {incarnation : U}

theorem projectViews (h : Locked owner s incarnation) : Views (arguments s) := by
  have readers : (arguments s).w 1 = count s 128 := lowWiden _
  have rows : (arguments s).w 6 = count s 128 := lowWiden _
  have nBanks : (arguments s).w 10 = count s 132 := lowWiden _
  have words : (arguments s).w 12 = count s 140 >>> 2 := lowWiden _
  constructor
  · intro _ i hi
    rw [size,readers] at hi
    exact h.ids i hi
  · intro i hi
    rw [rows] at hi
    rw [stepped]
    exact h.pins i.toNat hi
  · intro i hi
    rw [nBanks,h.banks] at hi
    rw [stepped]
    exact h.sizes i.toNat hi
  · intro i hi
    rw [words,BitVec.toNat_ushiftRight,Nat.shiftRight_eq_div_pow] at hi
    rw [stepped]
    exact h.payload i.toNat hi

theorem projectTable (h : Locked owner s incarnation) : Packed owner (arguments s) := by
  have readers : (arguments s).w 1 = count s 128 := lowWiden _
  have rows : (arguments s).w 6 = count s 128 := lowWiden _
  have nBanks : (arguments s).w 10 = count s 132 := lowWiden _
  have words : (arguments s).w 12 = count s 140 >>> 2 := lowWiden _
  have width : (arguments s).w 13 = count s 136 >>> 2 := lowWiden _
  have exactWidth : (count s 136).toNat = 4 * pitch (arguments s) := by
    rw [pitch,width,BitVec.toNat_ushiftRight,Nat.shiftRight_eq_div_pow]
    have ok := h.aligned
    omega
  constructor
  · constructor
    · intro i bound live
      rw [size,readers] at bound
      exact h.sound i bound live
    · intro id b grant
      obtain ⟨i,bound,eq⟩ := h.complete id b grant
      exact ⟨i,by rw [size,readers]; exact bound,eq⟩
  · rw [rows,size,readers]
  · rw [nBanks,h.banks]
  · rw [words,BitVec.toNat_ushiftRight,Nat.shiftRight_eq_div_pow,h.capacity,exactWidth,
        Nat.mul_left_comm]
    omega
  · exact h.lengths
  · intro b; rw [←exactWidth]; exact h.fits b
  intro b i ok
  have stored := h.bytes b i ok
  rw [exactWidth,Nat.mul_left_comm] at stored
  exact stored

def copyRequest (s : K) (incarnation : U) (a : Store n) :=
  if incarnation = 0 ∨ incarnation ≠ s.x 1 ∨ s.x 2 = 0 then none else
  (read a (s.x 2).toNat).bind (fun data => observe data (s.w 3).toNat)

def Copied (s : K) (r : Option I) :=
  ∃ t, (∀ q prog, Path prog (s.place q (loc bridgePC 0)) (t.place q (s.x 30))) ∧
    Effect s t r ∧ ∀ p, Owns s p → t.mem.cells p = s.mem.cells p

theorem readLocked (locked : Locked owner s incarnation)
    (wr : Output s (copyRequest s incarnation owner))
    (entryCode : Loaded bridge s.mem bridgePC) (readCode : Loaded reader s.mem readerPC) :
    Copied s (copyRequest s incarnation owner) := by
  have same : request (arguments s) owner = copyRequest s incarnation owner := by
    have pos : (arguments s).w 14 = s.w 3 := lowWiden _
    rw [request,pos,copyRequest,←locked.owner]
    rfl
  obtain ⟨t,path,effect⟩ := completes locked.header (projectViews locked) wr entryCode readCode
    (fun _ row => (selected (projectTable locked) row).trans (congrArg encode same))
  exact ⟨t,path,effect,fun p h => effect.2.2.1 p (locked.apart p h)⟩

theorem acquiredCopy (a : Store n) (later : List (Event n)) (admitting : a.closed = false)
    (current : a.current = some b) (live : incarnation ≠ 0) (name : s.x 1 = incarnation)
    (id : (s.x 2).toNat = a.issued+1)
    (locked : Locked (BankSites.after a later) s incarnation)
    (wr : Output s (if Event.release (a.issued+1) ∈ later then none
      else observe (a.bank b) (s.w 3).toNat))
    (entryCode : Loaded bridge s.mem bridgePC) (readCode : Loaded reader s.mem readerPC) :
    Copied s (if Event.release (a.issued+1) ∈ later then none
      else observe (a.bank b) (s.w 3).toNat) := by
  have ok : ¬(incarnation = 0 ∨ incarnation ≠ s.x 1 ∨ s.x 2 = 0) := by
    rw [name]
    have nz : s.x 2 ≠ 0 := by
      intro h
      rw [h] at id
      exact Nat.succ_ne_zero _ id.symm
    simp only [live,nz,ne_eq,not_true_eq_false,or_self,not_false_eq_true]
  have eq : copyRequest s incarnation (BankSites.after a later) =
      (if Event.release (a.issued+1) ∈ later then none else observe (a.bank b) (s.w 3).toNat) := by
    rw [copyRequest,ite_eq_right ok,id,BankSites.after,(acquired a admitting current later).2]
    split <;> rfl
  rw [←eq] at wr ⊢
  exact readLocked locked wr entryCode readCode

-- Byte equality is not a license to substitute a different live bank.
theorem rejectWrongPin (h : Packed owner s) (i : Nat) (ok : i < size s)
    (live : tag s i ≠ 0) (grant : owner.lease (tag s i).toNat = some b) :
    (s.mem.read32 (BankSites.pin (s.x 5) i)).toNat = b.val + 1 := by
  obtain ⟨j,eq,value⟩ := h.rows.sound i ok live
  rw [grant] at eq
  exact (Option.some.inj eq).symm ▸ value

theorem rejectAlias {p : U} (retained : Owns s p) (hit : Within (s.x 4) 4 p) :
    ¬Locked owner s incarnation := fun h => h.apart p retained hit

theorem refuseOverlap (h : Within (s.x 4) 4 (s.x 0 + uv 143)) :
    ¬Locked owner s incarnation := by
  exact rejectAlias (.inl ⟨143,by decide,rfl⟩) h

#print axioms selected
#print axioms projectTable
#print axioms projectViews
#print axioms readLocked
#print axioms acquiredCopy
#print axioms rejectWrongPin
#print axioms rejectAlias
#print axioms refuseOverlap
end Fused
