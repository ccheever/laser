-- @ref LLP 0046.019#revision — two symbolic interpreters for a closed
-- call on valid input. The theorem is about their computations only.
-- Source elaboration, serialization, the ISA model, runtime guards and
-- the translation of the surrounding caller remain trusted.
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

def highMask : Word := 0x8080808080808080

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

-- @ref LLP 0046.026#revision — an iteration is data until evaluation.
-- Slots start with the input tuple followed by the ordered bindings.
inductive Binding where
  | lit (n : Nat)
  | binary (op : Op) (a b : Nat)
  | left (a n : Nat)
  | right (a n : Nat)

def Binding.valid (slots : Nat) : Binding → Bool
  | .lit n => decide (n < 2^64)
  | .binary _ a b => a < slots && b < slots
  | .left a i | .right a i => a < slots && i < 64

structure Update where
  body : List Binding
  next : List Nat

def Update.valid (u : Update) (n : Nat) : Bool :=
  1 ≤ n && n ≤ 6 && u.next.length == n &&
  u.body.zipIdx.all (fun (e, i) => e.valid (n+i)) &&
  u.next.all (· < n + u.body.length)

def Binding.run (env : List Word) : Binding → Word
  | .lit n => BitVec.ofNat 64 n
  | .binary op a b => op.apply (env.getD a 0) (env.getD b 0)
  | .left a i => env.getD a 0 <<< i
  | .right a i => env.getD a 0 >>> i

def advance (u : Update) (state : List Word) : List Word :=
  let slots := u.body.foldl (fun vs e => vs ++ [e.run vs]) state
  u.next.map fun i => slots.getD i 0

def runSteps (u : Update) : Nat → List Word → List Word
  | 0, s => s
  | n+1, s => runSteps u n (advance u s)

def project (u : Update) (n : Nat) (s : List Word) (i : Nat) :=
  (runSteps u n s).getD i 0

-- Count the low n bits. The first eight depend only on the low byte.
def ones : Nat → Word → Nat
  | 0, _ => 0
  | n+1, x => (x &&& 1).toNat + ones n (x >>> 1)

def laneCount (x : Word) : Byte := BitVec.ofNat 8 (ones 8 x)

-- @ref LLP 0046.027#revision — model each half of a vector.
-- All byte operations are modular. No range hypothesis is built into
-- the decoder. In particular a horizontal byte sum can return zero.
inductive Lanes where
  | word (i : Nat)
  | bor (x y : Lanes)
  | eor (x y : Lanes)
  | bic (x y : Lanes)
  | count (x : Lanes)
  | add (x y : Lanes)

def Lanes.read (w : Nat → Word) (i : Nat) : Lanes → Byte
  | .word j => lane (w j) i
  | .bor x y => x.read w i ||| y.read w i
  | .eor x y => x.read w i ^^^ y.read w i
  | .bic x y => x.read w i &&& ~~~(y.read w i)
  | .count x => laneCount ((x.read w i).setWidth 64)
  | .add x y => x.read w i + y.read w i

def sumLanes (w : Nat → Word) (x : Lanes) : Nat → Nat
  | 0 => 0
  | n+1 => sumLanes w x n + (x.read w n).toNat

def maxLanes (w : Nat → Word) (x : Lanes) : Nat → Byte
  | 0 => 0
  | n+1 => larger (maxLanes w x n) (x.read w n)

def horizontal (w : Nat → Word) (width : Nat) (x y : Lanes) : Word :=
  (BitVec.ofNat width (sumLanes w x 8 + sumLanes w y 8)).setWidth 64

def reverseLanes (x : Word) : Nat → Word
  | 0 => 0
  | n+1 => (reverseLanes x n <<< 8) ||| (lane x n).setWidth 64

