-- @ref LLP 0049.017.014#chunk-contracts
import WireFlow

namespace Wires
open O2.ISA Arm64
set_option maxHeartbeats 1600000

-- The recognizer has no authority. Even the register class, condition
-- and local displacement of its proposal are checked by Matches.
def targetAt (i : Nat) (d : U) := (uv (i*4)+d).toNat / 4

def suggest (i : Nat) (w : I) : Node :=
  match decode w with
  | some (.logicalShift m _ (.gpr d) _ (.gpr x) _ _) =>
    .effect (.move (m == .W32) d x)
  | some (.addSubShift _ _ d (.gpr x) (.gpr y) _ _) =>
    .effect (.sub (match d with | .gpr r => some r | _ => none) x y)
  | some (.condSelect m _ (.gpr d) (.gpr x) (.gpr y) c) =>
    .effect (.sel (m == .W32) (c == .CS) d x y)
  | some (.bCond c d) => .fork (c == .CS) (targetAt i d)
  | some (.b d) => .go (targetAt i d)
  | _ => .go i

-- A consumer of Wn observes only the low 32 bits. Normalize on both
-- sides. The resulting trees are compared by structural equality.
def project : V → V
  | .select l r a b => .select l r (project a) (project b)
  | .word x => project x
  | x => cut x

theorem projection (s : K) (x : V) : (project x).eval s = narrow (x.eval s) := by
  induction x <;> simp only [project,cutValue,V.eval, *,narrow,lowWiden] <;> try rfl
  split <;> rfl

inductive Need where
  | full (x : V)
  | word (x : V)

def Need.holds (s : K) (u : U) : Need → Prop
  | .full x => u = x.eval s
  | .word x => low u = low (x.eval s)

def agree (x : V) : Option Need → Bool
  | none => true
  | some (.full y) => decide (x = y)
  | some (.word y) => decide (project x = project y)

theorem matchValue (s : K) {x : V} {y : Need} (h : agree x (some y)) :
    y.holds s (x.eval s) := by
  cases y with
  | full v => exact congrArg (V.eval s) (of_decide_eq_true h : x = v)
  | word v =>
    have eq := congrArg (V.eval s) (of_decide_eq_true h : project x = project v)
    rw [projection,projection] at eq
    have small := congrArg low eq
    simp only [narrow,lowWiden] at small
    exact small

abbrev Demand := R → Option Need

def Agrees (r : Output) (d : Demand) :=
  ∀ i : Fin 32, let k := BitVec.ofNat 5 i.val
    agree (r k) (d k) = true

instance (r d) : Decidable (Agrees r d) := by unfold Agrees; infer_instance

def Accepted (p : List Node) (d : Demand) (fuel : Nat) :=
  match run p fuel 0 start with
  | some r => Agrees r d
  | none => False

instance (p d n) : Decidable (Accepted p d n) := by
  unfold Accepted
  split <;> infer_instance

def Binds (d : Demand) (s t : K) :=
  ∀ i v, d i = some v → v.holds s (t.x i)

def Works (w : List I) (endAt : Nat) (d : Demand) :=
  ∀ s : K, ∃ t, Leg w 0 s (some endAt) t ∧ t.mem = s.mem ∧ t.sp = s.sp ∧ Binds d s t

theorem certified {w p d fuel} (matchWords : Matches w p) (nonempty : 0 < p.length)
    (accept : Accepted p d fuel) : Works w p.length d := by
  intro s
  unfold Accepted at accept
  split at accept
  · next r done =>
    obtain ⟨t,path,mem,stack,regs⟩ := sound matchWords fuel (initial s) done
    refine ⟨t,path.resolve_left (fun h => (Nat.ne_of_gt nonempty) h.1.symm),mem,stack,?_⟩
    intro i v someV
    have g := accept ⟨i.toNat,i.isLt⟩
    simp only [BitVec.ofNat_toNat,BitVec.setWidth_eq,someV] at g
    rw [← regs i]
    exact matchValue s g
  contradiction

def plan (w : List I) (n : Nat) := (w.take n).mapIdx suggest

def Checks (w : List I) (n : Nat) (d : Demand) :=
  let p := plan w n
  p.length = n ∧ 0 < n ∧ Matches w p ∧ Accepted p d (n+1)

instance (w n d) : Decidable (Checks w n d) := by unfold Checks; infer_instance

theorem checked {w n d} (h : Checks w n d) : Works w n d := by
  obtain ⟨len,nonempty,ok,yes⟩ := h
  exact len ▸ certified ok (len.symm ▸ nonempty) yes

#print axioms projection
#print axioms checked
end Wires
