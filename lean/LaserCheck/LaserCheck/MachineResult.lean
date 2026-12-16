-- @ref LLP 0046.019#revision — two symbolic interpreters for a closed
-- call on valid input. The theorem is about their computations only.
-- Source elaboration, serialization, the ISA model, runtime guards and
-- the translation of the surrounding caller remain trusted.
import Std
import Lean.Meta.Reduce
import Lean.Meta.Tactic.Replace
import Lean.Elab.Tactic.Basic
namespace Laser.Machine
abbrev Word := BitVec 64
abbrev Byte := BitVec 8

def lane (x : Word) (i : Nat) : Byte := x.extractLsb' (8 * i) 8

def larger (a b : Byte) := if a < b then b else a

theorem larger_lt (a b : Byte) : larger a b < 128 ↔ a < 128 ∧ b < 128 := by
  unfold larger
  simp only [BitVec.lt_def]
  split <;> omega

def peak (x : Word) : Nat → Byte
  | 0 => 0
  | n+1 => larger (peak x n) (lane x n)

theorem below (x : Word) (i : Nat) :
    lane x i < 128 ↔ x.getLsbD (8*i+7) = false := by
  have h : (lane x i).getLsbD 7 = x.getLsbD (8*i+7) := by
    simp only [lane, BitVec.getLsbD_extractLsb', show decide (7 < 8) = true from rfl, Bool.true_and]
  rw [← h, BitVec.getLsbD_succ_last, decide_eq_false_iff_not, Nat.not_le]
  rfl

def highMask : Word := 0x8080808080808080

theorem peak_lt (x : Word) : peak x 8 < 128 ↔ x &&& highMask = 0 := by
  have table : ∀ i : Fin 64, highMask.getLsbD i = true ↔
      i.val = 7 ∨ i.val = 15 ∨ i.val = 23 ∨ i.val = 31 ∨
      i.val = 39 ∨ i.val = 47 ∨ i.val = 55 ∨ i.val = 63 := by decide +kernel
  simp only [peak, larger_lt, below, Nat.reduceMul, Nat.reduceAdd]
  constructor
  · intro h
    apply BitVec.eq_of_getLsbD_eq
    intro i hi
    rw [BitVec.getLsbD_and]
    rw [show (0 : Word) = 0#64 from rfl, BitVec.getLsbD_zero]
    cases hbit : highMask.getLsbD i
    · simp
    · have t := (table ⟨i, hi⟩).mp hbit
      dsimp at t
      rcases t with rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl <;> simp only [Bool.and_true] <;> grind
  · intro h
    have hn (i : Nat) (hs : highMask.getLsbD i = true) : x.getLsbD i = false := by
      have ha := congrArg (fun y : Word => y.getLsbD i) h
      rw [BitVec.getLsbD_and, hs, Bool.and_true] at ha
      rw [show (0 : Word) = 0#64 from rfl, BitVec.getLsbD_zero] at ha
      exact ha
    repeat' apply And.intro
    all_goals first | decide | (apply hn; decide)

theorem top (b : Byte) :
    (b.setWidth 64) >>> 7 = (if b < 128 then (0 : Word) else 1) := by
  apply BitVec.eq_of_toNat_eq
  rw [BitVec.toNat_ushiftRight, BitVec.toNat_setWidth, Nat.shiftRight_eq_div_pow]
  have := b.isLt
  split <;> simp [BitVec.lt_def] at * <;> omega

theorem lane_mask (x : Word) (i : Nat) :
    (lane x i).setWidth 64 = (x >>> (8*i)) &&& 255 := by
  change _ = (x >>> (8*i)) &&& (BitVec.allOnes 8).setWidth 64
  ext j hj
  simp only [lane, BitVec.getElem_setWidth, BitVec.getLsbD_extractLsb',
    BitVec.getElem_and, BitVec.getElem_ushiftRight, BitVec.getLsbD_allOnes]
  exact Bool.and_comm _ _

theorem clearHigh (x : Word) (i : Nat) :
    (x <<< i) >>> i = x &&& (BitVec.allOnes (64-i)).setWidth 64 := by
  ext j hj
  simp only [BitVec.getElem_and, BitVec.getElem_setWidth, BitVec.getLsbD_allOnes,
    BitVec.getElem_ushiftRight]
  by_cases h : i + j < 64
  · rw [BitVec.getLsbD_eq_getElem h, BitVec.getElem_shiftLeft]
    simp [show ¬ i+j < i by omega, show j < 64-i by omega]
  · simp [BitVec.getLsbD_of_ge _ _ (by omega : 64 ≤ i+j), show ¬ j < 64-i by omega]

theorem lastLane (x : Word) : (lane x 7).setWidth 64 = x >>> 56 := by
  rw [lane_mask]
  change (x >>> 56) &&& (BitVec.allOnes 8).setWidth 64 = _
  ext j hj
  simp only [BitVec.getElem_and, BitVec.getElem_ushiftRight,
    BitVec.getElem_setWidth, BitVec.getLsbD_allOnes]
  by_cases h : j < 8
  · simp [h]
  · simp [BitVec.getLsbD_of_ge _ _ (by omega : 64 ≤ 56+j)]

inductive Op where
  | add | sub | mul | band | bor | xor

inductive Rel where
  | eq | ne | lt | le | gt | ge

def Op.apply (op : Op) (a b : Word) : Word :=
  match op with
  | .add => a + b
  | .sub => a - b
  | .mul => a * b
  | .band => a &&& b
  | .bor => a ||| b
  | .xor => a ^^^ b

def Rel.test (op : Rel) (a b : Word) : Bool :=
  match op with
  | .eq => decide (a = b)
  | .ne => decide (a ≠ b)
  | .lt => decide (a < b)
  | .le => decide (a ≤ b)
  | .gt => decide (a > b)
  | .ge => decide (a ≥ b)

-- A common language for symbolic values, never read from source text.
inductive Value where
  | input (i : Nat)
  | num (n : Nat)
  | binary (op : Op) (a b : Value)
  | left (a : Value) (n : Nat)
  | right (a : Value) (n : Nat)
  | rotate (a : Value) (n : Nat)
  | select (op : Rel) (a b yes no : Value)
  | byte (a : Value) (i : Nat)
  | maximum (a b : Value)

def eval (w : Nat → Word) : Value → Word
  | .input i => w i
  | .num n => BitVec.ofNat 64 n
  | .binary op a b => op.apply (eval w a) (eval w b)
  | .left a n => eval w a <<< n
  | .right a n => eval w a >>> n
  | .rotate a n => (eval w a).rotateRight n
  | .select op a b yes no =>
    if op.test (eval w a) (eval w b) then eval w yes else eval w no
  | .byte a i => (lane (eval w a) i).setWidth 64
  | .maximum a b => (larger (peak (eval w a) 8) (peak (eval w b) 8)).setWidth 64

-- Serialized u64 definitions. Each index refers to an earlier computation.
inductive Node where
  | arg (i : Nat)
  | read (offset : Nat)
  | lit (n : Nat)
  | binary (op : Op) (a b : Nat)
  | left (a n : Nat)
  | right (a n : Nat)
  | select (op : Rel) (a b yes no : Nat)

structure Program where
  registers : List Nat
  arity : Nat
  outputs : List Nat
  bytes : Nat
  xWrites : Nat
  vWrites : Nat
  readsFlags : Bool
  writesFlags : Bool
  leaf : Bool
  code : List Nat
  body : List Node
  results : List Nat

def portable (p : Program) : Option (List Value) := do
  guard (1 ≤ p.arity && p.arity ≤ 6 && p.results.length == p.arity)
  let mut env : Array Value := #[]
  let mut used := 0
  for node in p.body do
    let v ← match node with
      | .arg i => do
        guard (p.bytes == 0 && i < p.registers.length)
        pure (.input i)
      | .read i => do
        guard (i == used && i + 8 ≤ p.bytes)
        pure (.input (i / 8))
      | .lit n => do
        guard (n < 2^64)
        pure (.num n)
      | .binary op a b => do pure (.binary op (← env[a]?) (← env[b]?))
      | .left a i => do guard (i < 64); pure (.left (← env[a]?) i)
      | .right a i => do guard (i < 64); pure (.right (← env[a]?) i)
      | .select op a b yes no => do
        pure (.select op (← env[a]?) (← env[b]?) (← env[yes]?) (← env[no]?))
    if let .read _ := node then used := used + 8
    env := env.push v
  guard (used == p.bytes)
  p.results.mapM fun i => env[i]?

inductive VectorValue where
  | full (lo hi : Value)
  | low (byte : Value)

structure File where
  x : Nat → Option Value := fun _ => none
  v : Nat → Option VectorValue := fun _ => none
  base : Option Nat := none
  loads : Nat := 0
  xWrites : Nat := 0
  vWrites : Nat := 0
  -- add/sub, left, right, result
  readsFlags : Bool := false
  flags : Option (Bool × Value × Value × Value) := none

def File.put (s : File) (d : Nat) (a : Value) : File :=
  {s with x := fun i => if i == d then some a else s.x i
          base := if s.base == some d then none else s.base
          xWrites := s.xWrites ||| (1 <<< d)}

def File.putV (s : File) (d : Nat) (a : VectorValue) : File :=
  {s with v := fun i => if i == d then some a else s.v i
          vWrites := s.vWrites ||| (1 <<< d)}

-- Decode from bits, ignoring the requested mnemonic. Only model the
-- shapes admitted here. Registers are read before any aliased write.
def vectorStep (s : File) (w d n m : Nat) : Option File := do
  if w &&& 0xffc00000 == 0x3dc00000 then
    guard (d < 8 && s.base == some n)
    let chunk := (w >>> 10) % 4096
    guard (chunk < 4 && s.loads &&& (1 <<< chunk) == 0)
    let lo := chunk * 2
    return {(s.putV d (.full (.input lo) (.input (lo+1)))) with
      loads := s.loads ||| (1 <<< chunk)}
  if w &&& 0xffe0fc00 == 0x4ea01c00 then
    guard (d < 8)
    let .full a b ← s.v n | none
    let .full c e ← s.v m | none
    return s.putV d (.full (.binary .bor a c) (.binary .bor b e))
  if w &&& 0xfffffc00 == 0x6e30a800 then
    guard (d < 8)
    let .full a b ← s.v n | none
    return s.putV d (.low (.maximum a b))
  if w &&& 0xffe1fc00 == 0x0e013c00 then
    let i := m / 2
    match ← s.v n with
    | .low a =>
      guard (i == 0)
      return s.put d a
    | .full a b =>
      return s.put d (.byte (if i < 8 then a else b) (i % 8))
  none

def select (s : File) (cc : Nat) (yes no : Value) : Option Value := do
  let (add, a, b, r) ← s.flags
  match cc with
  | 0 => return .select .eq r (.num 0) yes no
  | 1 => return .select .ne r (.num 0) yes no
  -- Carry on addition means unsigned wrap. On subtraction it means no borrow.
  | 2 => return if add then .select .lt r a yes no else .select .ge a b yes no
  | 3 => return if add then .select .ge r a yes no else .select .lt a b yes no
  | 8 => guard (!add); return .select .gt a b yes no
  | 9 => guard (!add); return .select .le a b yes no
  | _ => none

def step (s : File) (w : Nat) : Option File := do
  let d := w % 32
  let n := (w >>> 5) % 32
  let m := (w >>> 16) % 32
  guard (w < 2^32 && d < 16)
  if let some t := vectorStep s w d n m then return t
  let a ← s.x n
  let k := (w >>> 10) % 64
  if w &&& 0xffc00000 == 0xd3400000 then
    let r := (w >>> 16) % 64
    if k == 63 then return s.put d (.right a r)
    if r == k+1 then return s.put d (.left a (64-r))
    guard (r ≤ k)
    let v := if r == 0 then a else Value.right a r
    return s.put d (.binary .band v (.num (2^(k+1-r)-1)))
  if w &&& 0xffe00000 == 0x93c00000 && n == m then
    return s.put d (.rotate a k)
  let b ← s.x m
  if w &&& 0xffe00c00 == 0x9a800000 then
    return {(s.put d (← select s ((w >>> 12) % 16) a b)) with readsFlags := true}
  let op := w &&& 0xffe0fc00
  if op == 0xab000000 || op == 0xeb000000 then
    let add := op == 0xab000000
    let r := Value.binary (if add then .add else .sub) a b
    return {(s.put d r) with flags := some (add, a, b, r)}
  let kind ← match op with
    | 0x8b000000 => some Op.add
    | 0xcb000000 => some Op.sub
    | 0x8a000000 => some Op.band
    | 0xaa000000 => some Op.bor
    | 0xca000000 => some Op.xor
    | 0x9b007c00 => some Op.mul
    | _ => none
  return s.put d (.binary kind a b)

-- @ref LLP 0046.020#revision — all results come from the same final
-- register state. Preserve the full declaration order, including aliases.
def machine (p : Program) : Option (List Value) := do
  guard (p.outputs.length == p.arity && p.outputs.all (· < 16) && decide p.outputs.Nodup)
  guard (p.registers.all (· < 16) && p.registers != [])
  let mut s : File := {}
  if p.bytes == 0 then
    guard (p.registers.length ≤ 6)
    for (r, i) in p.registers.zipIdx do
      guard (s.x r).isNone
      let read := s.x
      s := {s with x := fun j => if j == r then some (.input i) else read j}
  else
    guard ([16,32,48,64].contains p.bytes && p.registers.length == 1)
    s := {s with base := p.registers.head?}
  let mut code := p.code
  if p.leaf then
    -- @ref LLP 0046.023#revision — leaves enter via the scalar ABI.
    guard (p.registers == List.range p.registers.length)
    guard (p.outputs == [0])
    guard (code.getLast? == some 0xd65f03c0)
    code := code.dropLast
  guard (!p.code.isEmpty && p.code.length ≤ 64)
  let out ← code.foldlM step s
  guard (out.loads == (1 <<< (p.bytes / 16)) - 1)
  guard (out.xWrites == p.xWrites && out.vWrites == p.vWrites &&
         out.readsFlags == p.readsFlags && out.flags.isSome == p.writesFlags)
  p.outputs.mapM out.x

def agree : Option (List Value) → Option (List Value) → Prop
  | some k, some a => ∀ w : Nat → Word, k.map (eval w) = a.map (eval w)
  | _, _ => False

def Equivalent (p : Program) : Prop := agree (portable p) (machine p)

-- A counterexample requires two successful evaluations with distinct
-- results. A partial assignment is never a counterexample.
def disagrees (p : Program) (ws : List Word) : Bool :=
  ws.length == (if p.bytes == 0 then p.registers.length else p.bytes / 8) &&
    match portable p, machine p with
    | some k, some a =>
      let w := fun i => ws[i]?.getD 0
      k.map (eval w) != a.map (eval w)
    | _, _ => false


-- Reduce only the closed computation. The kernel checks the resulting
-- type against Equivalent. A failed decode reduces to False.
open Lean Elab Tactic in
elab "decode_closed" : tactic => liftMetaTactic1 fun g => do
  let goal ← g.getType
  unless goal.isAppOf ``Equivalent do throwError "expected Equivalent"
  let p := goal.appArg!
  let a ← Meta.reduce (mkApp (mkConst ``portable) p)
  let b ← Meta.reduce (mkApp (mkConst ``machine) p)
  if a.isAppOf ``Option.none then throwError "invalid portable computation"
  if b.isAppOf ``Option.none then throwError "unsupported machine computation or effects"
  let rhs := mkApp2 (mkConst ``agree) a b
  unless ← Meta.isDefEq goal rhs do throwError "could not normalize proof input"
  g.replaceTargetDefEq rhs

end Laser.Machine