-- A common language for symbolic values, never read from source text.
inductive Value where
  | input (i : Nat)
  | num (n : Nat)
  | binary (op : Op) (a b : Value)
  | alu (op : Op) (a b : Value)
  | clear (a b : Value)
  | maxBytes (x y : Lanes)
  | left (a : Value) (n : Nat)
  | right (a : Value) (n : Nat)
  | rotate (a : Value) (n : Nat)
  | select (op : Rel) (a b yes no : Value)
  | byte (a : Value) (i : Nat)
  | maximum (a b : Value)
  | reverse (x : Value)
  | iter (u : Update) (n : Nat) (state : List Value) (i : Nat)
  | reduce (width : Nat) (x y : Lanes)
  | readLane (x : Lanes) (i : Nat)
  | halfLane (x : Lanes)

def Lanes.scalar? : Lanes → Option Value
  | .word j => some (.input j)
  | .bic a b => do return .clear (← a.scalar?) (← b.scalar?)
  | .bor a b => do return .alu .bor (← a.scalar?) (← b.scalar?)
  | .eor a b => do return .alu .xor (← a.scalar?) (← b.scalar?)
  | _ => none

mutual
  def eval (w : Nat → Word) : Value → Word
    | .input i => w i
    | .num n => BitVec.ofNat 64 n
    | .binary op a b => op.apply (eval w a) (eval w b)
    -- The numeric decoder must not inherit an edit to portable Op.apply.
    | .alu .add a b => eval w a + eval w b
    | .alu .sub a b => eval w a - eval w b
    | .alu .mul a b => eval w a * eval w b
    | .alu .bor a b => eval w a ||| eval w b
    | .alu .band a b => eval w a &&& eval w b
    | .clear a b => eval w a &&& ~~~(eval w b)
    | .alu .xor a b => eval w a ^^^ eval w b
    | .maxBytes x y => (larger (maxLanes w x 8) (maxLanes w y 8)).setWidth 64
    | .left a n => eval w a <<< n
    | .right a n => eval w a >>> n
    | .rotate a n => (eval w a).rotateRight n
    | .select op a b yes no =>
      if op.test (eval w a) (eval w b) then eval w yes else eval w no
    | .byte a i => (lane (eval w a) i).setWidth 64
    | .maximum a b => (larger (peak (eval w a) 8) (peak (eval w b) 8)).setWidth 64
    | .reverse x => reverseLanes (eval w x) 8
    | .iter u n state i => project u n (evalState w state) i
    | .reduce width x y => horizontal w width x y
    | .readLane x i => (x.read w i).setWidth 64
    | .halfLane x => (x.read w 0).setWidth 64 ||| ((x.read w 1).setWidth 64 <<< 8)
  def evalState (w : Nat → Word) : List Value → List Word
    | [] => []
    | v::vs => eval w v :: evalState w vs
end

theorem difference_zero (a b : Word) : a - b = BitVec.ofNat 64 0 ↔ a = b := by
  rw [BitVec.sub_eq_iff_eq_add, BitVec.zero_add]

theorem complement (x : Word) : x ^^^ BitVec.ofNat 64 18446744073709551615 = ~~~x :=
  BitVec.xor_allOnes

-- Serialized u64 definitions. Each index refers to an earlier computation.
inductive Node where
  | arg (i : Nat)
  | read (arg offset : Nat)
  | lit (n : Nat)
  | binary (op : Op) (a b : Nat)
  | left (a n : Nat)
  | right (a n : Nat)
  | select (op : Rel) (a b yes no : Nat)
  | loop (n : Nat) (initial : List Nat) (u : Update)
  | slot (base i : Nat)

structure Program where
  registers : List Nat
  arity : Nat
  outputs : List Nat
  stores : Option (Nat × Nat)
  layout : List (Nat × Nat)
  xWrites : Nat
  vWrites : Nat
  readsFlags : Bool
  writesFlags : Bool
  leaf : Bool
  code : List Nat
  body : List Node
  results : List Nat

-- @ref LLP 0046.031#revision — input words occupy disjoint symbolic
-- ranges even when two immutable views overlap at the call site.
def validLayout (p : Program) : Bool :=
  1 ≤ p.registers.length && p.registers.length ≤ 6 &&
  p.layout.length == p.registers.length &&
  p.layout.all fun (unit, size) =>
    if unit == 0 then size == 0
    else [1,8].contains unit && [16,32,48,64].contains size

