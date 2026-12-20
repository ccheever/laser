-- @ref LLP 0049.017.014#through-the-next-branch
import Return

-- Local graph semantics up to a requested byte read or a named exit.
-- PC is an image byte address. Data arithmetic wraps at register width.
namespace Route
open Return

abbrev Word := BitVec 64
abbrev Regs := Nat → Word
abbrev Code := List (Nat × Nat)

-- @ref LLP 0049.017.014#executing-the-provider
-- Pure instructions have no policy hooks. A new register transform
-- need not add cases to the memory and observation proofs.
inductive RegisterOp where
  | signedByte (d a : Nat)
  | orW (d a b : Nat)
  | selectW (d a b : Nat) (less : Bool)
  deriving DecidableEq

inductive Op where
  | plugin (encoding : Nat)
  | registers (op : RegisterOp)
  | loadByte (d a i : Nat)
  | add (d a b : Nat)
  | sub (d a b : Nat)
  | copy (d a : Nat)
  | call (target : Int)
  | cmp (a b : Nat)
  | ne (target : Int)
  | hs (target : Int)
  | byte (a b : Nat)
  | cmpW (a b : Nat)
  | hi (target : Int)
  | ls (target : Int)
  | copyW (d a : Nat)
  | subW (d a b : Nat)
  | addIndex (d a b : Nat)
  | addImm (d a imm : Nat)
  | imm (d value : Nat)
  | insertHalf (d value shift : Nat)
  | ret (a : Nat)
  | jump (target : Int)
  | eq (target : Int)
  | testMask (a value : Nat)
  | andMask (d a value : Nat)
  | orMask (d a value : Nat)
  | lo (target : Int)
  | lt (target : Int)
  | selectLoW (d a b : Nat)
  | selectHiW (d a b : Nat)
  | subtractW (d a b : Nat)
  | subFlag (d a imm : Nat)
  | subFlagW (d a imm : Nat)
  | plusW (d a b : Nat)
  | cmpImm (a imm : Nat)
  | cmpImmW (a imm : Nat)
  | branchZero (a : Nat) (wide nonzero : Bool) (target : Int)
  | loadOffset (d a delta post : Nat)
  | shiftAdd (d a b shift : Nat)
  | leftW (d a amount : Nat)
  | rightW (d a amount : Nat)
  | subImm (d a imm : Nat)
  | loadX32 (d a i : Nat)
  | load32 (d a i : Nat)
  | storeOffset (d a delta : Nat)
  | branchBit (a bit : Nat) (nonzero : Bool) (target : Int)
  | store32 (d a i : Nat)
  | add32 (d a imm : Nat)
  | loadPairW (d e a k : Nat)
  | loadPairX (d e a k : Nat)
  | pairD (d e a delta : Nat) (pop : Bool)
  | storePair (d e a k : Nat) (wide : Bool)
  | slot (d a k : Nat) (read : Bool)
  deriving DecidableEq

def condTarget (pc w : Nat) : Int :=
  let off := (w / 32 % 0x80000 : Nat)
  (pc : Int) + 4 * ((off : Int) - if off ≥ 0x40000 then 0x80000 else 0)

def decode (pc w : Nat) : Option Op := do
  guard (w < 2^32 && pc % 4 == 0)
  if w / 0x4000000 == 0x25 then return .call (branch pc w)
  if w &&& 0xff00001f == 0x54000001 then return .ne (condTarget pc w)
  if w &&& 0xff00001f == 0x54000002 then return .hs (condTarget pc w)
  guard (src w != 31)
  if w &&& 0xffe0ffe0 == 0xaa0003e0 && dst w != 31 then return .copy (dst w) (src w)
  guard (base w != 31)
  if w &&& 0xffe0fc1f == 0xeb00001f then return .cmp (base w) (src w)
  if w &&& 0xffe0fc00 == 0x38e06800 then return .byte (base w) (src w)
  guard (dst w != 31)
  if w &&& 0xffe0fc00 == 0x8b000000 then return .add (dst w) (base w) (src w)
  if w &&& 0xffe0fc00 == 0xcb000000 then return .sub (dst w) (base w) (src w)
  none

