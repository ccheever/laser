-- @ref LLP 0049.017.014#chunk-contracts
import StagePair
import OneRow

namespace StageISA.Example
open O2.ISA
set_option maxHeartbeats 2400000
set_option maxRecDepth 15000

-- Populate one address space with BOTH installed bodies and both
-- outputs of the linked Ultra example. The shared reply starts stale.
def payload (src : Publication.Pair) (i : Nat) : Option (Option (AsmCore.Perm × Unit) × BitVec 8) :=
  let val := (OneRow.initial src).mem i
  if (18432 ≤ i ∧ i < 18464) ∨ (22528 ≤ i ∧ i < 22560) then some (some (.ro,()),val.toBitVec)
  else if (32768 ≤ i ∧ i < 32819) ∨ (36864 ≤ i ∧ i < 36899) then some (some (.rw,()),val.toBitVec)
  else if 40000 ≤ i ∧ i < 40008 then some (some (.rw,()),255)
  else none

def code (i : Nat) (a : Staging.Image) :=
  let d := i-a.base
  if a.base ≤ i ∧ d < 4*(words a).length then
    some (some (AsmCore.Perm.rx,()),((words a)[d/4]?.getD 0).extractLsb' (8*(d%4)) 8)
  else none

def image (l r : Staging.Image) (src : Publication.Pair) : Mem :=
  ⟨fun p => if p.toNat < 65536 then payload src p.toNat
            else code p.toNat l <|> code p.toNat r⟩

def entry (m : Mem) (s : Route.State) : K :=
  ⟨⟨fun r => s.r r.toNat⟩,4096,Arm64.PState.zero,m⟩

def left (m : Mem) := entry m OneRow.a
def right (m : Mem) (cap : Nat) := entry m (OneRow.b.set 3 (uv cap))

variable {l r a b : Staging.Image} {src : Publication.Pair}

-- Only the narrow prefix of caller memory below the text matters here.
theorem loan (hi : src.incoming.size = 32) (ha : src.across.size = 32)
    (cap : Nat) (ok : cap = 7 ∨ cap = 8) :
    let m := image l r src
    Twin.Loan (regs (left m)) (regs (right m cap)) ⟨octets m,[]⟩ src OneRow.old := by
  have h := OneRow.room src hi ha
  dsimp only
  constructor
  · constructor
    · intro i small
      change UInt8.ofBitVec ((image l r src).read8 (uv (18432+i))) = _
      rw [← h.first.source i small]
      change _ = (OneRow.initial src).mem (18432+i)
      simp only [AsmCore.Mem.read8,image,uv,BitVec.toNat_ofNat,Nat.mod_eq_of_lt
        (show 18432+i < 2^64 by omega),payload]
      repeat' first | rfl | rw [ite_eq_left (by omega)] | rw [ite_eq_right (by omega)]
    · intro i small
      change i < 51 at small
      change UInt8.ofBitVec ((image l r src).read8 (uv (32768+i))) = _
      rw [← h.first.dest i small]
      change _ = (OneRow.initial src).mem (32768+i)
      simp only [AsmCore.Mem.read8,image,uv,BitVec.toNat_ofNat,Nat.mod_eq_of_lt
        (show 32768+i < 2^64 by omega),payload]
      repeat' first | rfl | rw [ite_eq_left (by omega)] | rw [ite_eq_right (by omega)]
    all_goals try rw [hi]
    all_goals (try unfold Octets.Apart) <;>
      dsimp only [regs,left,right,entry,K.x,Arm64.RegFile.read] <;> decide
  · constructor
    · intro i small
      change UInt8.ofBitVec ((image l r src).read8 (uv (22528+i))) = _
      rw [← h.second.source i small]
      change _ = (OneRow.initial src).mem (22528+i)
      simp only [AsmCore.Mem.read8,image,uv,BitVec.toNat_ofNat,Nat.mod_eq_of_lt
        (show 22528+i < 2^64 by omega),payload]
      repeat' first | rfl | rw [ite_eq_left (by omega)] | rw [ite_eq_right (by omega)]
    · intro i small
      change i < 35 at small
      change UInt8.ofBitVec ((image l r src).read8 (uv (36864+i))) = _
      rw [← h.second.dest i small]
      change _ = (OneRow.initial src).mem (36864+i)
      simp only [AsmCore.Mem.read8,image,uv,BitVec.toNat_ofNat,Nat.mod_eq_of_lt
        (show 36864+i < 2^64 by omega),payload]
      repeat' first | rfl | rw [ite_eq_left (by omega)] | rw [ite_eq_right (by omega)]
    all_goals try rw [ha]
    all_goals rcases ok with rfl|rfl <;> (try unfold Octets.Apart) <;>
      dsimp only [regs,left,right,entry,K.x,Arm64.RegFile.read] <;> decide
  all_goals rcases ok with rfl|rfl <;> simp only [hi,ha,Twin.Clears,Octets.Apart] <;>
      dsimp only [regs,left,right,entry,K.x,Arm64.RegFile.read] <;> decide

def empty : Publication.Pair := ⟨.empty,.empty⟩

def Fetch (l r a : Staging.Image) :=
  ∀ i : Fin (words a).length, let p := loc (uv a.base) i
    p.toNat%4 = 0 ∧ (image l r empty).canExec p 4 ∧ (image l r empty).read32 p = (words a)[i]

instance (l r a : Staging.Image) : Decidable (Fetch l r a) := by unfold Fetch; infer_instance


theorem stable (l r : Staging.Image) (src : Publication.Pair) :
    Stable (image l r empty) (image l r src) := by
  constructor
  · intro p
    simp only [AsmCore.Mem.perm,image,payload]
    by_cases c : p.toNat < 65536 <;> by_cases a : (18432 ≤ p.toNat ∧ p.toNat < 18464) ∨ (22528 ≤ p.toNat ∧ p.toNat < 22560) <;>
    by_cases b : (32768 ≤ p.toNat ∧ p.toNat < 32819) ∨ (36864 ≤ p.toNat ∧ p.toNat < 36899) <;>
      simp only [a,b,c,↓reduceIte]
  intro p ex
  by_cases low : p.toNat < 65536
  · simp only [AsmCore.Mem.perm,image,low,ite_true,payload] at ex
    by_cases a : (18432 ≤ p.toNat ∧ p.toNat < 18464) ∨ (22528 ≤ p.toNat ∧ p.toNat < 22560) <;>
    by_cases b : (32768 ≤ p.toNat ∧ p.toNat < 32819) ∨ (36864 ≤ p.toNat ∧ p.toNat < 36899) <;>
    by_cases c : 40000 ≤ p.toNat ∧ p.toNat < 40008 <;>
      simp only [a,b,c,↓reduceIte] at ex <;> contradiction
  simp only [image,ite_eq_right low]

theorem loaded (h : Fetch l r a) : Loaded (words a) (image l r src) (uv a.base) :=
  (stable l r src).loaded _ fun i hi => h ⟨i,hi⟩

theorem permit {m : Mem} {test : Option AsmCore.Perm → Bool} {x : U} {n : Nat}
    (f : ∀ i, i < n → test (m.perm (x+uv i))) : m.allPerm test x n := by
  induction n generalizing x with
  | zero => rfl
  | succ n ih =>
    rw [AsmCore.Mem.allPerm,Bool.and_eq_true]
    have z := f 0 (by omega)
    rw [show x+uv 0 = x from BitVec.add_zero _] at z
    refine ⟨z,ih ?_⟩
    intro i lt
    rw [BitVec.add_assoc,show 1#64 + uv i = uv (1+i) from (BitVec.ofNat_add 1 i).symm]
    exact f _ (by omega)


def fromSource (i : Nat) := (18432 ≤ i ∧ i < 18464) ∨ (22528 ≤ i ∧ i < 22560)
def toDest (i : Nat) := (32768 ≤ i ∧ i < 32819) ∨ (36864 ≤ i ∧ i < 36899)

theorem source {i} (h : fromSource i) :
    (image l r src).perm (uv i) = some .ro := by
  unfold fromSource at h
  simp only [AsmCore.Mem.perm,image,uv,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show i < 2^64 by omega),
    ite_eq_left (show i < 65536 by omega),payload,ite_eq_left h]

theorem dest {i} (h : toDest i ∨ (40000 ≤ i ∧ i < 40008)) :
    (image l r src).perm (uv i) = some .rw := by
  unfold toDest at h
  simp only [AsmCore.Mem.perm,image,uv,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show i < 2^64 by omega),
    ite_eq_left (show i < 65536 by omega),payload]
  rw [ite_eq_right (by omega)]
  by_cases w : (32768 ≤ i ∧ i < 32819) ∨ (36864 ≤ i ∧ i < 36899)
  · rw [ite_eq_left w]
  rw [ite_eq_right w,ite_eq_left (by omega)]

