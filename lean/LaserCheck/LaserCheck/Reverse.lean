-- @ref LLP 0046.042#revision — closed Arm64 reverse selection.
-- Assumptions: typed extraction, valid exclusive edits, column to
-- pointer mapping, ABI and interpretation of the instruction subset.
import Lean.Meta.Reduce
import Lean.Meta.Tactic.Replace
import Lean.Elab.Tactic.Basic

namespace Laser.Reverse

abbrev Word := BitVec 64
abbrev Block := List Word

structure Bridge where
  columns : List Nat
  lo : Nat
  hi : Nat
  args : List Nat
  outputs : List Nat
  stride : Nat

structure Packet where
  lanes : Nat
  edit : List Bool
  nodes : List (Nat × Nat × Nat)
  results : List Nat
  bridge : Bridge
  code : List Nat

-- Initial state IDs 1..8 and column IDs 9..24 are fixed independently
-- of the number of inputs. Holes are invalid. Node 0 is the all-ones mask.
inductive Term where
  | state (i : Nat)
  | cell (i : Nat)
  | mask
  | band (a b : Term)
  | bor (a b : Term)
  | xor (a b : Term)
  | vand (a b : Term)
  | vbic (a b : Term)
  | vorr (a b : Term)
  | veor (a b : Term)

def eval (s row : Block) : Term → Word
  | .state i => s.getD i 0
  | .cell i => row.getD i 0
  | .mask => 0xffffffffffffffff
  | .band a b => eval s row a &&& eval s row b
  | .bor a b => eval s row a ||| eval s row b
  | .xor a b => eval s row a ^^^ eval s row b
  | .vand a b => eval s row a &&& eval s row b
  | .vbic a b => eval s row a &&& ~~~(eval s row b)
  | .vorr a b => eval s row a ||| eval s row b
  | .veor a b => eval s row a ^^^ eval s row b

theorem maskRight (x : Word) : x ^^^ 0xffffffffffffffff = ~~~x := BitVec.xor_allOnes
theorem maskLeft (x : Word) : 0xffffffffffffffff ^^^ x = ~~~x := by
  rw [BitVec.xor_comm, maskRight]

def portable (p : Packet) : Option (List Term) := do
  guard (p.nodes.length ≤ 256)
  let get := fun (env : List Term) (next i : Nat) =>
    if i == 0 then some Term.mask
    else if i ≤ p.lanes then some (.state (i-1))
    else if 9 ≤ i && i < 9 + 4*p.edit.length then some (.cell (i-9))
    else if 25 ≤ i && i < next then env[next-i-1]?
    else none
  let mut env := []
  let mut next := 25
  for (op,x,y) in p.nodes do
    let a ← get env next x
    let b ← get env next y
    let e ← match op with
      | 0 => some (Term.band a b)
      | 1 => some (Term.bor a b)
      | 2 => some (Term.xor a b)
      | _ => none
    env := e :: env
    next := next + 1
  guard (p.results.length == p.lanes + 4*p.edit.length)
  p.results.mapM (get env next)

abbrev Pair := Term × Term
structure Machine where
  regs : Nat → Option Pair
  mem : Nat → Pair
  advanced : Nat → Bool
  stored : Nat → Bool
  decremented : Bool

def put {α : Type} (f : Nat → α) (i : Nat) (x : α) (j : Nat) : α :=
  if i == j then x else f j

def scratchOK (j : Nat) : Bool := j < 8 || (j >= 16 && j < 32)