def startWord (p : Program) (i : Nat) : Nat :=
  (p.layout.take i).foldl (fun n d => n + (if d.1 == 0 then 1 else d.2 / 8)) 0

def portable (p : Program) : Option (List Value) := do
  guard (validLayout p && 1 ≤ p.arity && p.arity ≤ 8 && p.results.length == p.arity)
  guard (p.body.length ≤ 256)
  let mut env : List Value := []
  let mut nenv := 0
  -- Four bits hold 0..8 consumed words per input. Bound the
  -- increment before adding it, so it cannot carry to a neighbour.
  let mut used := 0
  let mut seenLoop := false
  for node in p.body do
    if let .loop .. := node then
      guard (!seenLoop)
      seenLoop := true
    let atNode := fun i => if i < nenv then env[nenv - 1 - i]? else none
    let v ← match node with
      | .arg i => do
        guard (p.layout[i]? == some (0,0))
        pure (.input (startWord p i))
      | .read a i => do
        let (unit, size) ← p.layout[a]?
        let offset := ((used >>> (a * 4)) % 16) * 8
        guard (unit != 0 && i * unit == offset && offset + 8 ≤ size)
        pure (.input (startWord p a + offset / 8))
      | .lit n => do
        guard (n < 2^64)
        pure (.num n)
      | .binary op a b => do pure (.binary op (← atNode a) (← atNode b))
      | .left a i => do guard (i < 64); pure (.left (← atNode a) i)
      | .right a i => do guard (i < 64); pure (.right (← atNode a) i)
      | .select op a b yes no => do
        pure (.select op (← atNode a) (← atNode b) (← atNode yes) (← atNode no))
      | .loop n initial u => do
        guard (p.body.length + initial.length + u.body.length + u.next.length ≤ 256)
        guard (1 ≤ n && n ≤ 64 && u.valid initial.length)
        let state ← initial.mapM fun i => atNode i
        pure (.iter u n state 0)
      | .slot base i => do
        let .iter u n state 0 ← atNode base | none
        guard (0 < i && i < state.length)
        pure (.iter u n state i)
    if let .read a _ := node then used := used + (1 <<< (4*a))
    env := v :: env
    nenv := nenv + 1
  for ((_, size), i) in p.layout.zipIdx do
    guard ((used >>> (i*4)) % 16 == size / 8)
  p.results.mapM fun i => if i < nenv then env[nenv - 1 - i]? else none

inductive VectorValue where
  | full (lo hi : Lanes)
  | half (halfword : Value)
  | low (byte : Value)

structure File where
  x : Nat → Option Value := fun _ => none
  v : Nat → Option VectorValue := fun _ => none
  -- symbolic word start, mask shift, number of chunks
  base : Nat → Option (Nat × Nat × Nat) := fun _ => none
  loads : Nat := 0
  xWrites : Nat := 0
  vWrites : Nat := 0
  -- add/sub, left, right, result
  readsFlags : Bool := false
  flags : Option (Bool × Value × Value × Value) := none

def File.put (s : File) (d : Nat) (a : Value) : File :=
  {s with x := fun i => if i == d then some a else s.x i
          base := fun i => if i == d then none else s.base i
          xWrites := s.xWrites ||| (1 <<< d)}

def File.putV (s : File) (d : Nat) (a : VectorValue) : File :=
  {s with v := fun i => if i == d then some a else s.v i
          vWrites := s.vWrites ||| (1 <<< d)}

-- Decode from bits, ignoring the requested mnemonic. Only model the
-- shapes admitted here. Registers are read before any aliased write.
-- Check local bounds before shifting. Overflow into another view
-- cannot satisfy that view's coverage requirement.
def File.load (s : File) (n chunk count : Nat) : Option (Nat × File) := do
  let (first, shift, size) ← s.base n
  guard (chunk + count ≤ size)
  let mask := ((1 <<< count) - 1) <<< (shift + chunk)
  guard (s.loads &&& mask == 0)
  return (first + chunk * 2, {s with loads := s.loads ||| mask})

