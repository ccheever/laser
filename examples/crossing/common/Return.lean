-- @ref LLP 0049.017.014#library-trial
-- A local reaching-definition check. The cut assumes a normal successful
-- return with its ABI, a valid stack and the stated FP to SP distance.
namespace Return

inductive Convention
  | reg (src : Nat)
  | out32 (arg status distance : Nat)
  deriving DecidableEq, Repr

inductive Demand
  | low31 (dst : Nat)
  | test31
  | compare (rhs : Nat)
  deriving DecidableEq, Repr

structure Site where
  pc : Nat
  target : Nat
  before : Nat
  call : Nat
  body : List Nat

def branch (pc w : Nat) : Int :=
  let n := (w % 0x4000000 : Nat)
  (pc : Int) + 4 * ((n : Int) - if n ≥ 0x2000000 then 0x4000000 else 0)

-- Only this call's result can introduce a true fact.
-- No register is inherited from any prior invocation.
structure Flow where
  reg : Fin 31 → Bool
  unchanged : Nat → Bool := fun _ => true
  slot : Option Nat := none
  status : Option Nat := none

def Flow.holds (f : Flow) (r : Nat) : Bool :=
  if h : r < 31 then f.reg ⟨r,h⟩ else false

def Flow.write (f : Flow) (r : Nat) (v : Bool) : Flow :=
  { f with
    reg := fun i => if i.val == r then v else f.reg i
    unchanged := fun i => i != r && f.unchanged i }

def enter (s : Site) (c : Convention) : Option Flow := do
  guard (s.pc % 4 == 0 && s.call / 0x4000000 == 0x25 &&
         branch s.pc s.call == (s.target : Int))
  match c with
  | .reg r =>
    guard (r < 31)
    return { reg := fun i => i.val == r }
  | .out32 arg status distance =>
    -- sub xArg, x29, #imm (no shift)
    guard (arg < 31 && status < 29 && s.before &&& 0xffc003ff == 0xd10003a0 + arg)
    let d := s.before / 1024 % 4096
    guard (4 ≤ d && d ≤ distance && d % 4 == 0)
    return { reg := fun _ => false, slot := some (distance-d), status := some status }

def base (w : Nat) := w / 32 % 32
def dst (w : Nat) := w % 32
def src (w : Nat) := w / 65536 % 32

-- SP-relative byte address. Unscaled FP accesses use signed imm9.
def localAddr (distance w : Nat) : Option Nat := do
  if w &&& 0xffc003e0 == 0xb90003e0 then
    return (w / 1024 % 4096)*4
  guard (w &&& 0xffe00fe0 == 0xb80003a0 || w &&& 0xffe00fe0 == 0xb84003a0)
  let imm := w / 4096 % 512
  guard (imm ≥ 256 && 512 ≤ distance + imm)
  return distance + imm - 512

def step (c : Convention) (f : Flow) (w : Nat) (left : Nat) : Option Flow := do
  -- MOVI .16b has no GPR effect.
  if w &&& 0xfff8fc00 == 0x4f00e400 then return f
  -- MOV Xd, Xm. Never treat overwriting the frame pointer as inert.
  if w &&& 0xffe0ffe0 == 0xaa0003e0 then
    guard (dst w != 29 && f.status != some (dst w))
    -- Register 31 in this class is XZR. Writes vanish and reads yield zero.
    if dst w == 31 then return f
    return f.write (dst w) (f.holds (src w))
  let .out32 _ _ distance := c | none
  if w / 0x1000000 == 0x35 then
    -- CBNZ Wstatus. Only follow the zero fallthrough. A failure may
    -- not branch into the rest of this window.
    let off := w / 32 % 0x80000
    guard (f.status == some (dst w) && off < 0x40000 && left < off)
    return { f with status := none }
  let slot ← f.slot
  let addr ← localAddr distance w
  if w &&& 0xffe00fe0 == 0xb84003a0 then
    -- LDUR Wd. Require an established success and this invocation's slot.
    guard (f.status.isNone && addr == slot && dst w != 29 && dst w != 31)
    return f.write (dst w) true
  -- STR / STUR Wd. Even a partial clobber invalidates the slot.
  guard (addr + 4 ≤ slot || slot + 4 ≤ addr)
  return f

def reads (f : Flow) (d : Demand) (w : Nat) : Bool :=
  f.status.isNone && match d with
    | .low31 r => r < 31 && dst w == r && f.holds (base w) &&
        (w &&& 0xfffffc00 == 0x12007800 || w &&& 0xfffffc00 == 0x92407800)
    | .test31 => w &&& 0xfff80000 == 0x36f80000 && f.holds (dst w)
    | .compare r => r < 31 && w &&& 0xffe0fc1f == 0xeb00001f &&
        src w == r && f.unchanged r && !(f.holds r) && f.holds (base w)

def reaches (c : Convention) (d : Demand) (f : Flow) : List Nat → Bool
  | [] => false
  | [w] => reads f d w
  | w :: tail => match step c f w tail.length with
    | none => false
    | some g => reaches c d g tail

def check (c : Convention) (d : Demand) (s : Site) : Bool :=
  s.before < 2^32 && s.body.all (· < 2^32) &&
  match enter s c with
  | none => false
  | some f => reaches c d f s.body

-- The discarded write cannot create a fact. SP is a distinct operand
-- class, accepted only by address decoding.
example : check (.reg 0) (.low31 21)
    ⟨4,12,0,0x94000002,[0xaa0003ff,0x12007bf5]⟩ = false := by decide +kernel

example : check (.reg 0) (.low31 21)
    ⟨4,12,0,0x94000002,[0xaa1f03e0,0x12007815]⟩ = false := by decide +kernel

example : check (.reg 0) .test31
    ⟨4,12,0,0x94000002,[0x36ffe0bf]⟩ = false := by decide +kernel

example : check (.reg 0) (.compare 22)
    ⟨4,12,0,0x94000002,[0xaa0003f6,0xeb1602df]⟩ = false := by decide +kernel

end Return
