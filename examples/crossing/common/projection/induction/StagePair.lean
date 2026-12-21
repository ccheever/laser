-- @ref LLP 0049.017.014#chunk-contracts
import Represent
import DeliveredPair

namespace StageISA
open O2.ISA
set_option maxHeartbeats 1800000

def regs (s : K) : Route.State := {r := fun i => s.x (BitVec.ofNat 5 i)}
def octets (m : Mem) : Octets.Mem := fun i => UInt8.ofBitVec (m.read8 (uv i))

theorem represents (m : Mem) : Represents m (octets m) := fun _ _ => rfl

variable {a b : Staging.Image} {x y t : K} {v : Octets.View} {src old : Publication.Pair}

theorem success {src old : ByteArray} (h : Staging.Grant (regs x) v src old)
    (r : Represents x.mem v.mem) (done : Call a x t) :
    Represents t.mem (Staging.output a (regs x) v).mem ∧ t.mem.read64 (x.x 4) = 1 := by
  have ok : accept x := h.length
  obtain ⟨size,fit⟩ := h.span
  change src.size = 8*(len x/2) at size
  have left : (x.x 0).toNat+src.size < 2^64 := h.room
  have right : (x.x 2).toNat+old.size < 2^64 := h.space
  refine ⟨?_,done.1.2.1.trans (ite_eq_left ok)⟩
  rw [done.1.1.image,buffer,answer,ite_eq_left ok,ite_eq_left ok]
  exact (r.move (v := v) a.pair _ _ _ (by omega) (by omega)).write _ _ (Nat.le_of_lt h.reply)

-- Both calls consume the same mapped bytes. The host can replace the
-- argument registers between them but cannot reset the destination.
structure Available (a : Staging.Image) (x : K) (n : Nat) : Prop where
  code : Loaded (words a) x.mem (uv a.base)
  rights : Rights x
  reply : x.mem.canRead (x.x 4) 8
  read : accept x → x.mem.canRead (x.x 2) n

def resume (y t : K) := {y with mem := t.mem}

theorem Available.resume {n} (h : Available b y n) (same : x.mem = y.mem)
    (done : Call a x t) : Available b (StageISA.resume y t) n := by
  have st : Stable y.mem t.mem := same ▸ done.1.1.fixed
  exact ⟨st.loaded _ h.code,h.rights.replace st,(st.read _ _).trans h.reply,
    fun ok => (st.read _ _).trans (h.read ok)⟩

def Observed (a : Staging.Image) (x t : K) (flag : U) :=
  Call a x t ∧ t.mem.canRead (x.x 4) 8 ∧ t.mem.read64 (x.x 4) = flag

def Exact (x y : K) (n : Nat) := 4*len x = 32*n ∧ 4*len y = 32*n

def extract (x y : K) (n : Nat) (m : Mem) : Publication.Pair :=
  ⟨Staging.bytes (octets m) (x.x 2) (32*n),Staging.bytes (octets m) (y.x 2) (32*n)⟩

theorem takeBytes (m : Octets.Mem) (p : U) {n k} (h : n ≤ k) :
    Staging.bytes m p n = (Staging.bytes m p k).extract 0 n := by
  apply ByteArray.ext
  apply Array.ext
  · simp [Staging.bytes,Nat.min_eq_left h]
  intro i _ _
  simp [Staging.bytes]

theorem active {n} (m : Mem) (hi : 32*n ≤ old.incoming.size) (ha : 32*n ≤ old.across.size) :
    extract x y n m = DeliveryLaw.active n
      (Twin.readBack (regs x) (regs y) old ⟨octets m,[]⟩) := by
  rw [extract,takeBytes _ _ hi,takeBytes _ (y.x 2) ha]
  rfl

-- Read flags and active bytes from CPU memory. The host-level branch
-- and reads between calls are explicit premises of the interpretation.
inductive Sent (a b : Staging.Image) (x y : K) (n : Nat) :
    Option Publication.Pair → Prop where
  | first (t : K) (miss : Observed a x t 0) : Sent a b x y n none
  | second (t u : K) (left : Observed a x t 1) (miss : Observed b (resume y t) u 0) :
      Sent a b x y n none
  | both (exactSize : Exact x y n) (t u : K) (left : Observed a x t 1) (right : Observed b (resume y t) u 1)
      (rd : u.mem.canRead (x.x 2) (32*n) ∧ u.mem.canRead (y.x 2) (32*n)) :
      Sent a b x y n (some (extract x y n u.mem))

theorem observe {n} (h : Available a x n) (done : Call a x t) :
    Observed a x t (answer x) :=
  ⟨done,(done.1.1.fixed.read _ _).trans h.reply,done.1.2.1⟩