def vectorStep (s : File) (w d n m : Nat) : Option File := do
  if w &&& 0xffc00000 == 0x3dc00000 then
    guard (d < 8)
    let (lo, t) ← s.load n ((w >>> 10) % 4096) 1
    return t.putV d (.full (.word lo) (.word (lo+1)))
  let v ← s.v n
  let mov := w &&& 0xfffffc00
  if mov == 0x4e083c00 || mov == 0x4e183c00 then
    let .full a b := v | none
    return s.put d (← (if mov == 0x4e083c00 then a else b).scalar?)
  if w &&& 0xfffffc00 == 0x0e023c00 then
    match v with
    | .half h => return s.put d h
    | .full x _ => return s.put d (.halfLane x)
    | .low _ => none
  if w &&& 0xffe1fc00 == 0x0e013c00 then
    let i := m / 2
    match v with
    | .low a =>
      guard (i == 0)
      return s.put d a
    | .half a =>
      guard (i < 2)
      return s.put d (.byte a i)
    | .full a b =>
      let x := if i < 8 then a else b
      if let some y := x.scalar? then return s.put d (.byte y (i % 8))
      return s.put d (.readLane x (i % 8))
  guard (d < 8)
  let .full a b := v | none
  let op := w &&& 0xffe0fc00
  -- @ref LLP 0046.036#proposal — decode only the full-width register forms.
  let combine := match op with
    | 0x4ea01c00 => some Lanes.bor
    | 0x4e601c00 => some Lanes.bic
    | 0x6e201c00 => some Lanes.eor
    | 0x4e208400 => some Lanes.add
    | _ => none
  if let some f := combine then
    let .full c e ← s.v m | none
    return s.putV d (.full (f a c) (f b e))
  match w &&& 0xfffffc00 with
  | 0x4e205800 => return s.putV d (.full (.count a) (.count b))
  | 0x4e31b800 => return s.putV d (.low (.reduce 8 a b))
  | 0x6e303800 => return s.putV d (.half (.reduce 16 a b))
  | 0x6e30a800 =>
    match a.scalar?, b.scalar? with
    | some x, some y => return s.putV d (.low (.maximum x y))
    | _, _ => return s.putV d (.low (.maxBytes a b))
  | _ => none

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

-- @ref LLP 0046.029#revision — signed scaled imm7. The supported
-- nonnegative range excludes the sign bit and any writeback form.
def pairStep (s : File) (w d n : Nat) (vector : Bool) : Option File := do
  let e := (w >>> 10) % 32
  guard (d != e)
  let imm := (w >>> 15) % 128
  if vector then
    guard (d < 8 && e < 8 && imm ≤ 2)
    let (i, t) ← s.load n imm 2
    let a := VectorValue.full (.word i) (.word (i+1))
    let b := VectorValue.full (.word (i+2)) (.word (i+3))
    return (t.putV d a).putV e b
  guard (d < 16 && e < 16 && imm ≤ 6 && imm % 2 == 0)
  let (i, t) ← s.load n (imm / 2) 1
  return (t.put d (.input i)).put e (.input (i+1))

