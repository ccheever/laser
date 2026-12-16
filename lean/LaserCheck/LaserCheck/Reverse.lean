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

def readTransfer (extra : Option Nat) (p : Packet) : Option (List Term) := do
  guard (p.nodes.length ≤ 256)
  let get := fun (env : List Term) (next i : Nat) =>
    if i == 0 then some Term.mask
    else if i ≤ p.lanes then some (.state (i-1))
    else if 9 ≤ i && i < 9 + 4*p.edit.length then some (.cell (i-9))
    else if 512 ≤ i && i < 528 && extra == some ((i-512)/4) then
      some (.cell (16+(i-512)%4))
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

def portable := readTransfer none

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
def instruction (edit : List Bool) (countReg : Nat) (flags : Bool) (m : Machine) (w : Nat) :
    Option Machine := do
  let n := edit.length
  let d := w % 32
  let a := w / 32 % 32
  let b := w / 65536 % 32
  if w == (if flags then 0xf1000400 else 0xd1000400) + 33*countReg then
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

def startRow (p : Packet) : Machine :=
  let r := fun i => if 2*i < p.lanes then some (Term.state (2*i), Term.state (2*i+1)) else none
  let mem := fun i => (Term.cell (2*i), Term.cell (2*i+1))
  ⟨r, mem, fun _ => false, fun _ => false, false⟩

def finishRow (p : Packet) (m : Machine) : Option (List Term) := do
  let n := p.edit.length
  guard m.decremented
  guard ((List.range n).all fun i => m.advanced i && m.stored i == p.edit.getD i false)
  let out ← (List.range (p.lanes / 2)).mapM m.regs
  return (out ++ (List.range (2*n)).map m.mem).flatMap (fun v => [v.1, v.2])

-- An undefined scratch read fails, regardless of the previous trip.
-- Only SUBS can set Z, and it must update the exact CBZ count register.
def skeleton (p : Packet) (indexed : Bool) : Option (List Nat × Bool) := do
  let cols := p.edit.length
  let n := if indexed then cols+1 else cols
  guard (1 ≤ cols && cols ≤ 4 && [2,4,6,8].contains p.lanes)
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
  return (p.code.tail.take count, flags)

def machine (p : Packet) : Option (List Term) := do
  let (body,flags) ← skeleton p false
  let m ← body.foldlM (instruction p.edit p.edit.length flags) (startRow p)
  finishRow p m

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

-- @ref LLP 0046.043#revision — descriptor-controlled indexed reads.
namespace Laser.Reverse.Indexed

structure Plan where
  skip : Packet
  nodes : List (Nat × Nat × Nat)
  results : List Nat
  source : Nat
  offsetField : Nat
  descriptor : Nat
  baseSlot : Nat
  lengthSlot : Nat

abbrev Paths := List Term × List Term

def transfers (d : Plan) : Option Paths := do
  let a ← portable d.skip
  let b ← readTransfer (some d.source) {d.skip with nodes := d.nodes, results := d.results}
  return (a,b)