-- This theorem has no K interpreter premise. Both active lengths
-- must match the publication request, even if more space is readable.
theorem pair {n} (one : Checked a) (two : Checked b) (r : Represents x.mem v.mem)
    (loan : Twin.Loan (regs x) (regs y) v src old) (first : Available a x (32*n))
    (later : accept x → x.mem = y.mem ∧ Available b y (32*n))
    (hi : src.incoming.size = 32*n) (ha : src.across.size = 32*n) :
    Sent a b x y n (if accept x ∧ accept y then some src else none) := by
  obtain ⟨t,left⟩ := installed one first.rights first.code
  have firstFlag := observe first left
  unfold answer at firstFlag
  by_cases yes : accept x
  · rw [ite_eq_left yes] at firstFlag
    obtain ⟨same,h⟩ := later yes
    have avail := h.resume same left
    obtain ⟨u,right⟩ := installed two avail.rights avail.code
    have nextFlag := observe avail right
    change Observed b (resume y t) u (if accept y then 1 else 0) at nextFlag
    by_cases yes' : accept y
    · rw [ite_eq_left yes'] at nextFlag
      have ready := loan.ready ⟨yes,yes'⟩
      have mem := (success ready.first r left).1
      have after := (success (x := resume y t) (Twin.after a ready) mem right).1
      have bound : (y.x 2).toNat+old.across.size < 2^64 := ready.second.space
      have bound' : (x.x 2).toNat+old.incoming.size < 2^64 := ready.first.space
      have equal : Twin.copiedPair a b (regs x) (regs y) v old =
          Twin.readBack (regs x) (regs y) old ⟨octets u.mem,[]⟩ := by
        unfold Twin.copiedPair Twin.readBack
        exact congr (congrArg Publication.Pair.mk (after.bytes (represents _) _ _ bound'))
          (after.bytes (represents _) _ _ bound)
      have fixed := left.1.1.fixed.next right.1.1.fixed
      have size : Exact x y n :=
        ⟨ready.first.width.symm.trans hi,ready.second.width.symm.trans ha⟩
      have done := Sent.both (a:=a) (b:=b) size t u firstFlag nextFlag
        ⟨(fixed.read _ _).trans (first.read yes),(right.1.1.fixed.read _ _).trans (avail.read yes')⟩
      obtain ⟨_,_,inc,aft,_⟩ := Publication.installed src old
        ⟨ready.first.span.2,ready.second.span.2⟩
      rw [hi] at inc
      rw [ha] at aft
      have lim₁ := ready.first.span.2
      have lim₂ := ready.second.span.2
      rw [hi] at lim₁
      rw [ha] at lim₂
      rw [active _ lim₁ lim₂,←equal,Twin.staged a b ready,DeliveryLaw.active,inc,aft] at done
      rw [ite_eq_left ⟨yes,yes'⟩]
      exact done
    rw [ite_eq_right yes'] at nextFlag
    rw [ite_eq_right (fun e => yes' e.2)]
    exact .second t u firstFlag nextFlag
  rw [ite_eq_right yes] at firstFlag
  rw [ite_eq_right (fun e => yes e.1)]
  exact .first t firstFlag

theorem Observed.agree {i j : U} {u : K} (one : Observed a x t i) (two : Observed a x u j) :
    i = j ∧ t.mem = u.mem := by
  have eq := one.1.1.1.image.trans two.1.1.1.image.symm
  exact ⟨one.2.2.symm.trans (by rw [eq,two.2.2]),eq⟩

theorem Sent.unique {n l r} (one : Sent a b x y n l) (two : Sent a b x y n r) :
    l = r := by
  cases one <;> cases two <;> try rfl
  · rename_i _ miss _ _ _ left _ _
    exact False.elim ((by decide : (0:U) ≠ 1) (miss.agree left).1)
  · rename_i _ _ left miss _ _ _ next right _
    rw [resume,(left.agree next).2] at miss
    exact False.elim ((by decide : (0:U) ≠ 1) (miss.agree right).1)
  · rename_i _ _ _ left _ _ _ miss
    exact False.elim ((by decide : (0:U) ≠ 1) (miss.agree left).1)
  · rename_i _ _ _ left right _ _ _ next miss
    rw [resume,(left.agree next).2] at right
    exact False.elim ((by decide : (0:U) ≠ 1) (miss.agree right).1)
  · rename_i _ _ _ left right _ _ _ _ next other _
    rw [resume,(left.agree next).2] at right
    rw [(right.agree other).2]

end StageISA