structure Convention where
  target : Nat
  ptr : Nat
  len : Nat
  result : Nat
  preserved : Nat → Bool

structure State where
  r : Regs
  flags : Option (Word × Word) := none
  zero : Option Bool := none
  wordFlags : Bool := false
  input : Option (Word × Word) := none

def State.set (s : State) (d : Nat) (v : Word) : State :=
  {s with r := fun i => if i == d then v else s.r i}

-- Arbitrary values at every register outside the explicit contract.
def resume (c : Convention) (s : State) (ret : Word) (other : Regs) : State :=
  {r := fun i => if i == c.result then ret else if c.preserved i then s.r i else other i
   input := some (s.r c.ptr,s.r c.len)}

inductive Action where
  | exit (pc : Nat)
  | read (pc : Nat) (address : Word)
  deriving DecidableEq

abbrev Answer := Option ((Word × Word) × Action)

def stop (s : State) (action : Action) : Answer :=
  s.input.map (fun actual => (actual,action))

-- @ref LLP 0049.017.014#frozen-counter-trial
-- The same graph interpreter drives the single-call VM observations
-- and graphs with multiple private calls and an explicit return.
def low (w : Word) : Word := (w.setWidth 32).setWidth 64

def readW (s : State) (i : Nat) : Word := if i == 31 then 0 else low (s.r i)

def signedByte (v : Word) : Word := ((v.setWidth 8).signExtend 32).setWidth 64

-- LT compares the original signed operands at the width of the flag
-- producer. TST exposes only Z, so a subsequent LT must refuse.
def byZero {α : Type} (s : State) (choose : Bool → Option α) : Option α :=
  match s.zero,s.flags with
  | some z,_ => choose z
  | none,some (a,b) => if a = b then choose true else choose false
  | _,_ => none

def condition (s : State) (less : Bool) : Option Bool :=
  if less then
    match s.flags with
    | none => none
    | some (a,b) => some (if s.wordFlags then (a.setWidth 32).slt (b.setWidth 32) else a.slt b)
  else
    byZero s (fun z => some (!z))

def RegisterOp.eval (s : State) : RegisterOp → Option State
  | .signedByte d a => some (s.set d (Route.signedByte (readW s a)))
  | .orW d a b => some (s.set d (readW s a ||| readW s b))
  | .selectW d a b lt => do
    let pick ← condition s lt
    return s.set d (if pick then readW s a else readW s b)

-- Contiguous, non-wrapping, full-element logical immediates only.
-- No replication. W operations use a 32-bit element, X use 64.
def maskValue (width w : Nat) : Option Nat := do
  let count := (w / 1024 % 64) + 1
  let start := (width - (w / 65536 % width)) % width
  guard (count < width && start + count ≤ width)
  return (2^count-1)*2^start

