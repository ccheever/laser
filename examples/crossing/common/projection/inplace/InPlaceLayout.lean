-- @ref LLP 0049.017.014#chunk-contracts
import PageRead
import SplitSites

namespace InPlace
open O2.ISA ReaderISA ReaderISA.Sample
set_option maxHeartbeats 2500000
set_option maxRecDepth 12000

-- Two read-only outputs at the original worker addresses, writable
-- reply, and all caller and helper bodies at the extracted PCs.
def code (p b : Nat) (w : List I) :=
  let d := p-b
  if b ≤ p ∧ d < 4*w.length then
    some (some (AsmCore.Perm.rx,()),(w[d/4]?.getD 0).extractLsb' (8*(d%4)) 8)
  else none

def text (p : Nat) :=
  code p Split.indexed.base Split.indexed.code <|>
  code p IndexRead.indexed.base (words IndexRead.indexed) <|>
  code p Split.unfolded.base Split.unfolded.code <|>
  code p IndexRead.unfolded.base (words IndexRead.unfolded) <|>
  code p Split.swap.base Split.swap.code <|>
  code p Split.forked.base Split.forked.code <|>
  code p Split.relay.base Split.relay.code

def region (p : Nat) := (24576 ≤ p ∧ p < 24608) ∨ (28672 ≤ p ∧ p < 28704)
instance (p) : Decidable (region p) := by unfold region; infer_instance

def layout (v : Nat → UInt8) : Mem :=
  ⟨fun p => if region p.toNat then some (some (.ro,()),(v p.toNat).toBitVec)
            else if 40000 ≤ p.toNat ∧ p.toNat < 40008 then some (some (.rw,()),255)
            else text p.toNat⟩

def memory (t : Arm.S) := layout fun i =>
  if i < 28672 then Arm.Graph.byteOf t 24576 (i-24576)
  else Arm.Graph.byteOf t 28672 (i-28672)

def static := layout fun _ => 0

def Fetch (w : List I) (b : Nat) :=
  ∀ i : Fin w.length, let p := loc (uv b) i
    p.toNat%4 = 0 ∧ static.canExec p 4 ∧ static.read32 p = w[i]

instance (w b) : Decidable (Fetch w b) := by unfold Fetch; infer_instance

def Site (c : Split.Caller) (a : IndexRead.Code) :=
  Fetch c.code c.base ∧ Fetch (words a) a.base
instance (c a) : Decidable (Site c a) := by unfold Site; infer_instance

theorem same (t : Arm.S) : Stable static (memory t) := by
  constructor
  · intro p
    by_cases h : region p.toNat <;>
      simp only [static,memory,layout,AsmCore.Mem.perm,h,↓reduceIte]
  intro p ex
  by_cases h : region p.toNat
  · simp only [static,layout,AsmCore.Mem.perm,h,ite_true] at ex; contradiction
  simp only [static,memory,layout,h,ite_false]

theorem rights (t : Arm.S) {base : Nat} (pos : base = 24576 ∨ base = 28672) :
    Region t (memory t) base 1 := by
  refine ⟨by omega,?_,?_⟩
  · intro i bound
    have h : region (base+i) := by unfold region; omega
    simp only [StageISA.octets,AsmCore.Mem.read8,memory,layout,uv,BitVec.toNat_ofNat,
      Nat.mod_eq_of_lt (show base+i < 2^64 by omega),ite_eq_left h]
    rcases pos with rfl | rfl
    · rw [ite_eq_left (by omega),Nat.add_sub_cancel_left]
    rw [ite_eq_right (by omega),Nat.add_sub_cancel_left]
  intro i bound
  rw [AsmCore.Mem.canRead,Stable.allMeta,Bool.and_true]
  apply permitted
  intro j small
  have h : region (base+i+j) := by unfold region; omega
  simp only [AsmCore.Mem.perm,memory,layout,shifted (show base+i+j < 2^64 by omega),ite_eq_left h]
  rfl

theorem apart {base : Nat} (pos : base = 24576 ∨ base = 28672) (i : Nat) (small : i < 32*1) :
    ¬Within (uv 40000) 8 (uv (base+i)) := by
  rintro ⟨j,h,eq⟩
  have bound := congrArg BitVec.toNat eq
  rw [shifted (by omega),uv,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega)] at bound
  omega

local macro "route" : tactic =>
  `(tactic| exact ⟨by decide,by decide,⟨by decide,rfl,by intro h; cases h⟩⟩)

theorem forward : Split.Front Split.indexed IndexRead.indexed := by route
theorem backward : Split.Front Split.unfolded IndexRead.unfolded := by route
theorem rescheduled : Split.Front Split.swap IndexRead.unfolded := by route
theorem branched : Split.Front Split.forked IndexRead.unfolded := by route

theorem alternatives : Site Split.swap IndexRead.unfolded ∧ Site Split.forked IndexRead.unfolded :=
  by decide

#print axioms rescheduled
#print axioms branched
#print axioms alternatives
theorem present : Site Split.indexed IndexRead.indexed ∧ Site Split.unfolded IndexRead.unfolded :=
  by decide

#print axioms forward
#print axioms backward
#print axioms present
end InPlace