-- Test by reconstructing the *entire* permitted instruction. The
-- displacement in the paired operations is scaled by sixteen bytes.
def instruction (edit : List Bool) (flags : Bool) (m : Machine) (w : Nat) :
    Option Machine := do
  let n := edit.length
  let d := w % 32
  let a := w / 32 % 32
  let b := w / 65536 % 32
  if w == (if flags then 0xf1000400 else 0xd1000400) + 33*n then
    guard (!m.decremented)
    return {m with decremented := true}
  if w == 0xd1008000 + 33*d then
    guard (d < n && !m.advanced d)
    return {m with advanced := put m.advanced d true}
  guard (scratchOK d)
  if w / 0x1000000 == 0xad then
    let q := w / 1024 % 32
    guard (a < n && scratchOK q)
    let writeback := w / 0x800000 % 2 == 1
    let load := w / 0x400000 % 2 == 1
    guard (!writeback || !m.advanced a)
    let start := if m.advanced a then 0xad000000
                 else if writeback then 0xadbf0000 else 0xad3f0000
    guard (w == start + (if load then 0x400000 else 0) + 1024*q + 32*a + d)
    let t := {m with advanced := put m.advanced a (m.advanced a || writeback)}
    if load then
      guard (d != q)
      return {t with regs := put (put m.regs d (some (m.mem (2*a)))) q (some (m.mem (2*a+1)))}
    guard (edit.getD a false && !m.stored a)
    let x ← m.regs d
    let y ← m.regs q
    return {t with mem := put (put m.mem (2*a) x) (2*a+1) y, stored := put m.stored a true}
  guard (scratchOK a && scratchOK b)
  let x ← m.regs a
  let y ← m.regs b
  let op ← if w == 0x4e201c00 + 65536*b + 32*a + d then some Term.vand
       else if w == 0x4e601c00 + 65536*b + 32*a + d then
         some Term.vbic
       else if w == 0x4ea01c00 + 65536*b + 32*a + d then some Term.vorr
       else if w == 0x6e201c00 + 65536*b + 32*a + d then some Term.veor
       else none
  return {m with regs := put m.regs d (some (op x.1 y.1, op x.2 y.2))}

-- An undefined scratch read fails, regardless of the previous trip.
-- Only SUBS can set Z, and it must update the exact CBZ count register.
def machine (p : Packet) : Option (List Term) := do
  let n := p.edit.length
  guard (1 ≤ n && n ≤ 4 && [2,4,6,8].contains p.lanes)
  -- The same descriptor selects each source slot and result lane
  -- in the emitted bridge. Reject even a simultaneous permutation.
  guard (p.bridge.columns == List.range n && p.bridge.lo == n && p.bridge.hi == n+1 &&
    p.bridge.args == (List.range p.lanes).map (fun i => n + 2 + i) &&
    p.bridge.outputs == List.range p.lanes && p.bridge.stride == 4)
  let size := p.code.length
  guard (4 ≤ size && size ≤ 64)
  let count := size - 3
  guard (p.code.head? == some (0xb4000000 + 32*(size-1) + n))
  guard (p.code.getLast? == some 0xd65f03c0)
  let disp := 32*(524288 - count)
  let branch ← p.code[size-2]?
  let flags := branch == 0x54000001 + disp
  guard (flags || branch == 0xb5000000 + disp + n)
  let r := fun i => if 2*i < p.lanes then some (Term.state (2*i), Term.state (2*i+1)) else none
  let mem := fun i => (Term.cell (2*i), Term.cell (2*i+1))
  let init : Machine := ⟨r, mem, fun _ => false, fun _ => false, false⟩
  let m ← (p.code.tail.take count).foldlM (instruction p.edit flags) init
  guard m.decremented
  guard ((List.range n).all fun i => m.advanced i && m.stored i == p.edit.getD i false)
  let out ← (List.range (p.lanes / 2)).mapM m.regs
  return (out ++ (List.range (2*n)).map m.mem).flatMap (fun v => [v.1, v.2])

-- The wrapper supplies a view of each column partitioned at lo and
-- hi. Each row contains four words per column in parameter order,
-- starting with the row immediately below hi. The outside words are
-- framed explicitly. No algorithm consumes a row on an invalid span.
structure Frame where
  lengths : List Nat
  outside : Block
  rows : List Block
  state : Block

def applyRow (lanes : Nat) (ts : List Term) (s r : Block) :=
  let out := ts.map (eval s r)
  (out.take lanes, out.drop lanes)