def step (s : File) (w : Nat) : Option File := do
  let d := w % 32
  let n := (w >>> 5) % 32
  let m := (w >>> 16) % 32
  guard (w < 2^32 && d < 16)
  let pair := w &&& 0xffc00000
  if pair == 0xad400000 || pair == 0xa9400000 then
    return ← pairStep s w d n (pair == 0xad400000)
  if [0x3d,0x4e,0x6e,0x0e].contains (w >>> 24) then
    return ← vectorStep s w d n m
  let a ← s.x n
  if w &&& 0xfffffc00 == 0xdac00c00 then return s.put d (.reverse a)
  let k := (w >>> 10) % 64
  if w &&& 0xffc00000 == 0xd3400000 then
    let r := (w >>> 16) % 64
    if k == 63 then return s.put d (.right a r)
    if r == k+1 then return s.put d (.left a (64-r))
    guard (r ≤ k)
    let v := if r == 0 then a else Value.right a r
    return s.put d (.alu .band v (.num (2^(k+1-r)-1)))
  if w &&& 0xffe00000 == 0x93c00000 && n == m then
    return s.put d (.rotate a k)
  let b ← s.x m
  if w &&& 0xffe00c00 == 0x9a800000 then
    return {(s.put d (← select s ((w >>> 12) % 16) a b)) with readsFlags := true}
  let op := w &&& 0xffe0fc00
  if op == 0xab000000 || op == 0xeb000000 then
    let add := op == 0xab000000
    let r := Value.alu (if add then .add else .sub) a b
    return {(s.put d r) with flags := some (add, a, b, r)}
  if op == 0x8a200000 then return s.put d (.clear a b)
  let kind ← match op with
    | 0x8b000000 => some Op.add
    | 0xcb000000 => some Op.sub
    | 0x8a000000 => some Op.band
    | 0xaa000000 => some Op.bor
    | 0xca000000 => some Op.xor
    | 0x9b007c00 => some Op.mul
    | _ => none
  return s.put d (.alu kind a b)

-- @ref LLP 0046.034#revision — X and V have disjoint codes.
-- A byte-wise computation is not generally a word computation.
def File.output (s : File) (r : Nat) : Option Value := do
  if r < 16 then return ← s.x r
  guard (r < 32)
  let .full lo hi ← s.v ((r-16)/2) | none
  return ← (if r%2 == 0 then lo else hi).scalar?

-- @ref LLP 0046.035#revision — no computation follows the first
-- store, so every store sees exactly the same final register file.
-- Decode the offset and all source lanes from the word itself.
def storeMask (base : Nat) (outputs : List Nat) (mask w : Nat) : Option Nat := do
  guard (w < 2^32 && (w >>> 5)%32 == base)
  let op := w &&& 0xffc00000
  let pair := op == 0xa9000000 || op == 0xad000000
  guard (pair || op == 0xf9000000 || op == 0x3d800000)
  let vector := op == 0xad000000 || op == 0x3d800000
  let scaled := if pair then (w >>> 15)%128 else (w >>> 10)%4096
  -- A negative signed pair offset has scaled ≥ 64, outside this record.
  let i := if vector then 2*scaled else scaled
  let source := fun (r : Nat) => do
    if vector then
      guard (r < 8)
      return [16+2*r, 17+2*r]
    guard (r < 16)
    return [r]
  let first ← source (w%32)
  let second ← if pair then source ((w >>> 10)%32) else some []
  let slots := first ++ second
  guard (i + slots.length ≤ outputs.length && (outputs.drop i).take slots.length == slots)
  let bits := ((1 <<< slots.length) - 1) <<< i
  guard (mask &&& bits == 0)
  return mask ||| bits

-- @ref LLP 0046.035#compiler-cost — ordinary programs never
-- split or reconstruct their instruction list.
def withStores (p : Program) (s : File) (base n : Nat) : Option File := do
  guard (!p.leaf && p.arity ≥ 2 && n > 0 && n ≤ p.code.length)
  guard (base < 16 && !p.registers.contains base)
  let (prefixCode, suffix) := p.code.splitAt (p.code.length-n)
  let out ← prefixCode.foldlM step s
  guard (out.xWrites &&& (1 <<< base) == 0)
  let mask ← suffix.foldlM (storeMask base p.outputs) 0
  guard (mask == (1 <<< p.arity) - 1)
  return out

