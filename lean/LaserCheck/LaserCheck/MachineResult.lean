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
  1 ≤ n && u.next.length == n &&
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

-- @ref LLP 0049.012.000#revision — the low byte has index zero.
def joinBytes (f : Nat → Byte) : (n : Nat) → BitVec (8*n)
  | 0 => 0
  | k+1 => (f k ++ joinBytes f k).cast (by omega)

def pack (f : Nat → Byte) : Word := joinBytes f 8

-- @ref LLP 0049.013.000#revision — the machine reads each element
-- from k consecutive bytes. Each full instruction operates independently
-- on the low and high halves, including a tied accumulator.
def element (k : Nat) (f : Nat → Byte) (i : Nat) : Nat :=
  (joinBytes (fun j => f (k*i+j)) k).toNat

def partByte (k i : Nat) (x : Nat) := lane (BitVec.ofNat 64 x) (i%k)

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
  | pairs (k : Nat) (x : Lanes)
  | wide (k : Nat) (x y : Lanes)
  | product (j : Nat) (x y : Lanes)

def Lanes.read (w : Nat → Word) (i : Nat) : Lanes → Byte
  | .word j => lane (w j) i
  | .bor x y => x.read w i ||| y.read w i
  | .eor x y => x.read w i ^^^ y.read w i
  | .bic x y => x.read w i &&& ~~~(y.read w i)
  | .count x => laneCount ((x.read w i).setWidth 64)
  | .add x y => x.read w i + y.read w i
  | .pairs k x =>
    let j := 2 * (i/(2*k))
    partByte (2*k) i (element k (x.read w) j + element k (x.read w) (j+1))
  | .product j x y =>
    lane (BitVec.ofNat 64 (element 4 (x.read w) j * element 4 (y.read w) j)) i
  | .wide k x y =>
    partByte k i (element k (x.read w) (i/k) + element k (y.read w) (i/k))

def wideTotal (k : Nat) (f : Nat → Byte) : Nat → Nat
  | 0 => 0
  | i+1 => wideTotal k f i + element k f i

def wideReduce (w : Nat → Word) (k : Nat) (x y : Lanes) : Word :=
  (BitVec.ofNat (16*k) (wideTotal k (x.read w) (8/k) + wideTotal k (y.read w) (8/k))).setWidth 64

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

def bytePop (x : Word) := pack fun i =>
  BitVec.ofNat 8 (ones 8 ((lane x i).setWidth 64))

def byteAdd (x y : Word) := pack fun i =>
  BitVec.ofNat 8 ((lane x i).toNat + (lane y i).toNat)

def byteTotal (x : Word) : Nat → Nat
  | 0 => 0
  | k+1 => byteTotal x k + (lane x k).toNat


