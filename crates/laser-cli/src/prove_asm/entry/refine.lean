-- @ref LLP 0049.019.004#revision — relate *which* edge is taken to
-- the actual result. One scalar parameter, no views, no calls. The
-- model of control is independent of the address-set certificates.
namespace Block
open Laser.Dispatch
set_option maxHeartbeats 10000000
set_option maxRecDepth 16384

inductive Scalar where
  | input
  | lit (n : Nat)
  | binary (op : MathOp) (a b : Scalar)
  | choose (v y z : Scalar)
  | shr (a : Scalar) (k : Nat)

def value (x : Word) : Scalar → Word
  | .input => x
  | .lit n => BitVec.ofNat 32 n
  | .binary op a b => operate op (value x a) (value x b)
  | .choose v y z => if value x v = 0 then value x y else value x z
  | .shr v n => value x v >>> n

def liftE : E → Scalar
  | .arg _ => .input
  | .lit n => .lit n
  | .calc op a b => .binary op (liftE a) (liftE b)
  | .choose v y z => .choose (liftE v) (liftE y) (liftE z)
  | .clip e => liftE e
  | .sample _ => .lit 0

theorem liftOk (x : Word) (v : E) :
    value x (liftE v) = v.eval (fun _ => x) (fun _ => 0) := by
  induction v <;> simp only [value, liftE, E.eval, *]
  rfl

def restrict (m : Nat) (x : Word) := x &&& BitVec.ofNat 32 m

-- Push the demanded bits down to the actual input. A mask is an
-- overapproximation and the caller has to justify it on both sides.
def needs (m : Nat) (bits : Word) : Scalar → Bool
  | .input => decide (restrict m bits = bits)
  | .lit _ => true
  | .choose .. => false
  | .shr a k => needs m (bits <<< k) a
  | .binary op a b =>
    match op, a, b with
    | .band, _, .lit n => needs m (bits &&& BitVec.ofNat 32 n) a
    | .band, .lit n, _ => needs m (bits &&& BitVec.ofNat 32 n) b
    | .bxor, _, _ => needs m bits a && needs m bits b
    | _, _, _ => needs m (BitVec.allOnes 32) a && needs m (BitVec.allOnes 32) b

theorem demanded (m : Nat) (x bits : Word) (v : Scalar) (h : needs m bits v = true) :
    value (restrict m x) v &&& bits = value x v &&& bits := by
  induction v generalizing bits with
  | input =>
    have h := of_decide_eq_true (show decide (restrict m bits = bits) = true from h)
    unfold restrict at h
    rw [value, value, restrict, BitVec.and_assoc, BitVec.and_comm _ bits, h]
  | lit => rfl
  | choose => exact nomatch h
  | shr a k ih =>
    rw [needs] at h
    have eq := congrArg (fun t : Word => t >>> k) (ih _ h)
    simp only [BitVec.ushiftRight_and_distrib] at eq
    apply BitVec.eq_of_getLsbD_eq
    intro i hi
    have atBit := congrArg (fun t : Word => t.getLsbD i) eq
    simp only [value, BitVec.getLsbD_and, BitVec.getLsbD_ushiftRight,
      BitVec.getLsbD_shiftLeft] at *
    grind
  | binary op a b ha hb =>
    rw [value, value]
    simp only [needs] at h
    split at h
    · rename_i n
      simp only [value, operate, BitVec.and_assoc, BitVec.and_comm (BitVec.ofNat 32 n) bits]
      exact ha _ h
    · rename_i n _
      simp only [value, operate]
      rw [BitVec.and_comm (BitVec.ofNat 32 n) (value _ _), BitVec.and_comm (BitVec.ofNat 32 n) (value _ _),
        BitVec.and_assoc, BitVec.and_assoc (value x _), BitVec.and_comm (BitVec.ofNat 32 n) bits]
      exact hb _ h
    · have l := ha _ (Bool.and_eq_true _ _ |>.mp h).1
      have r := hb _ (Bool.and_eq_true _ _ |>.mp h).2
      apply BitVec.eq_of_getLsbD_eq
      intro i hi
      have l' := congrArg (fun t : Word => t.getLsbD i) l
      have r' := congrArg (fun t : Word => t.getLsbD i) r
      simp only [operate, BitVec.getLsbD_and, BitVec.getLsbD_xor] at l' r' ⊢
      grind
    · have l := ha _ (Bool.and_eq_true _ _ |>.mp h).1
      have r := hb _ (Bool.and_eq_true _ _ |>.mp h).2
      simp only [BitVec.and_allOnes] at l r
      rw [l,r]

def closed (m : Nat) := needs m (BitVec.allOnes 32)