-- ldp wA,wB,[descriptor,#-16]! reads two words before any mutation.
-- The only way to reach the extra pair is through both comparisons.
def decode (d : Plan) : Option Paths := do
  let p := d.skip
  let n := p.edit.length
  guard (d.descriptor == n && d.source < n && d.baseSlot == d.source &&
         d.lengthSlot == d.source && d.offsetField < 2)
  let (body,flags) ← skeleton p true
  let op := instruction p.edit (n+1) flags
  let pre := body.takeWhile (fun w => w / 0x1000000 == 0xad && w / 0x400000 % 2 == 1)
  let init ← pre.foldlM op (startRow p)
  let pair :: cmn :: eq :: shift :: cmp :: hs :: add :: load :: rest := body.drop pre.length
    | none
  let x := pair % 32
  let y := pair / 1024 % 32
  let marker := if d.offsetField == 0 then y else x
  let raw := if d.offsetField == 0 then x else y
  let t := shift % 32
  let base := add % 32
  let a := load % 32
  let b := load / 1024 % 32
  let distance := eq / 32 % 524288
  guard ([x,y,t,base].all (fun i => 9 ≤ i && i ≤ 15))
  guard (x != y && scratchOK a && scratchOK b && a != b &&
         6 ≤ distance && distance ≤ 6 + rest.length)
  guard (pair == 0x29fe0000 + 1024*y + 32*n + x &&
         cmn == 0x3100041f + 32*marker &&
         eq == 0x54000000 + 32*distance &&
         shift == 0x53027c00 + 32*raw + t &&
         cmp == 0x6b00001f + 65536*(n+3) + 32*t &&
         hs == 0x54000002 + 32*(distance-3) &&
         add == 0x8b001400 + 65536*t + 32*(n+2) + base &&
         load == 0xad400000 + 1024*b + 32*base + a)
  let arm := rest.take (distance-6)
  guard (arm.all (fun w => w / 0x1000000 == 0x4e || w / 0x1000000 == 0x6e))
  let common := rest.drop (distance-6)
  let r := put (put init.regs a (some (.cell 16,.cell 17))) b (some (.cell 18,.cell 19))
  let taken ← arm.foldlM op {init with regs := r}
  let left ← finishRow p (← common.foldlM op init)
  let right ← finishRow p (← common.foldlM op taken)
  return (left,right)

-- Total, word-addressed columns. The bounds below justify the
-- restricted footprint. A read sees even a partially updated row.
abbrev Memory := Nat → Nat → Word
abbrev Descriptors := Nat → Fin (2^32)
abbrev State := Block × Memory

def row (m : Memory) (n i : Nat) : Block :=
  (List.range 16).map fun j => if j/4 < n then m (j/4) (i+j%4) else 0

def fetch (m : Memory) (c i : Nat) : Block :=
  [m c i, m c (i+1), m c (i+2), m c (i+3)]

def update (p : Packet) (i : Nat) (st : State) (terms : List Term) (extra : Block) : State :=
  let (s,r) := applyRow p.lanes terms st.1 (row st.2 p.edit.length i ++ extra)
  (s,fun c j => if p.edit.getD c false && i ≤ j && j < i+4 then
    r.getD (4*c+(j-i)) 0 else st.2 c j)

def kRow (d : Plan) (k : Paths) (g : Descriptors) (len i : Nat) (st : State) : State :=
  let mark := (g (i+(1-d.offsetField))).val
  let index := (g (i+d.offsetField)).val / 4
  if mark ≠ 0xffffffff ∧ index < len / 4 then
    update d.skip i st k.2 (fetch st.2 d.source (index*4))
  else update d.skip i st k.1 []

def asmRow (d : Plan) (a : Paths) (g : Descriptors) (cap i : Nat) (st : State) : State :=
  let w := (g (i+(1-d.offsetField))).val
  let t := (g (i+d.offsetField)).val / 4
  if (w+1) % 2^32 = 0 then update d.skip i st a.1 []
  else if t ≥ cap then update d.skip i st a.1 []
  else update d.skip i st a.2 (fetch st.2 d.baseSlot ((32*t)/8))

def Good (d : Plan) : Prop :=
  d.descriptor = d.skip.edit.length ∧ d.source < d.descriptor ∧
  d.baseSlot = d.source ∧ d.lengthSlot = d.source ∧ d.offsetField < 2

def Equal (d : Plan) (k a : Paths) : Prop :=
  Good d ∧ WidthStep d.skip k.1 a.1 ∧ WidthStep d.skip k.2 a.2

theorem same (d : Plan) (k a : Paths) (h : Equal d k a)
    (g : Descriptors) (len i : Nat) (st : State) :
    asmRow d a g (len/4) i st = kRow d k g len i st := by
  have mark := (g (i+(1-d.offsetField))).isLt
  have flags : ((g (i+(1-d.offsetField))).val+1) % 2^32 = 0 ↔
      (g (i+(1-d.offsetField))).val = 0xffffffff := by omega
  have scale : ∀ t : Nat, (32*t)/8 = t*4 := by intro t; omega
  have eq : ∀ u v, Agree u v → ∀ e, update d.skip i st u e = update d.skip i st v e := by
    intro u v agree e
    simp only [update, applyRow, agree _ _]
  simp only [asmRow, kRow, flags, scale, h.1.2.2.1, eq _ _ h.2.1.2, eq _ _ h.2.2.2]
  by_cases z : (g (i+(1-d.offsetField))).val = 0xffffffff
  · simp [z]
  · by_cases small : (g (i+d.offsetField)).val / 4 < len / 4
    · simp [z,small,Nat.not_le.mpr small]
    · simp [z,small,Nat.le_of_not_gt small]

def loopK (d : Plan) (k : Paths) (g : Descriptors) (len lo hi : Nat) (st : State) : State :=
  if hi > lo then loopK d k g len lo (hi-4) (kRow d k g len (hi-4) st)
  else st
termination_by hi
decreasing_by omega

def loopAsm (d : Plan) (a : Paths) (g : Descriptors) (cap : Nat) :
    Nat → Nat → State → State
  | 0, _, st => st
  | count+1, endByte, st =>
    loopAsm d a g cap count (endByte-16) (asmRow d a g cap ((endByte-16)/4) st)

def Framed (d : Plan) (lo hi : Nat) (s t : State) :=
  (s.1.length = d.skip.lanes → t.1.length = d.skip.lanes) ∧
  ∀ c j, d.skip.edit.getD c false = false ∨ j < lo ∨ hi ≤ j → t.2 c j = s.2 c j

theorem frameRow (d : Plan) (k a : Paths) (h : Equal d k a)
    (g : Descriptors) (len i : Nat) (st : State) :
    Framed d i (i+4) st (kRow d k g len i st) := by
  have upd : ∀ ts, ts.length = d.skip.lanes + 4*d.skip.edit.length →
      ∀ e, Framed d i (i+4) st (update d.skip i st ts e) := by
    intro ts size e
    constructor
    · simp [update,applyRow,size]
    · intro c j outside
      dsimp [update]
      split
      · rename_i eq
        simp only [Bool.and_eq_true,decide_eq_true_eq] at eq
        rcases outside with no | low | high
        · exact absurd eq.1.1 (by rw [no]; decide)
        · omega
        · omega
      · rfl
  simp only [kRow]
  split
  · exact upd _ h.2.2.1 _
  · exact upd _ h.2.1.1 _

theorem run (d : Plan) (k a : Paths) (h : Equal d k a)
    (g : Descriptors) (len lo n hi : Nat) (st : State) (span : hi = lo + 4*n) :
    loopAsm d a g (len/4) n (4*hi) st = loopK d k g len lo hi st ∧
    Framed d lo hi st (loopK d k g len lo hi st) := by
  induction n generalizing hi st with
  | zero =>
    have stop : ¬ hi > lo := by omega
    rw [loopK,ite_eq_right stop]
    exact ⟨rfl,fun x => x,fun _ _ _ => rfl⟩
  | succ n ih =>
    have more : hi > lo := by omega
    have cursor : 4*hi-16 = 4*(hi-4) := by omega
    have addr : 4*(hi-4)/4 = hi-4 := by omega
    rw [loopK,ite_eq_left more,loopAsm,cursor,addr,same d k a h]
    obtain ⟨eq,next,rest⟩ := ih (hi-4) (kRow d k g len (hi-4) st) (by omega)
    obtain ⟨size,outside⟩ := frameRow d k a h g len (hi-4) st
    refine ⟨eq,fun x => next (size x),?_⟩
    intro c j disj
    have protect : ∀ l u, lo ≤ l → u ≤ hi →
        d.skip.edit.getD c false = false ∨ j < l ∨ u ≤ j := by
      intro l u left right
      rcases disj with no | low | high
      · exact .inl no
      · exact .inr (.inl (by omega))
      · exact .inr (.inr (by omega))
    exact (rest c j (protect _ _ (by omega) (by omega))).trans
      (outside c j (protect _ _ (by omega) (by omega)))

-- The bridge receives u32 lengths and creates its end pointers once.
-- Include the exact base/cursor tie, skip on NONE, and descriptor bound.
def Footprint (lo hi len : Nat) :=
  ∀ (base desc k raw : Nat), base+8*len < 2^64 → desc+4*hi < 2^64 →
  raw < 2^32 → k < (hi-lo)/4 →
    let t := raw/4
    let cap := len/4
    let i := hi-4*(k+1)
    let endPtr := base + 8*hi
    endPtr-32*(k+1) = base+8*i ∧
    desc+4*hi-16*(k+1) = desc+4*i ∧
    desc+4*lo ≤ desc+4*i ∧ desc+4*i+16 ≤ desc+4*hi ∧
    cap < 2^32 ∧ t < 2^30 ∧
    (raw = 0xffffffff → cap ≤ t) ∧
    (t < cap → t*4+3 < len ∧ t*4+3 < 2^32 ∧
      base+32*t+32 ≤ base+8*len ∧ base+32*t+32 < 2^64)

def Call (d : Plan) (k a : Paths) :=
  ∀ lo hi (lens : List Nat) (g : Descriptors) (st : State),
    let len := lens.getD d.source 0
    lens.length = d.skip.edit.length + 1 → len < 2^32 →
    (if valid lo hi lens then
      loopAsm d a g (lens.getD d.lengthSlot 0 / 4) ((hi-lo)/4) (4*hi) st else st) =
      (if lo > hi || lens.any (hi > ·) || (hi-lo)%4 != 0 then st else loopK d k g len lo hi st)
    ∧ (valid lo hi lens → hi ≤ len ∧ hi ≤ lens.getD d.descriptor 0 ∧
       Extent lo hi ((hi-lo)/4) ∧ Footprint lo hi len ∧
       Framed d lo hi st (loopK d k g len lo hi st))

theorem calls (d : Plan) (k a : Paths) (h : Equal d k a) : Call d k a := by
  intro lo hi lens g st
  dsimp only
  intro shape size
  have atSlot : ∀ i, i < lens.length → valid lo hi lens → hi ≤ lens.getD i 0 := by
    intro i slot v
    simp only [valid, Bool.and_eq_true, List.all_eq_true, decide_eq_true_eq] at v
    simpa [List.getD,List.getElem?_eq_getElem slot] using v.1.2 _ (List.getElem_mem slot)
  have desc := h.1.1
  have src := h.1.2.1
  have capacity := atSlot d.source (by omega)
  have descriptor := atSlot d.descriptor (by omega)
  have guards : (lo > hi || lens.any (hi > ·) || (hi-lo)%4 != 0) = !valid lo hi lens := by
    apply Bool.eq_iff_iff.mpr
    simp [valid, gt_iff_lt]
  rw [guards,h.1.2.2.2.1]
  cases good : valid lo hi lens with
  | false => simp
  | true =>
    have ok := good
    simp only [valid,Bool.and_eq_true,decide_eq_true_eq,beq_iff_eq] at ok
    have result := run d k a h g (lens.getD d.source 0) lo ((hi-lo)/4) hi st (by omega)
    have upper := capacity good
    have gsize := descriptor good
    refine ⟨by simpa using result.1,fun _ => ⟨upper,gsize,?_,?_,result.2⟩⟩
    · intro base j bound more
      dsimp only
      omega
    · intro base desc j raw mem columns word more
      dsimp only
      omega

def Step (d : Plan) :=
  match transfers d, decode d with
  | some k, some a => Equal d k a
  | _, _ => False

def Claim (d : Plan) :=
  match transfers d, decode d with
  | some k, some a => Equal d k a ∧ Call d k a
  | _, _ => False

theorem prove (d : Plan) (h : Step d) : Claim d := by
  unfold Step at h
  unfold Claim
  cases hk : transfers d <;> cases ha : decode d <;> simp [hk, ha] at h ⊢
  exact ⟨h,calls d _ _ h⟩

open Lean Elab Tactic in
elab "decode_indexed" : tactic => liftMetaTactic1 fun g => do
  let goal ← g.getType
  unless goal.isAppOf ``Step do throwError "expected an indexed step"
  let p := goal.appArg!
  let k ← Meta.reduce (mkApp (mkConst ``transfers) p)
  let a ← Meta.reduce (mkApp (mkConst ``decode) p)
  unless k.isAppOf ``Option.some && a.isAppOf ``Option.some do
    throwError "invalid portable transfer or reverse machine body"
  g.replaceTargetDefEq (mkApp3 (mkConst ``Equal) p k.appArg! a.appArg!)

end Laser.Reverse.Indexed