-- Portable operations extract a field directly from the original word.
def fieldNat (k : Nat) (x : Word) (i : Nat) :=
  (x.extractLsb' (8*(k*i)) (8*k)).toNat

def pairSum (k : Nat) (x : Word) := pack fun i =>
  let j := 2 * (i/(2*k))
  partByte (2*k) i (fieldNat k x j + fieldNat k x (j+1))

def fieldAdd (k : Nat) (x y : Word) := pack fun i =>
  partByte k i (fieldNat k x (i/k) + fieldNat k y (i/k))

def fieldTotal (k : Nat) (x : Word) : Nat → Nat
  | 0 => 0
  | i+1 => fieldTotal k x i + fieldNat k x i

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
  | packed (x : Lanes)
  | pop8 (x : Value)
  | add8 (x y : Value)
  | sum8 (x : Value)
  | pairs (k : Nat) (x : Value)
  | wide (k : Nat) (x y : Value)
  | total (k : Nat) (x : Value)
  | wideReduce (k : Nat) (x y : Lanes)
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
    | .packed x => pack (x.read w)
    | .pop8 x => bytePop (eval w x)
    | .add8 x y => byteAdd (eval w x) (eval w y)
    | .sum8 x => BitVec.ofNat 64 (byteTotal (eval w x) 8)
    | .pairs k x => pairSum k (eval w x)
    | .wide k x y => fieldAdd k (eval w x) (eval w y)
    | .total k x => BitVec.ofNat 64 (fieldTotal k (eval w x) (8/k))
    | .wideReduce k x y => wideReduce w k x y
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
  | pop8 (x : Nat)
  | add8 (x y : Nat)
  | sum8 (x : Nat)
  | pair8 (x : Nat)
  | pair16 (x : Nat)
  | add16 (x y : Nat)
  | add32 (x y : Nat)
  | sum16 (x : Nat)
  | sum32 (x : Nat)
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
    else [1,4,8].contains unit && [16,32,48,64].contains size

def startWord (p : Program) (i : Nat) : Nat :=
  (p.layout.take i).foldl (fun n d => n + (if d.1 == 0 then 1 else d.2 / 8)) 0

def portable (p : Program) : Option (List Value) := do
  guard (validLayout p && 1 ≤ p.arity && p.arity ≤ 8 && p.results.length == p.arity)
  guard (p.body.length ≤ 256)
  let mut env : List Value := []
  let mut nenv := 0
  -- Seven bits hold 0..64 consumed bytes per input. Bound the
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
        let offset := (used >>> (a * 7)) % 128
        let stride := if unit == 4 then 4 else 8
        guard (unit != 0 && i * unit == offset && offset + stride ≤ size)
        used := used + (stride <<< (7*a))
        let word := Value.input (startWord p a + offset / 8)
        if unit != 4 then pure word
        else if offset % 8 == 0 then pure (.binary .band word (.num 4294967295))
        else pure (.right word 32)
      | .lit n => do
        guard (n < 2^64)
        pure (.num n)
      | .binary op a b => do pure (.binary op (← atNode a) (← atNode b))
      | .left a i => do guard (i < 64); pure (.left (← atNode a) i)
      | .right a i => do guard (i < 64); pure (.right (← atNode a) i)
      | .select op a b yes no => do
        pure (.select op (← atNode a) (← atNode b) (← atNode yes) (← atNode no))
      | .pop8 x => do pure (.pop8 (← atNode x))
      | .add8 x y => do pure (.add8 (← atNode x) (← atNode y))
      | .sum8 x => do pure (.sum8 (← atNode x))
      | .pair8 x => do pure (.pairs 1 (← atNode x))
      | .pair16 x => do pure (.pairs 2 (← atNode x))
      | .add16 x y => do pure (.wide 2 (← atNode x) (← atNode y))
      | .add32 x y => do pure (.wide 4 (← atNode x) (← atNode y))
      | .sum16 x => do pure (.total 2 (← atNode x))
      | .sum32 x => do pure (.total 4 (← atNode x))
      | .loop n initial u => do
        guard (p.body.length + initial.length + u.body.length + u.next.length ≤ 256)
        guard (1 ≤ n && n ≤ 64 && u.valid initial.length)
        let state ← initial.mapM fun i => atNode i
        pure (.iter u n state 0)
      | .slot base i => do
        let .iter u n state 0 ← atNode base | none
        guard (0 < i && i < state.length)
        pure (.iter u n state i)
    env := v :: env
    nenv := nenv + 1
  for ((_, size), i) in p.layout.zipIdx do
    guard ((used >>> (i*7)) % 128 == size)
  p.results.mapM fun i => if i < nenv then env[nenv - 1 - i]? else none

inductive VectorValue where
  | full (lo hi : Lanes)
  | half (halfword : Value)
  | single (word : Value)
  | double (word : Value)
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

-- @ref LLP 0049.016.006#revision — classify by the decoded operand.
-- A vector extraction writes X, even when the result is never read.
def volatileV (r : Nat) : Bool := r < 8 || (16 ≤ r && r < 32)

def locationOK (r : Nat) : Bool := r < 16 || volatileV ((r-16)/2)

def File.put (s : File) (d : Nat) (a : Value) : Option File := do
  guard (d < 16)
  return {s with
    x := fun i => if i == d then some a else s.x i
    base := fun i => if i == d then none else s.base i
    xWrites := s.xWrites ||| (1 <<< d)}

def File.putV (s : File) (d : Nat) (a : VectorValue) : Option File := do
  guard (volatileV d)
  return {s with
    v := fun i => if i == d then some a else s.v i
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
    let (lo, t) ← s.load n ((w >>> 10) % 4096) 1
    return ← t.putV d (.full (.word lo) (.word (lo+1)))
  guard (volatileV n)
  let v ← s.v n
  let mov := w &&& 0xfffffc00
  if mov == 0x0e043c00 then
    let .single r := v | none
    return ← s.put d r
  if mov == 0x4e083c00 then
    if let .double r := v then return ← s.put d r
  if mov == 0x4e083c00 || mov == 0x4e183c00 then
    let .full a b := v | none
    let x := if mov == 0x4e083c00 then a else b
    return ← s.put d (x.scalar?.getD (.packed x))
  if w &&& 0xfffffc00 == 0x0e023c00 then
    match v with
    | .half h => return ← s.put d h
    | .full x _ => return ← s.put d (.halfLane x)
    | _ => none
  if w &&& 0xffe1fc00 == 0x0e013c00 then
    let i := m / 2
    match v with
    | .single _ | .double _ => none
    | .low a =>
      guard (i == 0)
      return ← s.put d a
    | .half a =>
      guard (i < 2)
      return ← s.put d (.byte a i)
    | .full a b =>
      let x := if i < 8 then a else b
      if let some y := x.scalar? then return ← s.put d (.byte y (i % 8))
      return ← s.put d (.readLane x (i % 8))
  let .full a b := v | none
  let op := w &&& 0xffe0fc00
  -- @ref LLP 0049.017.007#revision — Q selects the source half.
  -- Read both sources and any old accumulator before the single write.
  if [0x2ea0c000, 0x6ea0c000, 0x2ea08000, 0x6ea08000].contains op then
    guard (volatileV m)
    let .full c e ← s.v m | none
    let (x,y) := if op &&& 0x40000000 == 0 then (a,c) else (b,e)
    let lo := Lanes.product 0 x y
    let hi := Lanes.product 1 x y
    if op &&& 0x4000 != 0 then return ← s.putV d (.full lo hi)
    guard (volatileV d)
    let .full u v ← s.v d | none
    return ← s.putV d (.full (.wide 8 u lo) (.wide 8 v hi))
  -- @ref LLP 0046.036#proposal — decode only the full-width register forms.
  let combine := match op with
    | 0x4ea01c00 => some Lanes.bor
    | 0x4e601c00 => some Lanes.bic
    | 0x6e201c00 => some Lanes.eor
    | 0x4e208400 => some Lanes.add
    | 0x4e608400 => some (Lanes.wide 2)
    | 0x4ea08400 => some (Lanes.wide 4)
    | 0x4ee08400 => some (Lanes.wide 8)
    | _ => none
  if let some f := combine then
    guard (volatileV m)
    let .full c e ← s.v m | none
    return ← s.putV d (.full (f a c) (f b e))
  -- Decode Q, U, size and opcode, ignoring only the two register fields.
  let pair := match mov with
    | 0x6e202800 | 0x6e206800 => some 1
    | 0x6e602800 | 0x6e606800 => some 2
    | 0x6ea02800 | 0x6ea06800 => some 4
    | _ => none
  if let some k := pair then
    if mov &&& 0x4000 != 0 then
      guard (volatileV d)
      let .full c e ← s.v d | none
      return ← s.putV d (.full (.wide (2*k) c (.pairs k a)) (.wide (2*k) e (.pairs k b)))
    return ← s.putV d (.full (.pairs k a) (.pairs k b))
  match mov with
  | 0x6e703800 => return ← s.putV d (.single (.wideReduce 2 a b))
  | 0x6eb03800 => return ← s.putV d (.double (.wideReduce 4 a b))
  | 0x4e205800 => return ← s.putV d (.full (.count a) (.count b))
  | 0x4e31b800 => return ← s.putV d (.low (.reduce 8 a b))
  | 0x6e303800 => return ← s.putV d (.half (.reduce 16 a b))
  | 0x6e30a800 =>
    match a.scalar?, b.scalar? with
    | some x, some y => return ← s.putV d (.low (.maximum x y))
    | _, _ => return ← s.putV d (.low (.maxBytes a b))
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
    guard (imm ≤ 2)
    let (i, t) ← s.load n imm 2
    let a := VectorValue.full (.word i) (.word (i+1))
    let b := VectorValue.full (.word (i+2)) (.word (i+3))
    return ← (← t.putV d a).putV e b
  guard (d < 16 && e < 16 && imm ≤ 6 && imm % 2 == 0)
  let (i, t) ← s.load n (imm / 2) 1
  return ← (← t.put d (.input i)).put e (.input (i+1))

def step (s : File) (w : Nat) : Option File := do
  let d := w % 32
  let n := (w >>> 5) % 32
  let m := (w >>> 16) % 32
  guard (w < 2^32)
  let pair := w &&& 0xffc00000
  if pair == 0xad400000 || pair == 0xa9400000 then
    return ← pairStep s w d n (pair == 0xad400000)
  if [0x3d,0x4e,0x6e,0x0e,0x2e].contains (w >>> 24) then
    return ← vectorStep s w d n m
  let a ← s.x n
  if w &&& 0xfffffc00 == 0xdac00c00 then return ← s.put d (.reverse a)
  let k := (w >>> 10) % 64
  if w &&& 0xffc00000 == 0xd3400000 then
    let r := (w >>> 16) % 64
    if k == 63 then return ← s.put d (.right a r)
    if r == k+1 then return ← s.put d (.left a (64-r))
    guard (r ≤ k)
    let v := if r == 0 then a else Value.right a r
    return ← s.put d (.alu .band v (.num (2^(k+1-r)-1)))
  if w &&& 0xffe00000 == 0x93c00000 && n == m then
    return ← s.put d (.rotate a k)
  let b ← s.x m
  if w &&& 0xffe00c00 == 0x9a800000 then
    return {(← s.put d (← select s ((w >>> 12) % 16) a b)) with readsFlags := true}
  let op := w &&& 0xffe0fc00
  if op == 0xab000000 || op == 0xeb000000 then
    let add := op == 0xab000000
    let r := Value.alu (if add then .add else .sub) a b
    return {(← s.put d r) with flags := some (add, a, b, r)}
  if op == 0x8a200000 then return ← s.put d (.clear a b)
  let kind ← match op with
    | 0x8b000000 => some Op.add
    | 0xcb000000 => some Op.sub
    | 0x8a000000 => some Op.band
    | 0xaa000000 => some Op.bor
    | 0xca000000 => some Op.xor
    | 0x9b007c00 => some Op.mul
    | _ => none
  return ← s.put d (.alu kind a b)

-- @ref LLP 0046.034#revision — X and V have disjoint codes.
-- A byte-wise computation is not generally a word computation.
def File.output (s : File) (r : Nat) : Option Value := do
  if r < 16 then return ← s.x r
  guard (locationOK r)
  let .full lo hi ← s.v ((r-16)/2) | none
  let x := if r%2 == 0 then lo else hi
  return x.scalar?.getD (.packed x)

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
      guard (volatileV r)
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
  guard (validLayout p && p.registers.all locationOK && decide p.registers.Nodup)
  guard (p.outputs.all locationOK)
  let mut s : File := {}
  let mut expected := 0
  let mut first := 0
  for ((r, (unit, size)), i) in (p.registers.zip p.layout).zipIdx do
    -- @ref LLP 0046.038#revision — a pair is keyed by physical lane.
    -- Argument order, including intervening views, determines the values.
    if r ≥ 16 then
      guard (!p.leaf && unit == 0)
      let other := p.registers.idxOf (r ^^^ 1)
      guard (p.layout[other]? == some (0,0))
      if r%2 == 0 then
        let read := s.v
        let v := VectorValue.full (.word first) (.word (startWord p other))
        s := {s with v := fun j => if j == (r-16)/2 then some v else read j}
      first := first + 1
    else if unit == 0 then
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