def extended (pc w : Nat) : Option Op := do
  if let some op := decode pc w then return op
  guard (w < 2^32 && pc % 4 == 0)
  -- @ref LLP 0049.017.014#carrying-a-vector-result
  -- Register 31 denotes SP in these address forms and XZR for
  -- stored values. X/W pairs below use nonnegative offsets and no writeback.
  let other := w / 1024 % 32
  let pairOff := w / 32768 % 64
  -- @ref LLP 0049.017.014#grouped-updates — pre-indexed STP D and post-indexed LDP D.
  -- Sign extend the scaled imm7 into the wrapping address domain.
  let delta := pairOff*8 + if w.testBit 21 then 2^64-512 else 0
  if w &&& 0xffc00000 == 0x6d800000 then
    return .pairD (dst w) other (base w) delta false
  if w &&& 0xffc00000 == 0x6cc00000 && dst w != other then
    return .pairD (dst w) other (base w) delta true
  if w &&& 0xffe00000 == 0xa9400000 && dst w != 31 && other != 31 && dst w != other then
    return .loadPairX (dst w) other (base w) (pairOff*8)
  if w &&& 0xffe00000 == 0x29400000 && dst w != 31 && other != 31 && dst w != other then
    return .loadPairW (dst w) other (base w) (pairOff*4)
  if w &&& 0xffe00000 == 0x29000000 then
    return .storePair (dst w) other (base w) (pairOff*4) false
  if w &&& 0xffe00000 == 0xa9000000 then
    return .storePair (dst w) other (base w) (pairOff*8) true
  -- @ref LLP 0049.017.014#replaying-effects — W stores, register bit
  -- tests and MOVI (the modeled D half of a replicated byte).
  if w &&& 0xffc00000 == 0xb9000000 then
    return .storeOffset (dst w) (base w) (w / 1024 % 4096 * 4)
  if w &&& 0xffe00c00 == 0xb8000000 then
    let bytes := w / 4096 % 256 + if w.testBit 20 then 2^64-256 else 0
    return .storeOffset (dst w) (base w) bytes
  if w &&& 0x7e000000 == 0x36000000 && dst w != 31 then
    let off := w / 32 % 16384
    let target := (pc : Int) + 4 * ((off : Int) - if off ≥ 8192 then 16384 else 0)
    let bit := w / 524288 % 32 + if w.testBit 31 then 32 else 0
    return .branchBit (dst w) bit (w.testBit 24) target
  if w &&& 0xfff8fc00 == 0x4f00e400 then
    let byte := w / 32 % 32 + (w / 65536 % 8)*32
    return .imm (32+dst w) (byte*0x0101010101010101)
  if w &&& 0xffc00000 == 0xf9000000 then
    return .slot (dst w) (base w) (w / 1024 % 4096 * 8) false
  if w &&& 0xffc00000 == 0xf9400000 && dst w != 31 then
    return .slot (dst w) (base w) (w / 1024 % 4096 * 8) true
  if w &&& 0xffc00000 == 0xd1000000 then return .subImm (dst w) (base w) (w / 1024 % 4096)
  if w &&& 0xffc00000 == 0x91000000 then
    return .addImm (dst w) (base w) (w / 1024 % 4096)
  if w &&& 0x7e000000 == 0x34000000 && dst w != 31 then
    return .branchZero (dst w) (w.testBit 31) (w.testBit 24) (condTarget pc w)
  if w &&& 0xffc0001f == 0xf100001f && base w != 31 then
    return .cmpImm (base w) (w / 1024 % 4096)
  if w &&& 0xffc0001f == 0x7100001f && base w != 31 then
    return .cmpImmW (base w) (w / 1024 % 4096)
  if w &&& 0xff00001f == 0x54000000 then return .eq (condTarget pc w)
  if w &&& 0xffc0001f == 0x7200001f && base w != 31 then
    return .testMask (base w) (← maskValue 32 w)
  if w &&& 0xffc00000 == 0x92400000 && base w != 31 && dst w != 31 then
    return .andMask (dst w) (base w) (← maskValue 64 w)
  if w &&& 0xffc003e0 == 0xb24003e0 && dst w != 31 then
    -- ORR Xd, XZR, #mask. This form also admits an unrotated run.
    return .imm (dst w) (← maskValue 64 w)
  if w &&& 0xffc00000 == 0xb2400000 && base w != 31 && dst w != 31 then
    return .orMask (dst w) (base w) (← maskValue 64 w)
  if w / 0x4000000 == 0x05 then return .jump (branch pc w)
  if w &&& 0xff00001f == 0x54000003 then return .lo (condTarget pc w)
  if w &&& 0xff00001f == 0x54000009 then return .ls (condTarget pc w)
  if w &&& 0xff00001f == 0x54000008 then return .hi (condTarget pc w)
  if w &&& 0xfffffc1f == 0xd65f0000 && base w != 31 then return .ret (base w)
  if w &&& 0xffe0fc1f == 0x6b00001f && base w != 31 && src w != 31 then
    return .cmpW (base w) (src w)
  guard (dst w != 31)
  if w &&& 0xffe0fc00 == 0x1a808000 then return .selectHiW (dst w) (base w) (src w)
  if w &&& 0xffe0fc00 == 0x1a803000 then return .selectLoW (dst w) (base w) (src w)
  if w &&& 0xffe0ffe0 == 0x2a0003e0 && src w != 31 then return .copyW (dst w) (src w)
  -- @ref LLP 0049.017.014#executing-the-provider — scalar ALU and
  -- LDRB Wd,[Xn,Xm] with a full register index and no writeback.
  if w &&& 0xffe0fc00 == 0x38606800 && src w != 31 then
    return .loadByte (dst w) (base w) (src w)
  if w &&& 0xfffffc00 == 0x13001c00 then
    return .registers (.signedByte (dst w) (base w))
  if w &&& 0xffe0fc00 == 0x2a000000 then
    return .registers (.orW (dst w) (base w) (src w))
  if w &&& 0xffe0fc00 == 0x1a80b000 || w &&& 0xffe0fc00 == 0x1a801000 then
    return .registers (.selectW (dst w) (base w) (src w) (w.testBit 15))
  if w &&& 0xffe00000 == 0x52a00000 then
    return .imm (dst w) (w / 32 % 65536 * 65536)
  if w &&& 0xffc00000 == 0x12000000 && base w != 31 then
    return .andMask (dst w) (base w) (← maskValue 32 w)
  if w &&& 0xffe00000 == 0x12800000 then
    return .imm (dst w) (0xffffffff - (w / 32 % 65536))
  if w &&& 0xff800000 == 0xf2800000 then
    return .insertHalf (dst w) (w / 32 % 65536) (16*(w / 2097152 % 4))
  if w &&& 0xff800000 == 0xd2800000 then
    return .imm (dst w) (w / 32 % 65536 * 2^(16*(w / 2097152 % 4)))
  if w &&& 0xffe00000 == 0x52800000 then
    return .imm (dst w) (w / 32 % 65536)
  guard (base w != 31)
  if w &&& 0xffc00000 == 0xb9400000 then
    return .loadOffset (dst w) (base w) (w / 1024 % 4096 * 4) 0
  if w &&& 0xfff00c00 == 0xb8400400 && dst w != base w then
    return .loadOffset (dst w) (base w) 0 (w / 4096 % 256)
  if w &&& 0xffc00000 == 0xf1000000 then return .subFlag (dst w) (base w) (w / 1024 % 4096)
  -- LDUR W uses a signed *byte* offset, without writeback.
  if w &&& 0xffe00c00 == 0xb8400000 then
    let bytes := w / 4096 % 256 + if w.testBit 20 then 2^64-256 else 0
    return .loadOffset (dst w) (base w) bytes 0
  if w &&& 0xffc00000 == 0x71000000 then return .subFlagW (dst w) (base w) (w / 1024 % 4096)
  if w &&& 0xffe08000 == 0x53000000 then
    let r := w / 65536 % 32
    let s := w / 1024 % 32
    if s == 31 then return .rightW (dst w) (base w) r
    if s + 1 == r then return .leftW (dst w) (base w) (32-r)
  if w &&& 0xffc00000 == 0x11000000 then return .add32 (dst w) (base w) (w / 1024 % 4096)
  guard (src w != 31)
  if w &&& 0xffe0fc00 == 0x0b000000 then return .plusW (dst w) (base w) (src w)
  if w &&& 0xffe0fc00 == 0x6b000000 then return .subtractW (dst w) (base w) (src w)
  if w &&& 0xffe00000 == 0x8b000000 then
    return .shiftAdd (dst w) (base w) (src w) (w / 1024 % 64)
  if w &&& 0xffe0fc00 == 0xb8607800 then return .loadX32 (dst w) (base w) (src w)
  if w &&& 0xffe0fc00 == 0xb8605800 then return .load32 (dst w) (base w) (src w)
  if w &&& 0xffe0fc00 == 0xb8205800 then return .store32 (dst w) (base w) (src w)
  if w &&& 0xffe0fc00 == 0x4b000000 then return .subW (dst w) (base w) (src w)
  if w &&& 0xffe0fc00 == 0x8b204800 then return .addIndex (dst w) (base w) (src w)
  none