-- @ref LLP 0046.020#revision — all results come from the same final
-- register state. Preserve the full declaration order, including aliases.
def machine (p : Program) : Option (List Value) := do
  guard (1 ≤ p.arity && p.arity ≤ 8 && p.outputs.length == p.arity)
  guard (p.arity > 1 || p.outputs.all (· < 16))
  guard (p.stores.isSome || decide p.outputs.Nodup)
  guard (validLayout p && p.registers.all (· < 16) && decide p.registers.Nodup)
  let mut s : File := {}
  let mut expected := 0
  let mut first := 0
  for ((r, (unit, size)), i) in (p.registers.zip p.layout).zipIdx do
    if unit == 0 then
      let read := s.x
      let v := Value.input first
      s := {s with x := fun j => if j == r then some v else read j}
      first := first + 1
    else
      let bases := s.base
      let desc := (first, 4*i, size/16)
      s := {s with base := fun j => if j == r then some desc else bases j}
      expected := expected ||| (((1 <<< (size / 16)) - 1) <<< (4*i))
      first := first + size / 8
  let mut code := p.code
  if p.leaf then
    -- @ref LLP 0046.023#revision — leaves enter via the scalar ABI.
    guard (p.registers == List.range p.registers.length)
    guard (p.outputs == [0])
    guard (code.getLast? == some 0xd65f03c0)
    code := code.dropLast
  guard (!p.code.isEmpty && p.code.length ≤ 64)
  let out ← match p.stores with
    | none => code.foldlM step s
    | some (base,n) => withStores p s base n
  guard (out.loads == expected)
  guard (out.xWrites == p.xWrites && out.vWrites == p.vWrites &&
         out.readsFlags == p.readsFlags && out.flags.isSome == p.writesFlags)
  p.outputs.mapM out.output

def agree : Option (List Value) → Option (List Value) → Prop
  | some k, some a => ∀ w : Nat → Word, k.map (eval w) = a.map (eval w)
  | _, _ => False

def Equivalent (p : Program) : Prop := agree (portable p) (machine p)

-- A counterexample requires two successful evaluations with distinct
-- results. A partial assignment is never a counterexample.
def disagrees (p : Program) (ws : List Word) : Bool :=
  ws.length == startWord p p.registers.length &&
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

-- Recurrence lemmas.
-- For selected loops and population counts.
namespace Laser.Machine

theorem ones_le (n : Nat) (x : Word) : ones n x ≤ n := by
  induction n generalizing x with
  | zero => exact Nat.le_refl _
  | succ n ih =>
    rw [ones, BitVec.toNat_and]
    have h : x.toNat &&& 1 ≤ 1 := Nat.and_le_right
    exact Nat.add_comm n 1 ▸ (Nat.add_le_add h (ih (x >>> 1)))

theorem shifts (x : Word) (a b : Nat) : (x >>> a) >>> b = x >>> (a+b) := by
  apply BitVec.eq_of_toNat_eq
  simp only [BitVec.toNat_ushiftRight, Nat.shiftRight_add]

theorem ones_split (m n : Nat) (x : Word) :
    ones (m+n) x = ones m x + ones n (x >>> m) := by
  induction m generalizing x with
  | zero => simp [ones]
  | succ m ih =>
    rw [Nat.succ_add, ones, ih, ones, shifts, Nat.add_comm 1, Nat.add_assoc]

theorem count_exact (x : Word) : (laneCount x).toNat = ones 8 x := by
  rw [laneCount, BitVec.toNat_ofNat, Nat.mod_eq_of_lt]
  exact Nat.lt_of_le_of_lt (ones_le 8 x) (by decide)

theorem widen_exact (k n : Nat) (h : n < 2^k) :
    (BitVec.ofNat k n).setWidth 64 = BitVec.ofNat 64 n := by
  apply BitVec.eq_of_toNat_eq
  rw [BitVec.toNat_setWidth, BitVec.toNat_ofNat, Nat.mod_eq_of_lt h, BitVec.toNat_ofNat]

theorem ones_low (n : Nat) (x y : Word)
    (h : ∀ i, i < n → x.getLsbD i = y.getLsbD i) : ones n x = ones n y := by
  induction n generalizing x y with
  | zero => rfl
  | succ n ih =>
    have lo : x &&& 1 = y &&& 1 := by
      ext i hi
      cases i with
      | zero =>
        simp only [BitVec.getLsbD_and, ← BitVec.getLsbD_eq_getElem, h 0 (Nat.zero_lt_succ _)]
      | succ i => simp [BitVec.getElem_and]
    have rest : ones n (x >>> 1) = ones n (y >>> 1) := by
      apply ih
      intro i hi
      simp only [BitVec.getLsbD_ushiftRight]
      apply h
      omega
    rw [ones, ones, lo, rest]