theorem room {x n : Nat} (h : ∀ i, x ≤ i → i < x+n → toDest i ∨ (40000 ≤ i ∧ i < 40008)) :
    (image l r src).canRead (uv x) n ∧ (image l r src).canWrite (uv x) n := by
  rw [AsmCore.Mem.canRead,Stable.allMeta,Bool.and_true]
  constructor <;> apply permit <;> intro i lt <;>
    rw [uv,uv,←BitVec.ofNat_add,dest (h _ (by omega) (by omega))] <;> rfl

theorem payloadOK {x y : Nat} (h : ∀ i, x ≤ i → i < x+32 → fromSource i)
    (g : ∀ i, y ≤ i → i < y+32 → toDest i) : canMove (image l r src) (uv x) (uv y) 4 := by
  intro k hk
  rw [uv,uv,uv,←BitVec.ofNat_add,←BitVec.ofNat_add]
  refine ⟨?_,(room (fun _ _ _ => .inl (g _ (by omega) (by omega)))).2⟩
  rw [AsmCore.Mem.canRead,Stable.allMeta,Bool.and_true]
  apply permit
  intro j lt
  rw [uv,←BitVec.ofNat_add,source (h _ (by omega) (by omega))]
  rfl

theorem grants (i : Fetch l r a) (j : Fetch l r b) (cap : Nat) :
    let m := image l r src
    Available a (left m) 32 ∧
      Available b (right m cap) 32 := by
  have reply := room (l:=l) (r:=r) (src:=src) (x:=40000) (n:=8) (fun _ h g => .inr ⟨h,g⟩)
  dsimp only
  constructor
  · refine ⟨loaded i,⟨reply.2,fun _ => ?_⟩,reply.1,fun _ => ?_⟩
    · rw [show len (left (image l r src)) = 8 from (by rfl),show 8/2 = 4 by decide]
      exact payloadOK (l:=l) (r:=r) (src:=src) (x:=18432) (y:=32768) (fun _ h g => .inl ⟨h,g⟩)
        (fun _ h g => .inl ⟨h,by omega⟩)
    exact (room (x:=32768) (n:=32) (fun _ h g => .inl (.inl ⟨h,by omega⟩))).1
  refine ⟨loaded j,⟨reply.2,fun _ => ?_⟩,reply.1,fun _ => ?_⟩
  · rw [show len (right (image l r src) cap) = 8 from (by rfl),show 8/2 = 4 by decide]
    exact payloadOK (l:=l) (r:=r) (src:=src) (x:=22528) (y:=36864) (fun _ h g => .inr ⟨h,g⟩)
      (fun _ h g => .inr ⟨h,by omega⟩)
  exact (room (x:=36864) (n:=32) (fun _ h g => .inl (.inr ⟨h,by omega⟩))).1

end StageISA.Example