structure Policy (σ α : Type) where
  fetch : Nat → Nat → Option Op
  -- @ref LLP 0049.017.014#chunk-contracts — one fallthrough operation.
  -- Decoding must opt in. The graph still owns control and fuel.
  step : Nat → State → σ → Option (State × σ) := fun _ _ _ => none
  call : Int → Word → State → σ → Option (State × σ)
  obs : State → σ → Action → Option α := fun _ _ _ => none
  done : State → σ → Word → Option α := fun _ _ _ => none
  exits : List Nat := []
  canStop : σ → Bool := fun _ => true
  load8 : Word → σ → Option (UInt8 × σ) := fun _ _ => none
  load : Word → σ → Option (Word × σ) := fun _ _ => none
  store : Word → Word → σ → Option σ := fun _ _ _ => none
  load64 : Word → σ → Option (Word × σ) := fun _ _ => none
  store64 : Word → Word → σ → Option σ := fun _ _ _ => none

def execute {σ α : Type} (code : Code) (p : Policy σ α) :
    Nat → Int → State → σ → Option α
  | 0, _, _, _ => none
  | n+1, pc, s, log =>
    if pc < 0 then none else
    if p.exits.contains pc.toNat && p.canStop log then p.obs s log (.exit pc.toNat) else
    match (code.lookup pc.toNat).bind (p.fetch pc.toNat) with
    | none => none
    | some op =>
      let next := fun addr t => execute code p n addr t log
      match op with
      | .plugin w =>
        (p.step w s log).bind fun u => execute code p n (pc+4) u.1 u.2
      | .registers inst =>
        match inst.eval s with
        | none => none
        | some t => next (pc+4) t
      | .loadByte d a i =>
        match p.load8 (s.r a + s.r i) log with
        | none => none
        | some (b,u) => execute code p n (pc+4) (s.set d (BitVec.ofNat 64 b.toNat)) u
      | .pairD d e a delta pop => do
        -- Slots 32..63 are the D registers, the low halves of Q.
        let ptr := s.r a
        let nextPtr := ptr + BitVec.ofNat 64 delta
        if pop then
          let (x,u) ← p.load64 ptr log
          let (y,v) ← p.load64 (ptr+8) u
          execute code p n (pc+4) (((s.set (32+d) x).set (32+e) y).set a nextPtr) v
        else
          let u ← p.store64 nextPtr (s.r (32+d)) log
          let v ← p.store64 (nextPtr+8) (s.r (32+e)) u
          execute code p n (pc+4) (s.set a nextPtr) v
      | .loadPairX d e a k => do
        let addr := s.r a + BitVec.ofNat 64 k
        let (x,u) ← p.load64 addr log
        let (y,v) ← p.load64 (addr+8) u
        execute code p n (pc+4) ((s.set d x).set e y) v
      | .loadPairW d e a k => do
        let addr := s.r a + BitVec.ofNat 64 k
        let (x,u) ← p.load addr log
        let (y,v) ← p.load (addr+4) u
        execute code p n (pc+4) ((s.set d (low x)).set e (low y)) v
      | .storePair d e a k wide => do
        let value := fun i => if i == 31 then 0 else if wide then s.r i else low (s.r i)
        let store := if wide then p.store64 else p.store
        let addr := s.r a + BitVec.ofNat 64 k
        let u ← store addr (value d) log
        let v ← store (addr + if wide then 8 else 4) (value e) u
        execute code p n (pc+4) s v
      | .slot d a k read => do
        let addr := s.r a + BitVec.ofNat 64 k
        if read then
          let (x,u) ← p.load64 addr log
          execute code p n (pc+4) (s.set d x) u
        else
          let u ← p.store64 addr (if d == 31 then 0 else s.r d) log
          execute code p n (pc+4) s u
      | .add d a b => next (pc+4) (s.set d (s.r a + s.r b))
      | .sub d a b => next (pc+4) (s.set d (s.r a - s.r b))
      | .copy d a => next (pc+4) (s.set d (s.r a))
      | .call dest =>
        (p.call dest (BitVec.ofNat 64 (pc+4).toNat) s log).bind fun reply =>
          execute code p n (pc+4) reply.1 reply.2
      | .cmp a b => next (pc+4) {s with wordFlags := false, zero := none, flags := some (s.r a,s.r b)}
      | .cmpW a b => next (pc+4) {s with wordFlags := true, zero := none, flags := some (low (s.r a), low (s.r b))}
      | .andMask d a value =>
        next (pc+4) (s.set d (s.r a &&& BitVec.ofNat 64 value))
      | .orMask d a value =>
        next (pc+4) (s.set d (s.r a ||| BitVec.ofNat 64 value))
      | .testMask a value =>
        -- Expose Z only. No stale comparison may supply the carry.
        next (pc+4) {s with wordFlags := false, flags := none, zero := some ((s.r a &&& BitVec.ofNat 64 value) == 0)}
      | .eq dest => byZero s fun z => if z then next dest s else next (pc+4) s
      | .ne dest => byZero s fun z => if z then next (pc+4) s else next dest s
      | .hs dest =>
        match s.flags with
        | some (a,b) => if a < b then next (pc+4) s else next dest s
        | none => none
      -- @ref LLP 0049.017.014#chunk-contracts — signed branch.
      -- Only policies opting in decode LT. Reject missing flag pairs.
      | .lt dest =>
        match s.flags with
        | none => none
        | some (a,b) =>
          let test := if s.wordFlags then (a.setWidth 32).slt (b.setWidth 32) else a.slt b
          if test then next dest s else next (pc+4) s
      | .lo dest =>
        match s.flags with
        | some (a,b) => if a < b then next dest s else next (pc+4) s
        | none => none
      | .cmpImm a k => next (pc+4) {s with wordFlags := false, zero := none, flags := some (s.r a,BitVec.ofNat 64 k)}
      | .cmpImmW a k =>
        next (pc+4) {s with wordFlags := true, zero := none, flags := some (low (s.r a),BitVec.ofNat 64 k)}
      | .branchZero a wide nonzero target =>
        let w := if wide then s.r a else low (s.r a)
        if (w == 0) != nonzero then next target s else next (pc+4) s
      | .subtractW d a b =>
        let t := s.set d (low (s.r a - s.r b))
        next (pc+4) {t with wordFlags := true, zero := none, flags := some (low (s.r a),low (s.r b))}
      | .plusW d a b => next (pc+4) (s.set d (low (s.r a + s.r b)))
      | .subFlagW d a k =>
        let t := s.set d (low (s.r a - BitVec.ofNat 64 k))
        next (pc+4) {t with wordFlags := true, zero := none, flags := some (low (s.r a),BitVec.ofNat 64 k)}
      | .subFlag d a k =>
        let t := s.set d (s.r a - BitVec.ofNat 64 k)
        next (pc+4) {t with wordFlags := false, zero := none, flags := some (s.r a,BitVec.ofNat 64 k)}
      | .subImm d a k => next (pc+4) (s.set d (s.r a - BitVec.ofNat 64 k))
      | .shiftAdd d a b k => next (pc+4) (s.set d (s.r a + s.r b * BitVec.ofNat 64 (2^k)))
      | .leftW d a k => next (pc+4) (s.set d (low (s.r a * BitVec.ofNat 64 (2^k))))
      | .rightW d a k => next (pc+4) (s.set d (low (s.r a) >>> k))
      | .loadOffset d a k post =>
        match p.load (s.r a + BitVec.ofNat 64 k) log with
        | none => none
        | some (w,u) =>
          let t := s.set d (low w)
          let t := if post == 0 then t else t.set a (s.r a + BitVec.ofNat 64 post)
          execute code p n (pc+4) t u
      | .selectHiW d i j =>
        match s.flags with
        | some (a,b) =>
          let read := fun k => if k == 31 then 0 else low (s.r k)
          next (pc+4) (s.set d (if b < a then read i else read j))
        | none => none
      | .selectLoW d i j =>
        match s.flags with
        | some (a,b) =>
          let read := fun k => if k == 31 then 0 else low (s.r k)
          next (pc+4) (s.set d (if a < b then read i else read j))
        | none => none
      | .ls dest =>
        match s.flags with
        | some (a,b) => if b < a then next (pc+4) s else next dest s
        | none => none
      | .hi dest =>
        match s.flags with
        | some (a,b) => if b < a then next dest s else next (pc+4) s
        | none => none
      | .byte a b => p.obs s log (.read pc.toNat (s.r a + s.r b))
      | .copyW d a => next (pc+4) (s.set d (low (s.r a)))
      | .subW d a b => next (pc+4) (s.set d (low (s.r a - s.r b)))
      | .addIndex d a b => next (pc+4) (s.set d (s.r a + low (s.r b) * 4))
      | .addImm d a k => next (pc+4) (s.set d (s.r a + BitVec.ofNat 64 k))
      | .insertHalf d k offset =>
        let mask : Word := 0xffff <<< offset
        next (pc+4) (s.set d ((s.r d &&& ~~~mask) ||| (BitVec.ofNat 64 k <<< offset)))
      | .imm d k => next (pc+4) (s.set d (BitVec.ofNat 64 k))
      | .ret a => p.done s log (s.r a)
      | .jump dest => next dest s
      | .add32 d a k => next (pc+4) (s.set d (low (s.r a + BitVec.ofNat 64 k)))
      | .loadX32 d a i =>
        match p.load (s.r a + s.r i * 4) log with
        | none => none
        | some (w,u) => execute code p n (pc+4) (s.set d (low w)) u
      | .load32 d a i =>
        match p.load (s.r a + low (s.r i) * 4) log with
        | none => none
        | some (w,u) => execute code p n (pc+4) (s.set d (low w)) u
      | .branchBit a bit nonzero target =>
        if (s.r a).toNat.testBit bit == nonzero then next target s else next (pc+4) s
      | .storeOffset d a k =>
        let value := if d == 31 then 0 else low (s.r d)
        match p.store (s.r a + BitVec.ofNat 64 k) value log with
        | none => none
        | some u => execute code p n (pc+4) s u
      | .store32 d a i =>
        match p.store (s.r a + low (s.r i) * 4) (low (s.r d)) log with
        | none => none
        | some u => execute code p n (pc+4) s u

