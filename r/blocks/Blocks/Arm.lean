import Blocks.Kept
/-!
# What arm64 instructions do

LLP 0068.010. A machine word becomes steps of the core. **This file is trusted**, so it is held against the machine: `tests/arm.py` runs each
instruction here on thousands of states, in Lean and on the processor. Nobody has to trust an assembler, because what is read here are the
words that run.

A register is a value of a turn: `x0` to `x30` have 64 bits, `v0` to `v31` have 16 lanes of 8 bits, and N, Z, C and V have one bit each.
What isn't in the table has no meaning, and then the block is refused.
-/
namespace Blocks.Arm

/-! ## Registers as values of a turn -/

def base : Nat := 1000000
def vec (r : Nat) : Nat := 31 + r
def flag (f : Nat) : Nat := 63 + f                                   -- N Z C V
def mark : Nat := 67                                                 -- none: how many blocks there were
def bank : Nat := 68                                                 -- a way out has registers of its own, so that nothing is lost if it isn't taken

def width (r : Nat) : Nat :=
  if r < 2 * bank then
    let r := r % bank
    if r < 31 then 64 else if r < 63 then 8 else if r < 67 then 1 else 64
  else [1, 8, 16, 32, 64, 128].getD ((r - 2 * bank) % 6) 1

def withRegs (Γ : Sig) : Sig := { Γ with tmp := fun x => if x < base then Γ.tmp x else width (x - base) }

/-- What is in an `x` register: a number, the address `off` bytes behind element `i` of a piece, the address of its first element, `i + off`,
something of the compiler's that no instruction of the author may touch, or, where a block or `leave` begins, what may be an address from before.
Addresses are no numbers here: nobody can calculate with them, but move them by a fixed distance. -/
inductive At
  | data | ptr (p : Nat) (off : Int) | start (p : Nat) | idx (off : Int) | own | lost
  deriving DecidableEq, Repr

variable {Γ : Sig}

structure S (Γ : Sig) where
  steps : List (Step Γ) := []                                        -- the newest first
  next : Nat := 0
  at' : Array At := Array.replicate 31 .data
  wrote : List Nat := []
  addresses : List Nat := []                                         -- registers that got an address: their `Tmp` is not what is in them
  outside : List Nat := []                                           -- and what the ways out write
  flags : Bool := true                                               -- may they be read?
  on : Ex Γ 1 := .lit 1#1                                            -- for what is written into memory
  memory : Bool := true                                              -- may it be used?

abbrev M (Γ : Sig) := ReaderT (Nat → Nat) (StateT (S Γ) (Except String))

def emit (s : Step Γ) : M Γ Unit := modify fun t => { t with steps := s :: t.steps }

/-- A value of its own, so that nothing is worked out twice. -/
def name (n : Nat) (e : Ex Γ w) : M Γ (Ex Γ w) := do
  let some c := [1, 8, 16, 32, 64, 128].idxOf? w | throw s!"{w} bits"
  let k := (← get).next
  let x := base + 2 * bank + 6 * k + c
  modify fun t => { t with next := k + 1 }
  emit (.tmp x n (.cut 0 _ e))
  return .cut 0 w (.tmp x)

/-! ## Words -/