theorem sum_exact (w : Nat → Word) (j n : Nat) :
    sumLanes w (.count (.word j)) n = ones (8*n) (w j) := by
  induction n with
  | zero => rfl
  | succ n ih =>
    rw [sumLanes, ih, Lanes.read, Lanes.read, count_exact, Nat.mul_succ, ones_split (8*n)]
    congr 1
    apply ones_low
    intro i hi
    simp [lane, hi, show i < 64 by omega]

theorem pairs_exact (w : Nat → Word) (x y : Lanes) (n : Nat) :
    sumLanes w (.add (.count x) (.count y)) n =
      sumLanes w (.count x) n + sumLanes w (.count y) n := by
  induction n with
  | zero => rfl
  | succ n ih =>
    simp only [sumLanes, ih, Lanes.read, BitVec.toNat_add, count_exact]
    have hx := ones_le 8 ((x.read w n).setWidth 64)
    have hy := ones_le 8 ((y.read w n).setWidth 64)
    rw [Nat.mod_eq_of_lt (by omega : ones 8 ((x.read w n).setWidth 64) +
      ones 8 ((y.read w n).setWidth 64) < 2^8)]
    omega

theorem pair_exact (w : Nat → Word) (a b : Nat) :
    horizontal w 8 (.count (.word a)) (.count (.word b)) =
    BitVec.ofNat 64 (ones 64 (w a) + ones 64 (w b)) := by
  rw [horizontal, sum_exact, sum_exact, widen_exact]
  have ha := ones_le 64 (w a)
  have hb := ones_le 64 (w b)
  change ones 64 (w a) + ones 64 (w b) < 256
  omega

theorem wide_exact (w : Nat → Word) (a b c d : Nat) :
    horizontal w 16 (.add (.count (.word a)) (.count (.word c)))
      (.add (.count (.word b)) (.count (.word d))) =
    BitVec.ofNat 64 (ones 64 (w a) + ones 64 (w b) + (ones 64 (w c) + ones 64 (w d))) := by
  simp only [horizontal, pairs_exact, sum_exact, show 8*8 = 64 from rfl]
  have ha := ones_le 64 (w a)
  have hb := ones_le 64 (w b)
  have hc := ones_le 64 (w c)
  have hd := ones_le 64 (w d)
  rw [widen_exact 16 _ (by omega)]
  rw [show ∀ a b c d : Nat, a + c + (b + d) = a + b + (c + d) by intros; omega]

theorem swapMiddle (a b c : Word) : a + (b + c) = b + (a + c) := by
  rw [← BitVec.add_assoc, BitVec.add_comm a b, BitVec.add_assoc]

-- Prove one step for *any* serialized update satisfying the equations.
-- Changes in temp names, reassociation or order can use the same induction.
theorem count_loop (u : Update) (n : Nat) (a b total : Word)
    (h : ∀ a b t : Word, advance u [a,b,t] =
      [a >>> 1, b >>> 1, t + (a &&& 1) + (b &&& 1)]) :
    project u n [a,b,total] 2 = total + BitVec.ofNat 64 (ones n a + ones n b) := by
  induction n generalizing a b total with
  | zero => exact (BitVec.add_zero _).symm
  | succ n ih =>
    unfold project
    rw [runSteps, h, ← project, ih, ones, ones]
    rw [show ∀ a b c d : Nat, a + b + (c + d) = a + c + (b + d) by intros; omega]
    simp only [BitVec.ofNat_add, BitVec.ofNat_toNat, BitVec.setWidth_eq, BitVec.add_assoc]