def run (code : Code) (exits : List Nat) (c : Convention) (ret : Word) (other : Regs)
    (fuel : Nat) (pc : Int) (s : State) : Answer :=
  let p : Policy Unit ((Word × Word) × Action) := {
    fetch := decode
    exits := exits
    obs := fun t _ => stop t
    call := fun dest _ t _ =>
      if dest == (c.target : Int) && t.input.isNone then some (resume c t ret other,())
      else none }
  execute code p fuel pc s ()

-- A client can choose any three destinations and register projection.
-- The cut law is deliberately separate from the instruction interpreter.
def choice (base total cursor result : Word) (full load bad : Nat) : Answer :=
  let p := base + cursor
  let n := total - cursor
  if result = n then some ((p,n), .exit full) else
  if result < n then some ((p,n), .read load (p+result)) else
  some ((p,n), .exit bad)

-- Reuse the cut law without unfolding any provider. A short read lands
-- exactly inside the original byte interval, without modular wraparound.
theorem inside {base total cursor result : Word} {full load bad : Nat} {obs : Answer}
    (law : obs = choice base total cursor result full load bad)
    (valid : cursor ≤ total) (fit : base.toNat + total.toNat ≤ 2^64)
    {args : Word × Word} {pc : Nat} {addr : Word}
    (read : obs = some (args,.read pc addr)) :
    pc = load ∧ addr.toNat = base.toNat + cursor.toNat + result.toNat ∧
    base.toNat ≤ addr.toNat ∧ addr.toNat < base.toNat + total.toNat := by
  rw [law] at read
  unfold choice at read
  dsimp only at read
  split at read
  · cases read
  split at read
  · rename_i short
    rw [BitVec.lt_def, BitVec.toNat_sub_of_le valid] at short
    cases read
    rw [BitVec.toNat_add, BitVec.toNat_add, Nat.mod_eq_of_lt
      (show base.toNat + cursor.toNat < 2^64 by omega),
      Nat.mod_eq_of_lt (show base.toNat + cursor.toNat + result.toNat < 2^64 by omega)]
    omega
  · cases read