def lit (w n : Nat) : Ex Γ w := .lit (BitVec.ofNat w n)
def ones (w : Nat) : Ex Γ w := .lit (BitVec.allOnes w)
def inv (a : Ex Γ w) : Ex Γ w := .bin .xor a (ones w)
def add (a b : Ex Γ w) : Ex Γ w := .bin .add a b
def sub (a b : Ex Γ w) : Ex Γ w := .bin .sub a b
def mul (a b : Ex Γ w) : Ex Γ w := .bin .mul a b
def and' (a b : Ex Γ w) : Ex Γ w := .bin .and a b
def or' (a b : Ex Γ w) : Ex Γ w := .bin .or a b
def xor' (a b : Ex Γ w) : Ex Γ w := .bin .xor a b
def ux (v : Nat) (a : Ex Γ w) : Ex Γ v := .cut 0 v a
def top (a : Ex Γ w) : Ex Γ 1 := .cut (w - 1) 1 a
def sx (v : Nat) (a : Ex Γ w) : Ex Γ v := .pick (top a) (or' (ux v a) (.lit (BitVec.allOnes v <<< w))) (ux v a)
def shl (n : Nat) (a : Ex Γ w) : Ex Γ w := if n = 0 then a else .cut 0 w (.cat (.cut 0 (w - n) a) (lit n 0))
def shr (n : Nat) (a : Ex Γ w) : Ex Γ w := .cut n w a
def sar (n : Nat) (a : Ex Γ w) : Ex Γ w := .cut (min n w) w (sx (w + w) a)
def ror (n : Nat) (a : Ex Γ w) : Ex Γ w := if n = 0 then a else .cut n w (.cat a a)
def slt (a b : Ex Γ w) : Ex Γ 1 := let m := lit w (2 ^ (w - 1)); .lt (xor' a m) (xor' b m)
def mask (c : Ex Γ 1) : Ex Γ w := .pick c (ones w) (lit w 0)

/-- Neighbours become one, `n` times. -/
def widen : Nat → Ex Γ w → (v : Nat) × Ex Γ v
  | 0, e => ⟨_, e⟩
  | n + 1, e => widen n (.join e)
def narrow : Nat → (v : Nat) × Ex Γ v → (v : Nat) × Ex Γ v
  | 0, e => e
  | n + 1, ⟨w, e⟩ => narrow n ⟨w / 2, .half (w / 2) (.cut 0 (w / 2 + w / 2) e)⟩
def up (n : Nat) (a : Ex Γ w) : Ex Γ (w <<< n) := .cut 0 _ (widen n a).2
def down (n : Nat) (a : Ex Γ w) : Ex Γ (w >>> n) := .cut 0 _ (narrow n ⟨w, a⟩).2

/-- The other way round, `n` lanes. -/
def back (n : Nat) (a : Ex Γ w) : Ex Γ w := .mix n ((List.range n).map (n - 1 - ·)) a a
def lane (j : Nat) (a : Ex Γ w) : Ex Γ w := .mix (j + 1) (List.replicate 64 j) a a
def log (n : Nat) : Nat := n.log2

/-! ## Registers -/

def number (r : Nat) : M Γ Nat := return (← read) r

def getX (w r : Nat) : M Γ (Ex Γ w) := do
  if r = 31 then return lit w 0
  match (← get).at'.getD r .own with
  | .data => return .cut 0 w (.tmp (← number r))
  | .idx off => return .cut 0 w (add .turn (.lit (BitVec.ofInt 64 off)))
  | .own => throw s!"x{r} belongs to the system or the compiler here"
  | _ => throw s!"x{r} holds an address, and that is no number"

def setAt (r : Nat) (a : At) : M Γ Unit := do
  if (← get).at'.getD r .own = .own then throw s!"x{r} belongs to the system or the compiler"
  if r = 18 ∨ r ≥ 29 then throw s!"x{r} belongs to the system"
  modify fun t => { t with at' := t.at'.setIfInBounds r a, wrote := r :: t.wrote, addresses := if a = .data then t.addresses else r :: t.addresses }

def setX (r : Nat) (e : Ex Γ w) : M Γ Unit := do
  if r = 31 then return
  setAt r .data
  emit (.tmp (← number r) 1 (.cut 0 _ (.cut 0 64 e)))

def getFlag (f : Nat) : M Γ (Ex Γ 1) := do
  unless (← get).flags do throw "the flags aren't those of this block here"
  return .cut 0 1 (.tmp (← number (flag f)))

def setFlags (n z c v : Ex Γ 1) : M Γ Unit := do
  let l ← [n, z, c, v].mapM (name 1)
  for (e, f) in l.zipIdx do emit (.tmp (← number (flag f)) 1 (.cut 0 _ e))
  modify fun t => { t with flags := true }

/-- `16 >> s` lanes of `8 << s` bits. -/
def getV (s r : Nat) : M Γ (Ex Γ (8 <<< s)) := do name (16 >>> s) (up s (.cut 0 8 (.tmp (← number (vec r)))))

/-- `n` lanes, and the rest of the register is 0. -/
def setV (r n : Nat) (e : Ex Γ w) : M Γ Unit := do
  let e ← name n e
  modify fun t => { t with wrote := vec r :: t.wrote }
  emit (.tmp (← number (vec r)) 16 (.cut 0 _ (narrow (log (w / 8)) ⟨w, e⟩).2))

def lanes (q s : Nat) : Nat := (8 <<< q) >>> s

/-- The upper half gets these, and the lower half stays. -/
def setUpper (r s : Nat) (e : Ex Γ (8 <<< s)) : M Γ Unit := do
  let n := lanes 0 s
  let e ← name n e
  setV r (2 * n) (.mix n (List.range (2 * n)) (← getV s r) e)

def setHalf (q r s : Nat) (e : Ex Γ (8 <<< s)) : M Γ Unit := if q = 0 then setV r (lanes 0 s) e else setUpper r s e

/-- The lower half of a register, or the upper one. -/
def getHalf (q s r : Nat) : M Γ (Ex Γ (8 <<< s)) := do
  let n := lanes 0 s
  let v ← getV s r
  if q = 0 then return v else return .mix (2 * n) ((List.range n).map (· + n)) v v

def cond (c : Nat) : M Γ (Ex Γ 1) := do
  let e ← match c / 2 with
    | 0 => getFlag 1
    | 1 => getFlag 2
    | 2 => getFlag 0
    | 3 => getFlag 3
    | 4 => return ← flip c (and' (← getFlag 2) (inv (← getFlag 1)))
    | 5 => return ← flip c (inv (xor' (← getFlag 0) (← getFlag 3)))
    | 6 => return ← flip c (and' (inv (← getFlag 1)) (inv (xor' (← getFlag 0) (← getFlag 3))))
    | _ => return lit 1 1
  flip c e
where flip (c : Nat) (e : Ex Γ 1) : M Γ (Ex Γ 1) := return if c % 2 = 0 then e else inv e

/-! ## Calculating -/

/-- `a + b` and its flags. -/
def addFlags (a b r : Ex Γ w) (carry : Ex Γ 1) : M Γ Unit := setFlags (top r) (.eq r (lit w 0)) carry (top (and' (xor' a r) (xor' b r)))
def subFlags (a b r : Ex Γ w) (carry : Ex Γ 1) : M Γ Unit := setFlags (top r) (.eq r (lit w 0)) carry (top (and' (xor' a b) (xor' a r)))

def addSub (o s : Nat) (a b : Ex Γ w) : M Γ (Ex Γ w) := do
  let r ← name 1 (if o = 0 then add a b else sub a b)
  if s = 1 then if o = 0 then addFlags a b r (.lt r a) else subFlags a b r (inv (.lt a b))
  return r

/-- With a carry, in two parts: neither can carry if the other did. -/
def addSubCarry (o s : Nat) (a b : Ex Γ w) : M Γ (Ex Γ w) := do
  let c ← getFlag 2
  if o = 0 then
    let t ← name 1 (add a b)
    let r ← name 1 (add t (ux w c))
    if s = 1 then addFlags a b r (or' (.lt t a) (.lt r t))
    return r
  else
    let no := ux w (inv c)
    let t ← name 1 (sub a b)
    let r ← name 1 (sub t no)
    if s = 1 then subFlags a b r (inv (or' (.lt a b) (.lt t no)))
    return r

def shift (t n : Nat) (a : Ex Γ w) : M Γ (Ex Γ w) := do
  if n ≥ w then throw "a shift that is too far"
  return match t with | 0 => shl n a | 1 => shr n a | 2 => sar n a | _ => ror n a

/-- By as much as another register says, one bit of that after the other. -/
def shiftBy (t : Nat) (a b : Ex Γ w) : M Γ (Ex Γ w) := do
  let mut a := a
  for j in List.range (log w) do
    a ← name 1 (.pick (.cut j 1 b) (← shift t (2 ^ j) a) a)
  return a

def logic (o : Nat) (a b : Ex Γ w) : M Γ (Ex Γ w) := do
  let r ← name 1 (match o with | 1 => or' a b | 2 => xor' a b | _ => and' a b)
  if o = 3 then setFlags (top r) (.eq r (lit w 0)) (lit 1 0) (lit 1 0)
  return r

/-- The number that a logical instruction has in it: a run of ones in elements of some size. -/
def bitMask (w N r s : Nat) : M Γ Nat := do
  let size := N * 64 + (63 - s)
  if size = 0 then throw "no such number"
  let e := 2 ^ log size
  if e < 2 ∨ e > w then throw "no such number"
  let n := s % e + 1
  if n = e then throw "no such number"
  let one := (2 ^ n - 1)
  let r := r % e
  let one := (one >>> r ||| one <<< (e - r)) % 2 ^ e
  return (List.range (w / e)).foldl (fun a j => a + one <<< (e * j)) 0

/-- Bits as lanes, and back. -/
def bits (a : Ex Γ w) : Ex Γ 1 := .cut 0 1 (narrow (log w) ⟨w, a⟩).2
def unbits (w : Nat) (a : Ex Γ 1) : Ex Γ w := .cut 0 w (widen (log w) a).2
def bytes (a : Ex Γ w) : Ex Γ 8 := .cut 0 8 (narrow (log (w / 8)) ⟨w, a⟩).2
def unbytes (w : Nat) (a : Ex Γ 8) : Ex Γ w := .cut 0 w (widen (log (w / 8)) a).2
def leading (a : Ex Γ w) : Ex Γ w := .first w w (back w (bits a))

/-- The bytes in groups of `g`, each the other way round. -/
def groups (n g : Nat) (a : Ex Γ 8) : Ex Γ 8 := .mix n ((List.range n).map fun j => j / g * g + (g - 1 - j % g)) a a

/-! ## Vectors -/

def maxU (a b : Ex Γ w) : Ex Γ w := .pick (.lt a b) b a
def minU (a b : Ex Γ w) : Ex Γ w := .pick (.lt b a) b a
def maxS (a b : Ex Γ w) : Ex Γ w := .pick (slt a b) b a
def minS (a b : Ex Γ w) : Ex Γ w := .pick (slt b a) b a
def least (u : Nat) : {w : Nat} → Ex Γ w → Ex Γ w → Ex Γ 1 := if u = 1 then .lt else slt
def ext (u v : Nat) (a : Ex Γ w) : Ex Γ v := if u = 1 then ux v a else sx v a
def differ (u : Nat) (a b : Ex Γ w) : Ex Γ w := .pick (least u a b) (sub b a) (sub a b)

/-- Lane `j` of a sum of neighbours, first those of `a` and then those of `b`, `n` lanes each. -/
def pairs (n : Nat) (f : Ex Γ w → Ex Γ w → Ex Γ w) (a b : Ex Γ w) : Ex Γ w :=
  f (.mix n ((List.range n).map (2 * ·)) a b) (.mix n ((List.range n).map (2 * · + 1)) a b)

/-- As near as `v` bits allow. -/
def fitU (v : Nat) (a : Ex Γ w) : Ex Γ v := .pick (.lt (lit w (2 ^ v - 1)) a) (ones v) (.cut 0 v a)
def fitS (v : Nat) (a : Ex Γ w) : Ex Γ v :=
  .pick (slt (lit w (2 ^ (v - 1) - 1)) a) (lit v (2 ^ (v - 1) - 1)) (.pick (slt a (lit w (2 ^ w - 2 ^ (v - 1)))) (lit v (2 ^ (v - 1))) (.cut 0 v a))
def fitSU (v : Nat) (a : Ex Γ w) : Ex Γ v := .pick (top a) (lit v 0) (fitU v a)

/-- Three registers of the same kind: what goes into a lane. `d` is what was in there. -/
def same (u o size n : Nat) (a b d : Ex Γ w) : Except String (Ex Γ w) :=
  let v := w + 1
  let wide (f : Ex Γ v → Ex Γ v → Ex Γ v) : Ex Γ w := .cut 1 w (f (ext u v a) (ext u v b))
  match o with
  | 0 => .ok (wide add)
  | 2 => .ok (wide fun a b => add (add a b) (lit v 1))
  | 4 => .ok (wide sub)
  | 1 => let r := add a b
    .ok (if u = 1 then .pick (.lt r a) (ones w) r else .pick (top (and' (xor' a r) (xor' b r))) (.pick (top a) (lit w (2 ^ (w - 1))) (lit w (2 ^ (w - 1) - 1))) r)
  | 5 => let r := sub a b
    .ok (if u = 1 then .pick (.lt a b) (lit w 0) r else .pick (top (and' (xor' a b) (xor' a r))) (.pick (top a) (lit w (2 ^ (w - 1))) (lit w (2 ^ (w - 1) - 1))) r)
  | 3 => .ok (match u, size with
    | 0, 0 => and' a b | 0, 1 => and' a (inv b) | 0, 2 => or' a b | 0, _ => or' a (inv b)
    | _, 0 => xor' a b
    | _, 1 => or' (and' d a) (and' (inv d) b)
    | _, 2 => or' (and' b a) (and' (inv b) d)
    | _, _ => or' (and' b d) (and' (inv b) a))
  | 6 => .ok (mask (least u b a))
  | 7 => .ok (mask (inv (least u a b)))
  | 12 => .ok (if u = 1 then maxU a b else maxS a b)
  | 13 => .ok (if u = 1 then minU a b else minS a b)
  | 14 => .ok (differ u a b)
  | 15 => .ok (add d (differ u a b))
  | 16 => .ok (if u = 1 then sub a b else add a b)
  | 17 => .ok (mask (if u = 1 then .eq a b else inv (.eq (and' a b) (lit w 0))))
  | 18 => if size = 3 then .error "no such instruction" else .ok (if u = 1 then sub d (mul a b) else add d (mul a b))
  | 19 => if u = 1 ∨ size = 3 then .error "no such instruction" else .ok (mul a b)
  | 20 => if size = 3 then .error "no such instruction" else .ok (pairs n (if u = 1 then maxU else maxS) a b)
  | 21 => if size = 3 then .error "no such instruction" else .ok (pairs n (if u = 1 then minU else minS) a b)
  | 23 => if u = 1 then .error "no such instruction" else .ok (pairs n add a b)
  | _ => .error "no meaning for this yet"

/-- Shifts by a fixed distance, in lanes of `w` bits. -/
def shifted (u o : Nat) (h : Nat) (a d : Ex Γ w) : Except String (Ex Γ w) :=
  let right := 2 * w - h
  let far (u : Nat) : Ex Γ w := if u = 1 then shr right a else sar right a
  let near : Ex Γ w := .cut right w (add (ext u (w + w) a) (lit (w + w) (2 ^ (right - 1))))
  match u, o with
  | _, 0 => .ok (far u)
  | _, 2 => .ok (add d (far u))
  | _, 4 => .ok near
  | _, 6 => .ok (add d near)
  | 1, 8 => .ok (or' (shr right a) (and' d (.lit (~~~(BitVec.allOnes w >>> right)))))
  | 0, 10 => .ok (shl (h - w) a)
  | 1, 10 => .ok (or' (shl (h - w) a) (and' d (lit w (2 ^ (h - w) - 1))))
  | _, _ => .error "no meaning for this yet"

/-- A byte out of `n` tables of 16, or `other`. -/
def look (tables : List (Ex Γ 8)) (j other : Ex Γ 8) : Ex Γ 8 :=
  tables.zipIdx.foldl (fun e (t, k) => (List.range 16).foldl (fun e m => .pick (.eq j (lit 8 (16 * k + m))) (lane m t) e) e) other

/-! ## Memory -/

/-- `n` bytes from `off` behind the address in `r` on: the piece, the first element, and how many. -/
def place (r : Nat) (off : Int) (n : Nat) : M Γ (Nat × Nat × Nat) := do
  unless (← get).memory do throw "no memory here"
  if r = 31 then throw "the stack belongs to the system or the compiler"
  match (← get).at'.getD r .own with
  | .ptr p o =>
    let at' := o + off
    let e := Γ.mem p / 8
    if at' < 0 then throw s!"x{r} looks before turn i"
    if e = 0 ∨ at'.toNat % e ≠ 0 ∨ n % e ≠ 0 then throw s!"x{r} looks at a part of an element"
    return (p, at'.toNat / e, n / e)
  | _ => throw s!"x{r} holds no address"

/-- `n` bytes as lanes. -/
def loads (r : Nat) (off : Int) (n : Nat) : M Γ (Ex Γ 8) := do
  let (p, first, count) ← place r off n
  let some c := [1, 8, 16, 32, 64, 128].idxOf? (Γ.mem p) | throw "elements of another size"
  let k := (← get).next
  let x := base + 2 * bank + 6 * k + c
  modify fun t => { t with next := k + 1 }
  if h : Γ.mem p = Γ.tmp x then emit (.load (.lit 1#1) 0 x count p first h) else throw "elements of another size"
  name n (bytes (.tmp x : Ex Γ (Γ.tmp x)))

def stores (r : Nat) (off : Int) (n : Nat) (e : Ex Γ 8) : M Γ Unit := do
  let (p, first, count) ← place r off n
  let e ← name n e
  emit (.store (← get).on 0 p count first (unbytes _ e))

/-- An address that moves by a fixed distance. -/
def move (d n : Nat) (off : Int) : M Γ Unit := do
  match (← get).at'.getD n .own with
  | .ptr p o => setAt d (.ptr p (o + off))
  | .idx o => setAt d (.idx (o + off))
  | _ => throw s!"x{n} holds no address"

def moves (r : Nat) : M Γ Bool := do
  if r = 31 then return false
  match (← get).at'.getD r .own with | .ptr .. | .idx _ | .start _ => return true | _ => return false

/-- One register from memory or into it: `size` is the logarithm of its bytes. `opc` is 0 to write, 1 to read, and with a sign 2 for 64 bits and
3 for 32. -/
def transfer (v size opc t r : Nat) (off : Int) : M Γ Unit := do
  let n := 1 <<< size
  if v = 1 then
    if opc = 0 then stores r off n (.cut 0 8 (.tmp (← number (vec t)))) else setV t n (← loads r off n)
  else match opc with
    | 0 => stores r off n (bytes (← getX (8 * n) t))
    | 1 => setX t (unbytes (8 * n) (← loads r off n))
    | 2 => if size ≥ 3 then throw "no such instruction" else setX t (sx 64 (unbytes (8 * n) (← loads r off n)))
    | _ => if size ≥ 2 then throw "no such instruction" else setX t (sx 32 (unbytes (8 * n) (← loads r off n)))

/-- `kind` is 0 for a fixed distance, 1 for moving the address after that and 3 before. -/
def addressed (kind r : Nat) (off : Int) (go : Int → M Γ Unit) : M Γ Unit := do
  match kind with
  | 0 => go off
  | 1 => go 0; move r r off
  | 3 => go off; move r r off
  | _ => throw "no such instruction"

def signed (w n : Nat) : Int := (BitVec.ofNat w n).toInt

/-- Several registers at once, `s` of them taking turns. -/
def together (load q size regs s t r : Nat) : M Γ Unit := do
  let n := regs * (8 <<< q)
  let e := 1 <<< size
  let per := 8 <<< q
  if q = 0 ∧ size = 3 ∧ s > 1 then throw "no such instruction"
  -- Where byte `b` of register `j` is in memory.
  let spot (j b : Nat) : Nat := if s = 1 then j * per + b else (b / e * s + j) * e + b % e
  if load = 1 then
    let m ← loads r 0 n
    for j in List.range regs do setV ((t + j) % 32) per (.mix n ((List.range per).map (spot j)) m m)
  else
    let all := (List.range regs).flatMap fun j => (List.range per).map fun b => (spot j b, 16 * j + b)
    let table := (List.range n).map fun b => (all.lookup b).getD 0
    let v ← (List.range regs).mapM fun j => do return (.cut 0 8 (.tmp (← number (vec ((t + j) % 32)))) : Ex Γ 8)
    let v ← name 32 (.mix 16 (List.range 32) (v.getD 0 (lit 8 0)) (v.getD 1 (lit 8 0))) >>= fun a => do
      let b ← name 32 (.mix 16 (List.range 32) (v.getD 2 (lit 8 0)) (v.getD 3 (lit 8 0)))
      return Ex.mix 32 table a b
    stores r 0 n v

/-! ## The table -/

abbrev Fields := Char → Nat

/-- The bits of a pattern are 0, 1, or a letter that names a field. -/
def fits (pattern : List Char) (w : Nat) : Option Fields := Id.run do
  let mut fields : List (Char × Nat) := []
  let mut j := 32
  for c in pattern do
    if c = ' ' then continue
    j := j - 1
    let b := w >>> j % 2
    if c = '0' ∨ c = '1' then
      if b ≠ (if c = '1' then 1 else 0) then return none
    else fields := (c, 2 * (fields.lookup c).getD 0 + b) :: fields
  if j ≠ 0 then return none
  return some fun c => (fields.lookup c).getD 0

def need (c : Bool) : M Γ Unit := unless c do throw "no such instruction"
/-- 31 is the stack pointer here. -/
def noStack (r : Nat) : M Γ Unit := if r = 31 then throw "the stack belongs to the system or the compiler" else return
def lift' (e : Except String α) : M Γ α := match e with | .ok a => return a | .error e => throw e

def general : List (String × (Fields → M Γ Unit)) := [
  ("11010101 00000011 00100000 00011111", fun _ => return),                                                       -- nop
  ("z o s 100010 h iiiiiiiiiiii nnnnn ddddd", fun f => do                                                          -- add, sub: a number
    let v := f 'i' <<< (12 * f 'h')
    noStack (f 'n'); if f 's' = 0 then noStack (f 'd')
    if f 'z' = 1 ∧ f 's' = 0 then if ← moves (f 'n') then return ← move (f 'd') (f 'n') (if f 'o' = 0 then v else -v)
    let w := 32 <<< f 'z'
    setX (f 'd') (← addSub (f 'o') (f 's') (← getX w (f 'n')) (lit w v))),
  ("z oo 100100 N rrrrrr ssssss nnnnn ddddd", fun f => do                                                          -- and, orr, eor, ands: a number
    if f 'o' ≠ 3 then noStack (f 'd')
    need (f 'z' = 1 ∨ f 'N' = 0)
    let w := 32 <<< f 'z'
    setX (f 'd') (← logic (f 'o') (← getX w (f 'n')) (lit w (← bitMask w (f 'N') (f 'r') (f 's'))))),
  ("z oo 100101 hh iiiiiiiiiiiiiiii ddddd", fun f => do                                                            -- movn, movz, movk
    let w := 32 <<< f 'z'; let s := 16 * f 'h'
    need (s < w ∧ f 'o' ≠ 1)
    match f 'o' with
    | 0 => setX (f 'd') (inv (lit w (f 'i' <<< s)))
    | 2 => setX (f 'd') (lit w (f 'i' <<< s))
    | _ => setX (f 'd') (or' (and' (← getX w (f 'd')) (inv (lit w (65535 <<< s)))) (lit w (f 'i' <<< s)))),
  ("z oo 100110 N rrrrrr ssssss nnnnn ddddd", fun f => do                                                          -- sbfm, bfm, ubfm
    let w := 32 <<< f 'z'; let r := f 'r'; let s := f 's'
    need (f 'N' = f 'z' ∧ r < w ∧ s < w ∧ f 'o' ≠ 3)
    let a ← getX w (f 'n')
    let (n, put) := if s ≥ r then (s - r + 1, 0) else (s + 1, w - r)
    let part : Ex Γ n := .cut (if s ≥ r then r else 0) n a
    match f 'o' with
    | 0 => setX (f 'd') (shl put (sx w part))
    | 1 => setX (f 'd') (or' (and' (← getX w (f 'd')) (inv (lit w ((2 ^ n - 1) <<< put)))) (shl put (ux w part)))
    | _ => setX (f 'd') (shl put (ux w part))),
  ("z 00 100111 N 0 mmmmm ssssss nnnnn ddddd", fun f => do                                                         -- extr
    let w := 32 <<< f 'z'
    need (f 'N' = f 'z' ∧ f 's' < w)
    setX (f 'd') (.cut (f 's') w (.cat (← getX w (f 'n')) (← getX w (f 'm'))))),
  ("z oo 01010 tt N mmmmm iiiiii nnnnn ddddd", fun f => do                                                         -- and, orr, eor, ands, and not
    let w := 32 <<< f 'z'
    if f 'z' = 1 ∧ f 'o' = 1 ∧ f 'n' = 31 ∧ f 'i' = 0 ∧ f 'N' = 0 then
      if ← moves (f 'm') then return ← setAt (f 'd') ((← get).at'.getD (f 'm') .own)
    let b ← shift (f 't') (f 'i') (← getX w (f 'm'))
    setX (f 'd') (← logic (f 'o') (← getX w (f 'n')) (if f 'N' = 1 then inv b else b))),
  ("z o s 01011 tt 0 mmmmm iiiiii nnnnn ddddd", fun f => do                                                        -- add, sub
    let w := 32 <<< f 'z'
    need (f 't' ≠ 3)
    match (← get).at'.getD (f 'n') .data, (← get).at'.getD (f 'm') .data with
    | .start p, .idx o =>
      need (f 'z' = 1 ∧ f 'o' = 0 ∧ f 's' = 0 ∧ f 't' = 0 ∧ 8 <<< f 'i' = Γ.mem p)
      setAt (f 'd') (.ptr p (o * (1 <<< f 'i' : Nat)))
    | _, _ => setX (f 'd') (← addSub (f 'o') (f 's') (← getX w (f 'n')) (← shift (f 't') (f 'i') (← getX w (f 'm'))))),
  ("z o s 01011 001 mmmmm xxx iii nnnnn ddddd", fun f => do                                                        -- add, sub: a part of a register
    noStack (f 'n'); if f 's' = 0 then noStack (f 'd')
    let w := 32 <<< f 'z'
    need (f 'i' ≤ 4)
    let n := min w (8 <<< (f 'x' % 4))
    let b : Ex Γ n := .cut 0 n (← getX w (f 'm'))
    setX (f 'd') (← addSub (f 'o') (f 's') (← getX w (f 'n')) (shl (f 'i') (ext (1 - f 'x' / 4) w b)))),
  ("z o s 11010000 mmmmm 000000 nnnnn ddddd", fun f => do                                                          -- adc, sbc
    let w := 32 <<< f 'z'
    setX (f 'd') (← addSubCarry (f 'o') (f 's') (← getX w (f 'n')) (← getX w (f 'm')))),
  ("z o 1 11010010 mmmmm cccc i 0 nnnnn 0 ffff", fun f => do                                                       -- ccmn, ccmp
    let w := 32 <<< f 'z'
    let c ← name 1 (← cond (f 'c'))
    let a ← getX w (f 'n')
    let b ← if f 'i' = 1 then pure (lit w (f 'm')) else getX w (f 'm')
    let _ ← addSub (f 'o') 1 a b
    let l ← (List.range 4).mapM fun j => do return Ex.pick c (← getFlag j) (lit 1 (f 'f' >>> (3 - j)))
    match l with | [n, z, c, v] => setFlags n z c v | _ => return),
  ("z o 0 11010100 mmmmm cccc 0 b nnnnn ddddd", fun f => do                                                        -- csel, csinc, csinv, csneg
    let w := 32 <<< f 'z'
    let m ← getX w (f 'm')
    let m := match f 'o', f 'b' with | 0, 0 => m | 0, _ => add m (lit w 1) | _, 0 => inv m | _, _ => sub (lit w 0) m
    setX (f 'd') (.pick (← cond (f 'c')) (← getX w (f 'n')) m)),
  ("z 00 11010110 mmmmm 0010 tt nnnnn ddddd", fun f => do                                                          -- lsl, lsr, asr, ror by a register
    let w := 32 <<< f 'z'
    setX (f 'd') (← shiftBy (f 't') (← getX w (f 'n')) (← getX w (f 'm')))),
  ("z 10 11010110 00000 000 ooo nnnnn ddddd", fun f => do                                                          -- rbit, rev, clz, cls
    let w := 32 <<< f 'z'
    let a ← getX w (f 'n')
    let turned (g : Nat) : Ex Γ w := unbytes w (groups (w / 8) g (bytes a))
    match f 'o' with
    | 0 => setX (f 'd') (unbits w (back w (bits a)))
    | 1 => setX (f 'd') (turned 2)
    | 2 => setX (f 'd') (turned 4)
    | 3 => need (f 'z' = 1); setX (f 'd') (turned 8)
    | 4 => setX (f 'd') (leading a)
    | 5 => -- As many bits after the first as are like it.
      let same := xor' a (sar 1 a)
      setX (f 'd') (sub (leading same) (lit w 1))
    | _ => need false),
  ("1 00 11011 u 10 mmmmm 0 11111 nnnnn ddddd", fun f => do                                                        -- smulh, umulh
    setX (f 'd') (.cut 64 64 (mul (ext (f 'u') 128 (← getX 64 (f 'n'))) (ext (f 'u') 128 (← getX 64 (f 'm')))))),
  ("z 00 11011 ttt mmmmm o aaaaa nnnnn ddddd", fun f => do                                                         -- madd, msub, long ones, and the upper half
    let w := 32 <<< f 'z'
    let sum {w : Nat} (a p : Ex Γ w) : Ex Γ w := if f 'o' = 0 then add a p else sub a p
    match f 't' with
    | 0 => setX (f 'd') (sum (← getX w (f 'a')) (mul (← getX w (f 'n')) (← getX w (f 'm'))))
    | 1 | 5 =>
      need (f 'z' = 1)
      let u := f 't' / 4
      setX (f 'd') (sum (← getX 64 (f 'a')) (mul (ext u 64 (← getX 32 (f 'n'))) (ext u 64 (← getX 32 (f 'm')))))
    | _ => need false)]

def vectors : List (String × (Fields → M Γ Unit)) := [
  ("0 q u 01110 ss 1 mmmmm ooooo 1 nnnnn ddddd", fun f => do                                                       -- three of the same kind
    let s := if f 'o' = 3 then 0 else f 's'
    need (s < 3 ∨ f 'q' = 1)
    need (s < 3 ∨ [1, 3, 5, 6, 7, 16, 17, 23].contains (f 'o'))
    let n := lanes (f 'q') s
    setV (f 'd') n (← lift' (same (f 'u') (f 'o') (f 's') n (← getV s (f 'n')) (← getV s (f 'm')) (← getV s (f 'd'))))),
  ("01 u 11110 11 1 mmmmm ooooo 1 nnnnn ddddd", fun f => do                                                        -- and with one lane
    need ([1, 5, 6, 7, 16, 17].contains (f 'o'))
    setV (f 'd') 1 (← lift' (same (f 'u') (f 'o') 3 1 (← getV 3 (f 'n')) (← getV 3 (f 'm')) (← getV 3 (f 'd'))))),
  ("0 q u 01110 ss 1 mmmmm oooo 00 nnnnn ddddd", fun f => do                                                       -- long, wide and narrow
    let s := f 's'; let q := f 'q'; let u := f 'u'
    need (s < 3)
    let w := 8 <<< (s + 1)
    let long (r : Nat) : M Γ (Ex Γ w) := return ext u w (← getHalf q s r)
    let n := lanes 0 s
    let d ← getV (s + 1) (f 'd')
    match f 'o' with
    | 0 => setV (f 'd') n (add (← long (f 'n')) (← long (f 'm')))
    | 1 => setV (f 'd') n (add (← getV (s + 1) (f 'n')) (← long (f 'm')))
    | 2 => setV (f 'd') n (sub (← long (f 'n')) (← long (f 'm')))
    | 3 => setV (f 'd') n (sub (← getV (s + 1) (f 'n')) (← long (f 'm')))
    | 4 | 6 =>
      let a ← getV (s + 1) (f 'n'); let b ← getV (s + 1) (f 'm')
      let r := if f 'o' = 4 then add a b else sub a b
      let r := if u = 1 then add r (lit w (2 ^ (8 <<< s) / 2)) else r
      setHalf q (f 'd') s (.cut (8 <<< s) _ r)
    | 5 => setV (f 'd') n (add d (differ u (← long (f 'n')) (← long (f 'm'))))
    | 7 => setV (f 'd') n (differ u (← long (f 'n')) (← long (f 'm')))
    | 8 => setV (f 'd') n (add d (mul (← long (f 'n')) (← long (f 'm'))))
    | 10 => setV (f 'd') n (sub d (mul (← long (f 'n')) (← long (f 'm'))))
    | 12 => setV (f 'd') n (mul (← long (f 'n')) (← long (f 'm')))
    | _ => throw "no meaning for this yet"),
  ("0 q u 01110 100 mmmmm 100101 nnnnn ddddd", fun f => do                                                         -- sdot, udot
    let part (r j : Nat) : M Γ (Ex Γ 32) := return ext (f 'u') 32 (.cut (8 * j) 8 (← getV 2 r))
    let mut d ← getV 2 (f 'd')
    for j in List.range 4 do d := add d (mul (← part (f 'n') j) (← part (f 'm') j))
    setV (f 'd') (lanes (f 'q') 2) d),
  ("0 q u 01110 ss 10000 ooooo 10 nnnnn ddddd", fun f => do                                                        -- two registers
    let s := f 's'; let q := f 'q'; let u := f 'u'; let n := lanes q s
    let w := 8 <<< s
    let full := need (s < 3 ∨ q = 1)
    let a ← getV s (f 'n')
    let set (e : Ex Γ w) := setV (f 'd') n e
    match f 'o', u with
    | 0, 0 => need (s < 3); set (.mix 16 ((List.range n).map fun j => let g := 8 >>> s; j / g * g + (g - 1 - j % g)) a a)      -- rev64
    | 0, _ => need (s < 2); set (.mix 16 ((List.range n).map fun j => let g := 4 >>> s; j / g * g + (g - 1 - j % g)) a a)      -- rev32
    | 1, 0 => need (s = 0); set (.mix 16 ((List.range n).map fun j => j / 2 * 2 + (1 - j % 2)) a a)                            -- rev16
    | 2, _ | 6, _ =>                                                                                                          -- addlp, adalp
      need (s < 3)
      let v := 8 <<< (s + 1)
      let one (k : Nat) : Ex Γ v := ext u v (.mix 16 ((List.range (n / 2)).map (2 * · + k)) a a)
      let r := add (one 0) (one 1)
      let d ← getV (s + 1) (f 'd')
      setV (f 'd') (n / 2) (if f 'o' = 6 then add d r else r)
    | 5, 0 => need (s = 0); set ((List.range 8).foldl (fun e j => add e (ux _ (.cut j 1 a))) (lit _ 0))                        -- cnt
    | 5, _ => need (s < 2)                                                                                                    -- not, rbit
              if s = 0 then set (inv a) else
                let a ← getV 0 (f 'n')
                setV (f 'd') (8 <<< q) ((List.range 8).foldl (fun e j => or' e (shl (7 - j) (ux 8 (.cut j 1 a)))) (lit 8 0))
    | 8, 0 => full; set (mask (slt (lit w 0) a))                                                                              -- cmgt, cmge, cmeq, cmle, cmlt with 0
    | 8, _ => full; set (mask (inv (top a)))
    | 9, 0 => full; set (mask (.eq a (lit w 0)))
    | 9, _ => full; set (mask (inv (slt (lit w 0) a)))
    | 10, 0 => full; set (mask (top a))
    | 11, 0 => full; set (.pick (top a) (sub (lit w 0) a) a)                                                                  -- abs, neg
    | 11, _ => full; set (sub (lit w 0) a)
    | 4, _ => need (s < 3)                                                                                                    -- cls, clz
              let c (a : Ex Γ w) : Ex Γ w := (List.range w).foldl (fun e j => .pick (.cut j 1 a) (lit w (w - 1 - j)) e) (lit w w)
              set (if u = 1 then c a else sub (c (xor' a (sar 1 a))) (lit w 1))
    | 18, _ | 20, _ =>                                                                                                        -- xtn, sqxtun, sqxtn, uqxtn
      need (s < 3)
      let a ← getV (s + 1) (f 'n')
      setHalf q (f 'd') s (match f 'o', u with | 18, 0 => .cut 0 _ a | 18, _ => fitSU _ a | _, 0 => fitS _ a | _, _ => fitU _ a)
    | 19, 1 => need (s < 3); setV (f 'd') (lanes 0 s) (shl w (ux (8 <<< (s + 1)) (← getHalf q s (f 'n'))))                      -- shll
    | _, _ => throw "no meaning for this yet"),
  ("0 q u 01110 ss 11000 ooooo 10 nnnnn ddddd", fun f => do                                                        -- all lanes
    let s := f 's'; let u := f 'u'; let n := lanes (f 'q') s
    need (s < 2 ∨ s = 2 ∧ f 'q' = 1)
    let a ← getV s (f 'n')
    let all (g : Ex Γ (8 <<< s) → Ex Γ (8 <<< s) → Ex Γ (8 <<< s)) := (List.range (n - 1)).foldl (fun e j => g e (lane (j + 1) a)) (lane 0 a)
    match f 'o' with
    | 3 => setV (f 'd') 1 (.sum n (ext u (8 <<< (s + 1)) a))
    | 10 => setV (f 'd') 1 (all (if u = 1 then maxU else maxS))
    | 26 => setV (f 'd') 1 (all (if u = 1 then minU else minS))
    | 27 => need (u = 0); setV (f 'd') 1 (.sum n a)
    | _ => throw "no meaning for this yet"),
  ("01 0 11110 11 11000 11011 10 nnnnn ddddd", fun f => do setV (f 'd') 1 (.sum 2 (← getV 3 (f 'n')))),             -- addp d
  ("01 0 11110000 iiiii 0 0000 1 nnnnn ddddd", fun f => do                                                         -- one lane
    let (s, j) ← element (f 'i')
    setV (f 'd') 1 (lane j (← getV s (f 'n')))),
  ("0 q o 01110000 iiiii 0 jjjj 1 nnnnn ddddd", fun f => do                                                        -- dup, ins, umov, smov
    let (s, j) ← element (f 'i')
    let n := lanes (f 'q') s
    let w := 8 <<< s
    if f 'o' = 1 then
      need (f 'q' = 1 ∧ f 'j' % 2 ^ s = 0)
      setV (f 'd') n (.mix n ((List.range n).map fun k => if k = j then n else k) (← getV s (f 'd')) (lane (f 'j' >>> s) (← getV s (f 'n'))))
    else match f 'j' with
      | 0 => need (s < 3 ∨ f 'q' = 1); setV (f 'd') n (lane j (← getV s (f 'n')))
      | 1 => need (s < 3 ∨ f 'q' = 1); setV (f 'd') n (lane 0 (← getX w (f 'n')))
      | 3 => need (f 'q' = 1); setV (f 'd') n (.mix n ((List.range n).map fun k => if k = j then n else k) (← getV s (f 'd')) (← getX w (f 'n')))
      | 5 => need (s < 2 + f 'q'); setX (f 'd') (sx (32 <<< f 'q') (lane j (← getV s (f 'n'))))
      | 7 => need (if f 'q' = 1 then s = 3 else s < 3); setX (f 'd') (ux 64 (lane j (← getV s (f 'n'))))
      | _ => need false),
  ("0 q 101110 000 mmmmm 0 iiii 0 nnnnn ddddd", fun f => do                                                        -- ext
    let n := 8 <<< f 'q'
    need (f 'i' < n)
    setV (f 'd') n (.mix n ((List.range n).map (· + f 'i')) (← getV 0 (f 'n')) (← getV 0 (f 'm')))),
  ("0 q 001110 000 mmmmm 0 ll x 00 nnnnn ddddd", fun f => do                                                       -- tbl, tbx
    let t ← (List.range (f 'l' + 1)).mapM fun j => getV 0 ((f 'n' + j) % 32)
    let d ← getV 0 (f 'd')
    setV (f 'd') (8 <<< f 'q') (look t (← getV 0 (f 'm')) (if f 'x' = 1 then d else lit 8 0))),
  ("0 q 001110 ss 0 mmmmm 0 ooo 10 nnnnn ddddd", fun f => do                                                       -- uzp, trn, zip
    let s := f 's'; let n := lanes (f 'q') s; let k := f 'o' / 4
    need (s < 3 ∨ f 'q' = 1)
    let a ← getV s (f 'n'); let b ← getV s (f 'm')
    let table (g : Nat → Nat) := setV (f 'd') n (.mix n ((List.range n).map g) a b)
    match f 'o' % 4 with
    | 1 => table fun j => 2 * j + k
    | 2 => table fun j => j / 2 * 2 + k + n * (j % 2)
    | 3 => table fun j => k * (n / 2) + j / 2 + n * (j % 2)
    | _ => need false),
  ("0 q u 011110 hhhh bbb ooooo 1 nnnnn ddddd", fun f => do                                                        -- shifts by a number
    let hb := 8 * f 'h' + f 'b'; let q := f 'q'; let u := f 'u'
    need (f 'h' ≠ 0)
    let s := log (f 'h')
    let w := 8 <<< s
    match f 'o' with
    | 16 | 17 | 18 =>                                                                                                         -- shrn, rshrn, and as near as possible
      need (s < 3)
      let a ← getV (s + 1) (f 'n')
      let far := 2 * w - hb
      let a := if f 'o' = 17 then add a (lit _ (2 ^ (far - 1))) else a
      let big : Ex Γ (8 <<< (s + 1)) := if f 'o' = 18 ∧ u = 0 then sar far a else if f 'o' = 16 ∧ u = 1 then sar far a else shr far a
      match f 'o', u with
      | 16, 0 | 17, 0 => setHalf q (f 'd') s (.cut 0 _ big)
      | 16, _ => setHalf q (f 'd') s (fitSU _ big)
      | 18, 0 => setHalf q (f 'd') s (fitS _ big)
      | 18, _ => setHalf q (f 'd') s (fitU _ big)
      | _, _ => throw "no meaning for this yet"
    | 20 => need (s < 3); setV (f 'd') (lanes 0 s) (shl (hb - w) (ext u (8 <<< (s + 1)) (← getHalf q s (f 'n'))))              -- shll
    | o => need (s < 3 ∨ q = 1); setV (f 'd') (lanes q s) (← lift' (shifted u o hb (← getV s (f 'n')) (← getV s (f 'd'))))),
  ("01 u 111110 1 hhh bbb ooooo 1 nnnnn ddddd", fun f => do                                                        -- and with one lane
    setV (f 'd') 1 (← lift' (shifted (f 'u') (f 'o') (64 + 8 * f 'h' + f 'b') (← getV 3 (f 'n')) (← getV 3 (f 'd'))))),
  ("z 00 11110 tt 1 rr ooo 000000 nnnnn ddddd", fun f => do                                                        -- fmov
    match f 'z', f 't', f 'r', f 'o' with
    | 0, 0, 0, 6 => setX (f 'd') (ux 32 (← getV 2 (f 'n')))
    | 0, 0, 0, 7 => setV (f 'd') 1 (← getX 32 (f 'n'))
    | 1, 1, 0, 6 => setX (f 'd') (← getV 3 (f 'n'))
    | 1, 1, 0, 7 => setV (f 'd') 1 (← getX 64 (f 'n'))
    | 1, 2, 1, 6 => setX (f 'd') (lane 1 (← getV 3 (f 'n')))
    | 1, 2, 1, 7 => setV (f 'd') 2 (.mix 1 [0, 1] (← getV 3 (f 'd')) (← getX 64 (f 'n')))
    | _, _, _, _ => throw "no meaning for this yet")]
where
  /-- The size of an element, and its number. -/
  element (i : Nat) : M Γ (Nat × Nat) := do
    for s in List.range 4 do if i >>> s % 2 = 1 then return (s, i >>> (s + 1))
    throw "no such instruction"

/-- A number for each lane, or to change some bits in each. -/
def numbers : List (String × (Fields → M Γ Unit)) := [
  ("0 q u 0111100000 aaa cccc 01 bbbbb ddddd", fun f => do
    let v := 32 * f 'a' + f 'b'; let c := f 'c'; let n := lanes (f 'q') 3
    let four (x : Nat) := x + x <<< 32
    let two (x : Nat) := four (x + x <<< 16)
    let eight (x : Nat) := two (x + x <<< 8)
    let x ← if c < 8 then pure (four (v <<< (8 * (c / 2))))
      else if c < 12 then pure (two (v <<< (8 * (c / 2 - 4))))
      else if c = 12 then pure (four (v <<< 8 + 255))
      else if c = 13 then pure (four (v <<< 16 + 65535))
      else if c = 14 ∧ f 'u' = 0 then pure (eight v)
      else if c = 14 then
        if f 'q' = 0 then return ← setV (f 'd') 1 (lit 64 (byBit v))
        pure (byBit v)
      else throw "no meaning for this yet"
    let x : Ex Γ 64 := lit 64 x
    if c < 12 ∧ c % 2 = 1 then
      let d ← getV 3 (f 'd')
      setV (f 'd') n (if f 'u' = 0 then or' d x else and' d (inv x))
    else setV (f 'd') n (if f 'u' = 1 ∧ c < 14 then inv x else x))]
where byBit (v : Nat) : Nat := (List.range 8).foldl (fun a j => a + (if v >>> j % 2 = 1 then 255 <<< (8 * j) else 0)) 0

def memory : List (String × (Fields → M Γ Unit)) := [
  ("11 111 0 01 10 iiiiiiiiiiii nnnnn ttttt", fun f => hint (f 'n')),                                                -- prfm
  ("11 111 0 00 10 0 iiiiiiiii 00 nnnnn ttttt", fun f => hint (f 'n')),
  ("ss 111 v 01 oo iiiiiiiiiiii nnnnn ttttt", fun f => do                                                          -- ldr, str
    let (s, o) ← kind f
    transfer (f 'v') s o (f 't') (f 'n') (f 'i' <<< s : Nat)),
  ("ss 111 v 00 oo 0 iiiiiiiii mm nnnnn ttttt", fun f => do
    let (s, o) ← kind f
    if f 'm' ≠ 0 ∧ f 'v' = 0 then need (f 't' ≠ f 'n')
    addressed (f 'm') (f 'n') (signed 9 (f 'i')) fun off => transfer (f 'v') s o (f 't') (f 'n') off),
  ("ss 111 v 00 oo 1 mmmmm 011 S 10 nnnnn ttttt", fun f => do                                                      -- [text, i]
    let (s, o) ← kind f
    match (← get).at'.getD (f 'n') .own, (← get).at'.getD (f 'm') .own with
    | .start p, .idx j =>
      need (Γ.mem p = 8 <<< (f 'S' * s))
      let was := (← get).at'
      modify fun t => { t with at' := t.at'.setIfInBounds (f 'n') (.ptr p (j * (1 <<< (f 'S' * s) : Nat))) }
      if f 'v' = 0 ∧ (f 't' = f 'n') then throw "the address is needed again"
      transfer (f 'v') s o (f 't') (f 'n') 0
      modify fun t => { t with at' := t.at'.setIfInBounds (f 'n') (was.getD (f 'n') .own) }
    | _, _ => throw s!"only the start of a piece with i in the brackets"),
  ("oo 101 v 0 mm l iiiiiii TTTTT nnnnn ttttt", fun f => do                                                        -- ldp, stp
    let s ← if f 'v' = 1 then (do need (f 'o' < 3); pure (2 + f 'o')) else (do need (f 'o' = 0 ∨ f 'o' = 2); pure (2 + f 'o' / 2))
    if f 'l' = 1 then need (f 't' ≠ f 'T')
    if f 'm' % 2 = 1 ∧ f 'v' = 0 then need (f 't' ≠ f 'n' ∧ f 'T' ≠ f 'n')
    let off := signed 7 (f 'i') * (1 <<< s : Nat)
    addressed (if f 'm' = 2 then 0 else f 'm') (f 'n') off fun off => do
      if f 'l' = 1 then
        if f 'v' = 0 ∧ f 't' = f 'n' then throw "the address is needed again"
      transfer (f 'v') s (f 'l') (f 't') (f 'n') off
      transfer (f 'v') s (f 'l') (f 'T') (f 'n') (off + (1 <<< s : Nat))),
  ("0 q 001100 p l 0 mmmmm oooo ss nnnnn ttttt", fun f => do                                                       -- ld1 to ld4, st1 to st4
    need (if f 'p' = 0 then f 'm' = 0 else f 'm' = 31)
    let (regs, s) ← match f 'o' with
      | 7 => pure (1, 1) | 10 => pure (2, 1) | 6 => pure (3, 1) | 2 => pure (4, 1)
      | 8 => pure (2, 2) | 4 => pure (3, 3) | 0 => pure (4, 4)
      | _ => throw "no such instruction"
    together (f 'l') (f 'q') (f 's') regs s (f 't') (f 'n')
    if f 'p' = 1 then move (f 'n') (f 'n') (regs * (8 <<< f 'q') : Nat)),
  ("0 q 001101 p 1 0 mmmmm 110 0 ss nnnnn ttttt", fun f => do                                                      -- ld1r
    need (if f 'p' = 0 then f 'm' = 0 else f 'm' = 31)
    let b ← loads (f 'n') 0 (1 <<< f 's')
    setV (f 't') (lanes (f 'q') (f 's')) (lane 0 (unbytes (8 <<< f 's') b))
    if f 'p' = 1 then move (f 'n') (f 'n') (1 <<< f 's' : Nat))]
where
  hint (n : Nat) : M Γ Unit := do if ← moves n then return else throw s!"x{n} holds no address"
  /-- The logarithm of the bytes, and what to do with them. -/
  kind (f : Fields) : M Γ (Nat × Nat) := do
    if f 'v' = 1 then
      let s := f 's' + 4 * (f 'o' / 2)
      need (s ≤ 4)
      return (s, f 'o' % 2)
    need (f 's' < 3 ∨ f 'o' < 2)
    return (f 's', f 'o')

/-- One instruction. -/
def one (w : Nat) : M Γ Unit := do
  for (p, g) in numbers ++ general ++ memory ++ vectors do
    if let some f := fits p.toList w then return ← g f
  throw "no meaning for this yet"

/-! ## Jumps -/

/-- Under which condition it jumps, and how far, in words. -/
def jumps (w : Nat) : Option (M Γ (Ex Γ 1) × Int) :=
  if let some f := fits "01010100 iiiiiiiiiiiiiiiiiii 0 cccc".toList w then some (cond (f 'c'), signed 19 (f 'i'))
  else if let some f := fits "z 011010 o iiiiiiiiiiiiiiiiiii ttttt".toList w then
    some (do
      let w := 32 <<< f 'z'
      let zero : Ex Γ 1 := .eq (← getX w (f 't')) (lit w 0)
      return if f 'o' = 0 then zero else inv zero, signed 19 (f 'i'))
  else if let some f := fits "h 011011 o bbbbb iiiiiiiiiiiiii ttttt".toList w then
    some (do
      let b : Ex Γ 1 := .cut (32 * f 'h' + f 'b') 1 (← getX 64 (f 't'))
      return if f 'o' = 0 then inv b else b, signed 14 (f 'i'))
  else none

end Blocks.Arm