theorem rev_loop (u : Update) (x : Word) (n : Nat)
    (h : ∀ a t : Word, advance u [a,t] = [a >>> 8, (t <<< 8) ||| (a &&& 255)]) :
    runSteps u n [x,0] = [x >>> (8*n), reverseLanes x n] := by
  have last (k : Nat) (s : List Word) :
      runSteps u (k+1) s = advance u (runSteps u k s) := by
    induction k generalizing s with
    | zero => rfl
    | succ k ih => rw [runSteps, ih]; rfl
  induction n with
  | zero => simp [runSteps, reverseLanes]
  | succ n ih =>
    rw [last, ih, h, reverseLanes, lane_mask, Nat.mul_succ, ← shifts]

theorem rev_exact (u : Update) (x : Word)
    (h : ∀ a t : Word, advance u [a,t] = [a >>> 8, (t <<< 8) ||| (a &&& 255)]) :
    project u 8 [x,0] 1 = reverseLanes x 8 := by
  rw [project, rev_loop u x 8 h]
  rfl

theorem four_loop (u : Update) (n : Nat) (a b c d t : Word)
    (h : ∀ a b c d t : Word, advance u [a,b,c,d,t] = [a >>> 1,b >>> 1,c >>> 1,d >>> 1,
        t + (a &&& 1) + (b &&& 1) + (c &&& 1) + (d &&& 1)]) :
    project u n [a,b,c,d,t] 4 =
      t + BitVec.ofNat 64 ((ones n a + ones n b) + (ones n c + ones n d)) := by
  induction n generalizing a b c d t with
  | zero => exact (BitVec.add_zero _).symm
  | succ n ih =>
    unfold project
    rw [runSteps, h, ← project, ih, ones, ones, ones, ones]
    rw [show ∀ a b c d e f g h : Nat, a + b + (c + d) + (e + f + (g + h)) =
      (a + c + (e + g)) + (b + d + (f + h)) by intros; omega]
    simp only [BitVec.ofNat_add, BitVec.ofNat_toNat, BitVec.setWidth_eq, BitVec.add_assoc]

end Laser.Machine

-- Maximum lemmas.
namespace Laser.Machine
theorem below (x : Word) (i : Nat) :
    lane x i < 128 ↔ x.getLsbD (8*i+7) = false := by
  have h : (lane x i).getLsbD 7 = x.getLsbD (8*i+7) := by
    simp only [lane, BitVec.getLsbD_extractLsb', show decide (7 < 8) = true from rfl, Bool.true_and]
  rw [← h, BitVec.getLsbD_succ_last, decide_eq_false_iff_not, Nat.not_le]
  rfl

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

end Laser.Machine

-- Projection lemmas.
namespace Laser.Machine
-- @ref LLP 0046.032#revision — a D projection must preserve each
-- of the eight little-endian byte observations, including the last.
theorem lane_not (x : Word) (i : Nat) (hi : i < 8) :
    lane (~~~x) i = ~~~(lane x i) := by
  ext j hj
  simp only [lane, BitVec.getElem_not, BitVec.getElem_extractLsb']
  rw [BitVec.getLsbD_eq_getElem (by omega : 8*i+j < 64),
      BitVec.getLsbD_eq_getElem (by omega : 8*i+j < 64), BitVec.getElem_not]

theorem projection (xs : Lanes) (w : Nat → Word) (i : Nat) (hi : i < 8)
    (v : Value) (h : xs.scalar? = some v) : xs.read w i = lane (eval w v) i := by
  induction xs generalizing v with
  | word j => simp [Lanes.scalar?] at h; subst v; rfl
  | count | add => simp [Lanes.scalar?] at h
  | bor x y hx hy | eor x y hx hy | bic x y hx hy =>
    cases a : x.scalar? <;> cases b : y.scalar? <;> simp [Lanes.scalar?, a, b] at h
    subst v
    rw [Lanes.read, hx _ a, hy _ b, eval]
    unfold lane
    first | rw [BitVec.extractLsb'_or] | rw [BitVec.extractLsb'_xor]
          | rw [BitVec.extractLsb'_and]; congr 1; exact (lane_not _ i hi).symm

end Laser.Machine