-- Known instruction and refusal boundaries.
example : extended 0 0x7200083f = some (.testMask 1 7) := by decide
example : extended 0 0x927d7029 = some (.andMask 9 1 0xfffffff8) := by decide
example : extended 0 0x927dfc29 = none := by decide
example : extended 0 0x927df429 = none := by decide
example : decode 8 0x54ffffc1 = some (.ne 0) := by decide
example : decode 8 0x97fffffe = some (.call 0) := by decide
-- This demand stops before the signed load. Discarding the destination
-- preserves the observed address, even though it loses the value.
example : decode 8 0x38e86ae9 = decode 8 0x38e86aff := by decide
example : decode 8 0x38e86aff = some (.byte 23 8) := by decide

private def trial (code : Code) (n : Nat) :=
  run code [12] ⟨16,0,1,0,fun _ => false⟩ 0 (fun _ => 0) n 0 { r := fun _ => 0 }

-- CMP before BL cannot supply flags at the return site.
example : trial [(0,0xeb01001f),(4,0x94000003),(8,0x54000021)] 4 = none := by decide
example : trial [(0,0x94000004),(4,0x94000003),(8,0x38e86ae9)] 4 = none := by decide
example : trial [(0,0x94000004)] 4 = none := by decide
example : trial [(0,0x94000004),(4,0x38e86ae9)] 1 = none := by decide

-- Boundary cases for the client interpretation.
example : choice 9 3 3 0 1 2 3 = some ((12,0),.exit 1) := by decide +kernel
example : choice 9 3 2 1 1 2 3 = some ((11,1),.exit 1) := by decide +kernel
example : choice 9 3 2 0 1 2 3 = some ((11,1),.read 2 11) := by decide +kernel
example : choice 9 3 2 0xffffffffffffffff 1 2 3 = some ((11,1),.exit 3) := by decide +kernel
example : choice 0xffffffffffffffff 1 0 0 1 2 3 =
    some ((0xffffffffffffffff,1),.read 2 0xffffffffffffffff) := by decide +kernel
-- Without the hypotheses, concrete reads really can wrap or overrun.
example : choice 0xffffffffffffffff 2 0 1 1 2 3 =
    some ((0xffffffffffffffff,2),.read 2 0) := by decide +kernel
example : choice 9 2 3 0 1 2 3 =
    some ((12,0xffffffffffffffff),.read 2 12) := by decide +kernel

end Route