theorem factor (x : Word) (m : Nat) (v : Scalar) (h : closed m v = true) :
    value (restrict m x) v = value x v := by
  simpa only [BitVec.and_allOnes] using demanded m x _ v h

abbrev Terms := List (Scalar × Nat)

def offset (x : Word) : Terms → Int
  | [] => 0
  | (v,k)::tail => ↑((value x v).toNat * 2^k : Nat) + offset x tail

theorem sameOffset (x : Word) (m : Nat) (ts : Terms)
    (h : ts.all (fun t => closed m t.1) = true) :
    offset (restrict m x) ts = offset x ts := by
  induction ts with
  | nil => rfl
  | cons head tail ih =>
    obtain ⟨v,k⟩ := head
    simp only [List.all_cons, Bool.and_eq_true] at h
    rw [offset, offset, factor x m v h.1, ih h.2]

-- Every decision retains both continuations and the exact predicate.
-- The PC base cancels from both sides of a relative address comparison.
inductive Tree where
  | fail
  | done (v : Scalar)
  | branch (bias : Int) (terms : Terms) (yes no : Tree)

def Tree.run (x : Word) : Tree → Option Word
  | .fail => none
  | .done v => some (value x v)
  | .branch d terms y n =>
    if (d + offset x terms) % 2^64 = 0 then y.run x else n.run x

def Tree.closedAt (m : Nat) : Tree → Bool
  | .fail => true
  | .done v => closed m v
  | .branch _ ts y n => (ts.all fun t => closed m t.1) && y.closedAt m && n.closedAt m

theorem Tree.factors (m : Nat) (t : Tree) (h : t.closedAt m = true) (x : Word) :
    t.run (restrict m x) = t.run x := by
  induction t with
  | fail => rfl
  | done v => exact congrArg some (factor x m v h)
  | branch d ts yes no hy hn =>
    simp only [closedAt, Bool.and_eq_true] at h
    rw [run, run, sameOffset x m ts h.1.1, hy h.1.2, hn h.2]

def test (v : Scalar) (y n : Tree) := Tree.branch 0 [(v,0)] y n

def reference : Trace → Tree
  | .done (.lit 0) v => .done (liftE v)
  | .zero v a b => test (liftE v) (reference a) (reference b)
  | _ => .fail

theorem referenceOk (t : Trace) (x v : Word) (h : (reference t).run x = some v)
    (mem : Memory) :
    t.run (fun _ => x) mem (fun _ => 0) 0 = (0,v,mem) := by
  induction t with
  | done s e =>
    cases s <;> try contradiction
    rename_i k
    cases k <;> try contradiction
    simp only [reference,Tree.run,liftOk,Option.some.injEq] at h
    rw [Trace.run, h]; rfl
  | zero e a b ha hb =>
    have lt := (value x (liftE e)).isLt
    have same : (0 + offset x [(liftE e,0)]) % 2^64 = 0 ↔ value x (liftE e) = 0 := by
      simp only [offset, Nat.pow_zero, Nat.mul_one, Int.add_zero, Int.zero_add]
      rw [Int.emod_eq_of_lt (by omega) (by omega)]
      exact ⟨fun p => BitVec.eq_of_toNat_eq (by simpa using p), fun p => by simp [p]⟩
    simp only [reference, test, Tree.run, same, liftOk] at h
    rw [Trace.run]
    by_cases z : e.eval (fun _ => x) (fun _ => 0) = 0
    · exact (ite_eq_left z).trans (ha (by rwa [ite_eq_left z] at h))
    · exact (ite_eq_right z).trans (hb (by rwa [ite_eq_right z] at h))
  | _ => contradiction

def agrees (m : Nat) (a b : Tree) : Bool :=
  a.closedAt m && b.closedAt m &&
  (List.range (m+1)).all fun n =>
    let x := BitVec.ofNat 32 n
    (a.run x).isSome && a.run x == b.run x

theorem complete (a b : Tree) (m : Nat) (h : agrees m a b = true) (x : Word) :
    ∃ v, a.run x = some v ∧ b.run x = some v := by
  simp only [agrees, Bool.and_eq_true, List.all_eq_true, beq_iff_eq] at h
  have small : (restrict m x).toNat ≤ m := by
    rw [restrict, BitVec.toNat_and, BitVec.toNat_ofNat]
    exact Nat.le_trans Nat.and_le_right (Nat.mod_le _ _)
  have z := h.2 _ (List.mem_range.mpr (Nat.lt_succ_of_le small))
  simp only [BitVec.ofNat_toNat, BitVec.setWidth_eq, a.factors m h.1.1 x,
    b.factors m h.1.2 x] at z
  cases e : a.run x with
  | none => simp [e] at z
  | some v => exact ⟨v,rfl,z.2.symm.trans e⟩