def plain (lanes : Nat) (ts : List Term) (lo : Nat) :
    Nat → Block → List Block → Block × List Block
  | _, s, [] => (s, [])
  | i, s, r :: rs =>
    if i > lo then
      let (s',r') := applyRow lanes ts s r
      let (last,rest) := plain lanes ts lo (i-4) s' rs
      (last,r' :: rest)
    else (s,r :: rs)

-- machine has checked the complete control skeleton. Only the
-- validated decrement and B.NE/CBNZ can transfer to the top.
-- Propagate the actual count, independently of the list length.
def counted (lanes : Nat) (ts : List Term) :
    Nat → Block → List Block → Option (Block × List Block)
  | 0, s, rs => some (s,rs)
  | _+1, _, [] => none
  | n+1, s, r :: rs =>
    let (s',r') := applyRow lanes ts s r
    (counted lanes ts n s' rs).map fun (last,rest) => (last,r' :: rest)

def Agree (k a : List Term) : Prop :=
  ∀ s r, k.map (eval s r) = a.map (eval s r)

theorem trips (lanes lo : Nat) (k a : List Term) (h : Agree k a)
    (n hi : Nat) (s : Block) (rs : List Block)
    (size : rs.length = n) (span : hi = lo + 4*n) :
    counted lanes a n s rs = some (plain lanes k lo hi s rs) := by
  induction rs generalizing n hi s with
  | nil =>
    simp only [List.length_nil] at size
    subst n
    rfl
  | cons r rs ih =>
    cases n with
    | zero => simp at size
    | succ n =>
      have more : hi > lo := by omega
      have next : hi - 4 = lo + 4*n := by omega
      have same : applyRow lanes a s r = applyRow lanes k s r := by
        simp only [applyRow, h s r]
      simp only [counted, plain, ite_eq_left more, same, ih n (hi-4) _ (by simpa using size) next]
      rfl

def valid (lo hi : Nat) (lens : List Nat) : Bool :=
  lo ≤ hi && lens.all (hi ≤ ·) && (hi-lo) % 4 == 0

def result (f : Frame) (v : Block × List Block) : Frame := {f with state := v.1, rows := v.2}

def reference (p : Packet) (k : List Term) (lo hi : Nat) (f : Frame) : Frame :=
  if lo > hi || f.lengths.any (hi > ·) || (hi-lo) % 4 != 0 then f
  else result f (plain p.lanes k lo hi f.state f.rows)

def selected (p : Packet) (a : List Term) (lo hi : Nat) (f : Frame) : Option Frame :=
  if valid lo hi f.lengths then
    (counted p.lanes a ((hi-lo)/4) f.state f.rows).map (result f)
  else some f

def Extent (lo hi n : Nat) : Prop :=
  ∀ base k : Nat, base + 8*hi < 2^64 → k < n →
    let cursor := base + 8*hi - 32*k
    cursor = base + 8*(lo + 4*(n-k)) ∧
    cursor = (base + 8*hi - 32*(k+1)) + 32 ∧
    base + 8*lo ≤ cursor - 32 ∧ cursor ≤ base + 8*hi ∧
    cursor < 2^64 ∧ base + 8*hi - 32*n = base + 8*lo ∧
    0 < n-k ∧ n-k < 2^64

def Call (p : Packet) (k a : List Term) : Prop :=
  ∀ lo hi f, (valid lo hi f.lengths → f.rows.length = (hi-lo)/4) →
    selected p a lo hi f = some (reference p k lo hi f) ∧
    (valid lo hi f.lengths → Extent lo hi ((hi-lo)/4))

theorem calls (p : Packet) (k a : List Term) (h : Agree k a) : Call p k a := by
  intro lo hi f size
  have guards : (lo > hi || f.lengths.any (hi > ·) || (hi-lo) % 4 != 0) =
      !valid lo hi f.lengths := by
    apply Bool.eq_iff_iff.mpr
    simp [valid, gt_iff_lt]
  unfold selected reference
  rw [guards]
  cases good : valid lo hi f.lengths with
  | false => simp
  | true =>
    have ok := good
    simp only [valid, Bool.and_eq_true, decide_eq_true_eq, beq_iff_eq] at ok
    have span : hi = lo + 4*((hi-lo)/4) := by omega
    constructor
    · simp only [Bool.not_true, ite_true, Bool.false_eq_true, ite_false,
        trips _ _ k a h _ _ _ _ (size good) span, Option.map_some]
    · intro _ base j bound more
      dsimp only
      omega

-- Shape and frame are additional postconditions of the very same
-- call. The substitution theorem above covers malformed row values
-- too. For a well-formed call this lemma rules out any truncation
-- or extension of the modeled state or of any processed row.
def Shaped (p : Packet) (s : Block) (rs : List Block) : Prop :=
  s.length = p.lanes ∧ ∀ r ∈ rs, r.length = 4*p.edit.length

theorem plainShape (p : Packet) (k : List Term)
    (arity : k.length = p.lanes + 4*p.edit.length)
    (lo hi : Nat) (s : Block) (rs : List Block) (fit : Shaped p s rs) :
    let out := plain p.lanes k lo hi s rs
    out.2.length = rs.length ∧ Shaped p out.1 out.2 := by
  induction rs generalizing s hi with
  | nil => exact ⟨rfl,fit⟩
  | cons r rs ih =>
    by_cases more : hi > lo
    · have step : Shaped p (applyRow p.lanes k s r).1 rs := by
        refine ⟨?_, fun t h => fit.2 t (List.mem_cons_of_mem _ h)⟩
        simp [applyRow, arity]
      have size : (applyRow p.lanes k s r).2.length = 4*p.edit.length := by
        simp [applyRow, arity]
      obtain ⟨len,hs,rows⟩ := ih (hi-4) _ step
      simp only [plain, ite_eq_left more, Shaped, List.length_cons, len, hs,
        List.forall_mem_cons, size, true_and]
      exact rows
    · simp only [plain, ite_eq_right more, true_and]
      exact fit

def Preserves (p : Packet) (k : List Term) : Prop :=
  ∀ lo hi f, f.lengths.length = p.edit.length → Shaped p f.state f.rows →
    let out := reference p k lo hi f
    out.lengths = f.lengths ∧ out.outside = f.outside ∧
      out.rows.length = f.rows.length ∧ Shaped p out.state out.rows

theorem preserves (p : Packet) (k : List Term)
    (arity : k.length = p.lanes + 4*p.edit.length) : Preserves p k := by
  intro lo hi f _ fit
  dsimp only [reference]
  split
  · exact ⟨rfl,rfl,rfl,fit⟩
  · exact ⟨rfl,rfl,plainShape p k arity lo hi _ _ fit⟩

def WidthStep (p : Packet) (k a : List Term) :=
  k.length = p.lanes + 4*p.edit.length ∧ Agree k a

def Claim (p : Packet) : Prop :=
  match portable p, machine p with
  | some k, some a => Agree k a ∧ Call p k a ∧ Preserves p k
  | _, _ => False

def Step (p : Packet) : Prop :=
  match portable p, machine p with
  | some k, some a => WidthStep p k a
  | _, _ => False

theorem prove (p : Packet) (h : Step p) : Claim p := by
  unfold Step at h
  unfold Claim
  cases hk : portable p <;> cases ha : machine p <;> simp [hk, ha] at h ⊢
  exact ⟨h.2, calls p _ _ h.2, preserves p _ h.1⟩

open Lean Elab Tactic in
elab "decode_reverse" : tactic => liftMetaTactic1 fun g => do
  let goal ← g.getType
  unless goal.isAppOf ``Step do throwError "expected a reverse step"
  let p := goal.appArg!
  let k ← Meta.reduce (mkApp (mkConst ``portable) p)
  let a ← Meta.reduce (mkApp (mkConst ``machine) p)
  unless k.isAppOf ``Option.some && a.isAppOf ``Option.some do
    throwError "invalid portable transfer or reverse machine body"
  g.replaceTargetDefEq (mkApp3 (mkConst ``WidthStep) p k.appArg! a.appArg!)

end Laser.Reverse
