-- @ref LLP 0049.017.014#register-returns
import Owner
namespace Fused.Witness
open O2.ISA LaserP.Retention
set_option maxHeartbeats 4800000
set_option maxRecDepth 18000

-- One owner, one issued name and two words. Keep the high bits of
-- the C position dirty, read word 1 and publish to an odd address.
def initial : Store 1 :=
  ⟨fun _ => [1,2,3,4,5,6,7,8], some 0, 0, fun _ => none, false⟩

def data : Nat → BitVec 8
  | 64 => 7
  | 72 | 80 | 128 | 132 | 160 | 176 => 1
  | 96 => 160
  | 104 => 176
  | 112 => 184
  | 120 => 192
  | 97 | 105 | 113 | 121 => 16
  | 136 | 140 | 184 => 8
  | 192 => 1
  | 193 => 2
  | 194 => 3
  | 195 => 4
  | 196 => 5
  | 197 => 6
  | 198 => 7
  | 199 => 8
  | _ => 0

def textByte (w : List I) (d : Nat) : BitVec 8 :=
  (w[d/4]?.getD 0).extractLsb' (8 * (d%4)) 8

def image : O2.ISA.Mem := ⟨fun a =>
  if a.toNat ≥ readerPC.toNat then
    some (some (.rx,()), textByte reader (a.toNat - readerPC.toNat))
  else if a.toNat ≥ bridgePC.toNat then
    some (some (.rx,()), textByte bridge (a.toNat - bridgePC.toNat))
  else if 4096 ≤ a.toNat ∧ a.toNat < 4352 then
    some (some (.rw,()), data (a.toNat - 4096))
  else none⟩

def input : K :=
  ⟨⟨fun r => match r.toNat with
     | 0 => 4096
     | 1 => 7
     | 2 => 1
     | 3 => 0xdeadbeef00000001
     | 4 => 4321
     | 30 => 8192
     | _ => 0⟩, 0x20000, {}, image⟩

theorem disjoint (p : U) (h : Owns input p) : ¬Within (input.x 4) 4 p := by
  change Within 4096 144 p ∨ Within 4256 8 p ∨ Within 4272 4 p ∨
    Within 4280 4 p ∨ Within 4288 8 p at h
  rintro ⟨j,hj,eq⟩
  change p = 4321 + uv j at eq
  rcases h with ⟨i,hi,hi'⟩ | ⟨i,hi,hi'⟩ | ⟨i,hi,hi'⟩ | ⟨i,hi,hi'⟩ | ⟨i,hi,hi'⟩
  all_goals
    rw [eq,←BitVec.toNat_inj] at hi'
    simp [uv] at hi'
    omega

theorem locked : Locked (BankSites.after initial []) input 7 := by
  constructor
  · constructor <;> rfl
  · rfl
  · rfl
  · rfl
  · rfl
  · intro i h
    change i < 1 at h
    obtain rfl : i = 0 := by omega
    rfl
  · intro i h
    change i < 1 at h
    obtain rfl : i = 0 := by omega
    rfl
  · intro i h
    obtain rfl : i = 0 := by omega
    rfl
  · intro i h
    change i < 2 at h
    have : i = 0 ∨ i = 1 := by omega
    rcases this with rfl | rfl <;> rfl
  · intro i h _
    change i < 1 at h
    obtain rfl : i = 0 := by omega
    exact ⟨0,rfl,rfl⟩
  · intro id b live
    change (if id = 1 then some (0 : Fin 1) else none) = some b at live
    split at live
    · rename_i h; subst id; exact ⟨0,by decide,rfl⟩
    contradiction
  · intro b
    have eq : b = 0 := Subsingleton.elim _ _
    rw [eq]; rfl
  · intro b; exact Nat.le_refl 8
  · intro b i ok
    have eq : b = 0 := Subsingleton.elim _ _
    subst b
    change i < 8 at ok
    have : i = 0 ∨ i = 1 ∨ i = 2 ∨ i = 3 ∨ i = 4 ∨ i = 5 ∨ i = 6 ∨ i = 7 := by omega
    rcases this with rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl <;> rfl
  exact disjoint

def valid (w : List I) (base : U) : Bool :=
  (List.range w.length).all fun i =>
    let a := loc base i
    a.toNat % 4 == 0 && image.canExec a 4 && image.read32 a == w[i]?.getD 0

theorem loaded {w : List I} {base : U} (ok : valid w base) : Loaded w image base := by
  intro i h
  have inside := List.mem_range.mpr h
  have yes := List.all_eq_true.mp ok i inside
  simp only [Bool.and_eq_true,beq_iff_eq,List.getElem?_eq_getElem h,Option.getD_some] at yes
  exact ⟨yes.1.1,yes.1.2,yes.2⟩

theorem both : Loaded bridge image bridgePC ∧ Loaded reader image readerPC := by
  exact ⟨loaded (by decide +kernel),loaded (by decide +kernel)⟩

theorem realCall : Copied input (some 0x08070605) := by
  have run := acquiredCopy (b:=0) (s:=input) (incarnation:=7) initial [] rfl rfl
    (by decide) rfl rfl locked (fun _ _ => rfl) both.1 both.2
  have eq : (if Event.release (initial.issued+1) ∈ ([] : List (Event 1)) then none
      else observe (initial.bank 0) (input.w 3).toNat) = some 0x08070605 := by decide +kernel
  rw [eq] at run
  exact run

-- Same retained allocation. A caller from another incarnation supplies
-- an unmapped destination. The proof has no output permission to spend.
def foreign : K := (input.set 1 9).set 4 0

theorem realRefusal : Copied foreign none ∧ ¬foreign.mem.canWrite (foreign.x 4) 4 := by
  have h : Locked (BankSites.after initial []) foreign 7 := by
    have away : ∀ p, Owns foreign p → ¬Within (foreign.x 4) 4 p := by
      intro p h
      change Within 4096 144 p ∨ Within 4256 8 p ∨ Within 4272 4 p ∨
        Within 4280 4 p ∨ Within 4288 8 p at h
      rintro ⟨j,hj,eq⟩
      change p = 0 + uv j at eq
      rcases h with ⟨i,hi,hi'⟩ | ⟨i,hi,hi'⟩ | ⟨i,hi,hi'⟩ | ⟨i,hi,hi'⟩ | ⟨i,hi,hi'⟩
      all_goals
        rw [eq,←BitVec.toNat_inj] at hi'
        simp [uv] at hi'
        omega
    exact ⟨by constructor <;> rfl,locked.owner,locked.aligned,locked.capacity,locked.banks,
      locked.ids,locked.pins,locked.sizes,locked.payload,locked.sound,locked.complete,
      locked.lengths,locked.fits,locked.bytes,away⟩
  have no : copyRequest foreign 7 (BankSites.after initial []) = none := by rfl
  have wr : Output foreign (copyRequest foreign 7 (BankSites.after initial [])) := by
    rw [no]
    intro _ he; contradiction
  have run := readLocked h wr both.1 both.2
  rw [no] at run
  exact ⟨run,by decide +kernel⟩

#print axioms realRefusal
#print axioms realCall
end Fused.Witness