inductive Cell where
  | raw
  | data (v : Scalar)
  | code (base : Int) (terms : Terms)
  | out
  | unset

abbrev Registers := List (Nat × Cell)
def get (s : Registers) (i : Nat) := (s.lookup i).getD Cell.unset
def lowWord (s : Registers) (i : Nat) : Option Scalar :=
  match get s i with
  | .raw => some .input
  | .data v => some v
  | _ => none

abbrev Edges := List (Nat × List Nat)

-- A missing case fails. Each arm tests the actual computed address,
-- retaining the original path condition even across a join.
def dispatch (base : Int) (ts : Terms) (go : Nat → Tree) : List Nat → Tree
  | [] => .fail
  | t::tail => .branch (base - ↑(4*t : Nat)) ts (go t) (dispatch base ts go tail)

def walk (ws : Words) (edges : Edges) (fuel pc : Nat) (s : Registers)
    (flag out : Option Scalar) : Tree := Id.run do
  let fuel+1 := fuel | return .fail
  let some w := ws[pc]? | return .fail
  if w ≥ 2^32 then return .fail
  let a := rn w
  let b := rm w
  let d := w%32
  let go := fun t => walk ws edges fuel t s flag out
  -- An update is never a write to ZR, SP, LR or a preserved slot.
  let put := fun cell => if d < 18 then walk ws edges fuel (pc+1) ((d,cell)::s) flag out
                         else Tree.fail
  if w == 0xd503201f then return go (pc+1)
  if w &&& 0x9f000000 == 0x10000000 then
    return put (.code (Route.base ws ⟨pc,[]⟩) [])
  if w &&& 0xfffffc1f == 0xd61f0000 then
    let .code base ts := get s a | return .fail
    let some dests := edges.lookup pc | return .fail
    if !(dests.all fun t => labels.contains t && pc < t && t < ws.length) then return .fail
    return dispatch base ts go dests
  if w &&& 0xffe00000 == 0x8b000000 then
    let .code base ts := get s a | return .fail
    let .data k := get s b | return .fail
    return put (.code base ((k,w/1024%64)::ts))
  if w &&& 0xffe0ffe0 == 0xaa0003e0 then return put (get s b)
  if w &&& 0xfffffc1f == 0x7100001f then
    let some v := lowWord s a | return .fail
    return walk ws edges fuel (pc+1) s (some v) out
  if w &&& 0xffe0ec00 == 0x9a800000 then
    if a ≥ 18 || b ≥ 18 then return .fail
    let some v := flag | return .fail
    let (y,n) := if w/4096%2 == 0 then (a,b) else (b,a)
    return test v (put (get s y)) (put (get s n))
  if w &&& 0xffe0fc00 == 0x1ac02400 then
    let some v := lowWord s a | return .fail
    let some (.lit k) := lowWord s b | return .fail
    return put (.data (.shr v (k%32)))
  let some ins := Laser.Entry.decode pc w | return .fail
  match ins with
  | .ret =>
    let .data (.lit 0) := get s 0 | return .fail
    let some v := out | return .fail
    return .done v
  | .jump t => return go t
  | .test r zero t =>
    let some v := lowWord s r | return .fail
    let (y,n) := if zero then (t,pc+1) else (pc+1,t)
    return test v (go y) (go n)
  | .imm _ _ k => return put (.data (.lit k))
  | .copy true _ r =>
    let some v := lowWord s r | return .fail
    return put (.data v)
  | .binary true op _ l r =>
    let some x := lowWord s l | return .fail
    let some y := lowWord s r | return .fail
    return put (.data (.binary op x y))
  | .offset true op _ r k =>
    let some v := lowWord s r | return .fail
    return put (.data (.binary op v (.lit k)))
  | .mem false r addr 0 =>
    let .out := get s addr | return .fail
    let some v := lowWord s r | return .fail
    if out.isSome then return .fail
    return walk ws edges fuel (pc+1) s flag (some v)
  | _ => return .fail

def actual := walk words branches words.length 0 [(0,.raw),(1,.out)] none none
def portableResult := portable 257 (start true 0 params) 0 program
def expected := (portableResult.map reference).getD .fail
theorem checked : agrees mask actual expected = true := by decide +kernel

theorem refinement (x : Word) (mem : Memory) :
    ∃ t v, portableResult = some t ∧ actual.run x = some v ∧
      t.run (fun _ => x) mem (fun _ => 0) 0 = (0,v,mem) := by
  obtain ⟨v,m,p⟩ := complete _ _ _ checked x
  unfold expected at p
  cases h : portableResult with
  | none => rw [h] at p; contradiction
  | some t =>
    rw [h] at p
    exact ⟨t,v,rfl,m,referenceOk t x v p mem⟩

#print axioms refinement
end Block
end Laser.Entry
