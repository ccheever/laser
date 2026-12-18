-- @ref LLP 0049.019.004#one-proof-for-generated-blocks
-- Partial little-endian Arm64 model for author proofs. Word PCs, byte
-- addresses. Read-only execution permits only a final u32 output. Paired
-- stores must go through ArmEdit, preserving their memory effects.
-- @ref LLP 0049.019.004#carry-a-nested-edit-to-paired-stores
-- No SP, BL, floating data or preserved temporaries. Model explicit
-- post-index immediate writeback only on the admitted W forms.
namespace ArmBlock
set_option maxHeartbeats 4000000
set_option maxRecDepth 8192

def W (x : Nat) := x % 4294967296
-- @ref LLP 0049.019.004#carry-a-proof-across-schedules
-- Normalize the low register before expanding modular subtraction.
def subWord (x y : Nat) := W (x+4294967296-y)
def X (x : Nat) := x % 18446744073709551616

inductive Cond where
  | eq | ne | hs | lo | hi | ls
  deriving DecidableEq

inductive Operand where
  | imm (n : Nat)
  | lsl (r k : Nat)
  | lsr (r k : Nat)
  | uxtw (r k : Nat)
  deriving DecidableEq

inductive Addr where
  | plus (n : Nat)
  | minus (n : Nat)
  | index (r k : Nat)
  deriving DecidableEq

inductive Action where
  | nop
  | copyWide (d a : Nat)
  | loadPost (d a : Nat) (off : Addr)
  | loadWW (d e a : Nat) (off : Addr)
  | longPairs (d a : Nat)
  | addDouble (d a b : Nat)
  | sumDouble (d a : Nat)
  | lowDouble (d a : Nat)
  | dupLast (d a : Nat)
  | mov (d n : Nat)
  | keepWord (d : Nat) (high : Bool) (imm : Nat)
  | insertDouble (d a : Nat) (high : Bool)
  | copy (d a : Nat)
  | clz (d a : Nat)
  | shr (d a b : Nat)
  | add (wide : Bool) (d a : Nat) (rhs : Operand)
  | sub (wide : Bool) (d a : Nat) (rhs : Operand)
  | adr (d : Nat) (off : Addr)
  | and32 (d a b : Nat)
  -- @ref LLP 0049.019.005#endpoints-and-a-concrete-execution
  | adds32 (d a imm : Nat)
  | orShift (d a b k : Nat)
  | subs32 (d a imm : Nat)
  | cmpExtended (a b : Nat)
  | cmp (a : Nat) (rhs : Operand)
  | ccmp (a b : Nat) (cond : Cond) (fallback : Nat)
  | select (wide : Bool) (d a b : Nat) (cond : Cond)
  | csneg (d a b : Nat) (cond : Cond)
  | csinc (d a b : Nat) (cond : Cond)
  | load (d a : Nat) (off : Addr)
  | store (d a : Nat) (off : Addr)
  | dup (d a : Nat)
  | loadQ (d a : Nat) (off : Addr)
  | loadQQ (d e a : Nat) (off : Addr)
  | vectorCmp (equal : Bool) (d a b : Nat)
  | transposeEven (d a b : Nat)
  | table (d a b : Nat)
  | vectorAdd (d a b : Nat)
  | sum (d a : Nat)
  | lowLane (d a : Nat)
  deriving DecidableEq

inductive Op where
  | act (ins : Action)
  | jump (to : Nat)
  | branch (cond : Cond) (to : Nat)
  | zero (r to : Nat)
  | nonzero (r to : Nat)
  -- @ref LLP 0049.017.010.001#byte-inputs-and-register-schedules
  -- A byte read requires its own range witness in the caller's model.
  | loadByte (d a index : Nat)
  | storePost (d a : Nat) (off : Addr)
  | output64 (d a : Nat) (off : Addr)
  | pairStoreW (d e a : Nat) (off : Addr)
  | pairStore (d e a : Nat) (off : Addr)
  | indirect (r : Nat)
  | ret
  deriving DecidableEq

def condition : Nat → Option Cond
  | 0 => some .eq | 1 => some .ne | 2 => some .hs
  | 3 => some .lo | 8 => some .hi | 9 => some .ls
  | _ => none

def signed (bits scale v : Nat) : Addr :=
  if v < 2^(bits-1) then .plus (scale*v) else .minus (scale*(2^bits-v))

def relative (pc bits v : Nat) : Option Nat := do
  if v < 2^(bits-1) then return pc+v
  guard (2^bits-v ≤ pc)
  return pc-(2^bits-v)

def vector (n : Nat) := n < 8 || (16 ≤ n && n < 32)

private def scalarOp (w d a b c imm v u : Nat) : Option Op := do
  let wide := w ≥ 2^31
  let width := w%2^31
  guard (d < 18)
  if w &&& 0x9f000000 == 0x10000000 then
    return .act (.adr d (signed 21 1 (4*(w/32%2^19) + w/2^29%4)))
  let k := (w/32%65536) * 2^(16*(w/2^21%4))
  -- @ref LLP 0049.019.005#prove-the-mask — MOVN X
  -- and MOVK W have different width, shift and read obligations.
  -- @ref LLP 0049.019.005#reuse-facts-through-memory-edits
  if w &&& 0xff800000 == 0xd2800000 then return .act (.mov d k)
  if w &&& 0xff800000 == 0x92800000 then
    return .act (.mov d (18446744073709551615-k))
  if w &&& 0xffc00000 == 0x72800000 then
    return .act (.keepWord d (w/2^21%2 == 1) (w/32%65536))
  if w &&& 0xffc00000 == 0x52800000 then return .act (.mov d k)
  if w &&& 0xffc00000 == 0x12800000 then return .act (.mov d (4294967295-k))
  if w &&& 0xffe0ffe0 == 0x2a0003e0 && b < 18 then return .act (.copy d b)
  if w &&& 0xffe00c00 == 0x1a800400 && (a < 18 || a == 31) && (b < 18 || b == 31) then
    return .act (.csinc d a b (← condition c))
  guard (a < 18)
  if w &&& 0xffe0fc00 == 0x0a000000 && b < 18 then return .act (.and32 d a b)
  if w &&& 0xff800000 == 0x31000000 then
    return .act (.adds32 d a (imm * 2^(12 * (w/2^22%2))))
  if d != a then
    let off := signed 9 1 (w/4096%512)
    if w &&& 0xffe00c00 == 0xb8400400 then return .act (.loadPost d a off)
    if w &&& 0xffe00c00 == 0xb8000400 then return .storePost d a off
  if w &&& 0xffc00000 == 0xf9000000 then return .output64 d a (.plus (8*imm))
  if w &&& 0xff800000 == 0x71000000 then
    return .act (.subs32 d a (imm * 2^(12 * (w/2^22%2))))
  if u == 0x5ac01000 then return .act (.clz d a)
  if w &&& 0xffc00000 == 0xb9400000 then return .act (.load d a (.plus (4*imm)))
  if w &&& 0xffc00000 == 0xb9000000 then return .act (.store d a (.plus (4*imm)))
  if w &&& 0xffe00c00 == 0xb8400000 then
    return .act (.load d a (signed 9 1 (w/4096%512)))
  let off := Operand.imm (imm * 2^(12*(w/2^22%2)))
  if width &&& 0x7f800000 == 0x11000000 then return .act (.add (decide wide) d a off)
  if width &&& 0x7f800000 == 0x51000000 then return .act (.sub (decide wide) d a off)
  guard (b < 18)
  if v == 0x38606800 then return .loadByte d a b
  if v == 0xb8607800 then return .act (.load d a (.index b 2))
  if v == 0x1ac02400 then return .act (.shr d a b)
  if width &&& 0x7fe00c00 == 0x1a800000 then
    return .act (.select (decide wide) d a b (← condition c))
  if w &&& 0xffe00c00 == 0x5a800400 then return .act (.csneg d a b (← condition c))
  let amount := w/1024%64
  if w &&& 0xffe0e000 == 0x8b204000 && amount%8 ≤ 4 then
    return .act (.add true d a (.uxtw b (amount%8)))
  if w &&& 0xffe00000 == 0xaa000000 then return .act (.orShift d a b amount)
  guard (wide ∨ amount < 32)
  if width &&& 0x7fe00000 == 0x0b000000 then return .act (.add (decide wide) d a (.lsl b amount))
  if width &&& 0x7fe00000 == 0x0b400000 then return .act (.add (decide wide) d a (.lsr b amount))
  if width &&& 0x7fe00000 == 0x4b000000 then return .act (.sub (decide wide) d a (.lsl b amount))
  none

-- Admit an operand form only after checking the complete fixed bits.
-- Narrow writes and argument high bits have distinct semantics.
def decode (pc w : Nat) : Option Op := do
  guard (w < 2^32)
  let d := w%32
  let a := w/32%32
  let b := w/65536%32
  let c := w/4096%16
  let imm := w/1024%4096
  -- @ref LLP 0049.019.005#prove-the-mask — close the mask's
  -- interval under the other scalar, pair and NEON operations.
  if w == 0xd503201f then return .act .nop
  if w &&& 0xffe0ffe0 == 0xaa0003e0 && d < 18 && b < 18 then return .act (.copyWide d b)
  let second := w/1024%32
  if d < 18 && second < 18 && a < 18 then
    let off := signed 7 4 (w/32768%128)
    if w &&& 0xffc00000 == 0x29400000 && d != second then
      return .act (.loadWW d second a off)
    if w &&& 0xffc00000 == 0x29000000 then return .pairStoreW d second a off
  if w == 0xd65f03c0 then return .ret
  if w/2^26 == 5 then return .jump (← relative pc 26 (w%2^26))
  if w &&& 0xff000010 == 0x54000000 then
    return .branch (← condition (w%16)) (← relative pc 19 (w/32%2^19))
  if w &&& 0xff000000 == 0x34000000 && d < 18 then
    return .zero d (← relative pc 19 (w/32%2^19))
  if w &&& 0xff000000 == 0x35000000 && d < 18 then
    return .nonzero d (← relative pc 19 (w/32%2^19))
  if w &&& 0xfffffc1f == 0xd61f0000 && a < 18 then return .indirect a
  if w &&& 0xffe00c10 == 0x7a400000 && a < 18 && b < 18 then
    return .act (.ccmp a b (← condition c) (w%16))
  if w &&& 0xff80001f == 0x7100001f && a < 18 then
    return .act (.cmp a (.imm (imm * 2^(12 * (w/2^22%2)))))
  if w &&& 0xffe0fc1f == 0x6b00001f && a < 18 && b < 18 then
    return .act (.cmp a (.lsl b 0))
  -- @ref LLP 0049.019.005#check-both-uses — 64-bit CMP with
  -- unshifted UXTW, TRN1 .4s and one-register TBL .16b only.
  if w &&& 0xffe0fc1f == 0xeb20401f && a < 18 && b < 18 then
    return .act (.cmpExtended a b)
  let v := w &&& 0xffe0fc00
  if vector d && vector a && vector b then
    if v == 0x6ea03400 then return .act (.vectorCmp false d a b)
    if v == 0x6ea03c00 then return .act (.vectorCmp true d a b)
    if v == 0x4e802800 then return .act (.transposeEven d a b)
    if v == 0x4e000000 then return .act (.table d a b)
    if v == 0x4ee08400 then return .act (.addDouble d a b)
    if v == 0x4ea08400 then return .act (.vectorAdd d a b)
  let u := w &&& 0xfffffc00
  if vector d && vector a then
    if u == 0x6ea02800 then return .act (.longPairs d a)
    if u == 0x5ef1b800 then return .act (.sumDouble d a)
    if u == 0x4e1c0400 then return .act (.dupLast d a)
  if u == 0x9e660000 && d < 18 && vector a then return .act (.lowDouble d a)
  if u == 0x4eb1b800 && vector d && vector a then return .act (.sum d a)
  if (u == 0x4e081c00 || u == 0x4e181c00) && vector d && a < 18 then
    return .act (.insertDouble d a (u == 0x4e181c00))
  if u == 0x4e040c00 && vector d && a < 18 then return .act (.dup d a)
  if u == 0x1e260000 && d < 18 && vector a then return .act (.lowLane d a)
  if vector d && a < 18 then
    let e := w/1024%32
    if w &&& 0xffc00000 == 0xad000000 && vector e then
      return .pairStore d e a (signed 7 16 (w/32768%128))
    if w &&& 0xffc00000 == 0xad400000 && vector e && d != e then
      return .act (.loadQQ d e a (signed 7 16 (w/32768%128)))
    if w &&& 0xffc00000 == 0x3dc00000 then return .act (.loadQ d a (.plus (16*imm)))
    if w &&& 0xffe00c00 == 0x3cc00000 then
      return .act (.loadQ d a (signed 9 1 (w/4096%512)))
  scalarOp w d a b c imm v u

abbrev Words := List Nat
def fetch (ws : Words) (pc : Nat) := ws[pc]?.bind (decode pc)

-- @ref LLP 0049.017.010.004#replacing-a-called-procedure
namespace Path
abbrev Code := List (Option Op)
def decodeAll (ws : Words) : Code := (List.range ws.length).map (fetch ws)

theorem lookup (ws : Words) (pc : Nat) : (decodeAll ws)[pc]?.join = fetch ws pc := by
  rw [decodeAll,List.getElem?_map]
  by_cases h : pc < ws.length
  · rw [List.getElem?_range h]; rfl
  · rw [List.getElem?_eq_none (by simp; omega),fetch,
      List.getElem?_eq_none (by omega)]
    rfl
end Path

structure Vec where
  a : Nat
  b : Nat
  c : Nat
  d : Nat

def Vec.zip (f : Nat → Nat → Nat) (p q : Vec) :=
  Vec.mk (f p.a q.a) (f p.b q.b) (f p.c q.c) (f p.d q.d)

-- Little-endian byte numbering. Each lookup sees all 16 bytes of
-- the old table, including when the destination aliases that table.
def Vec.byte (v : Vec) (i : Nat) :=
  let word := match i / 4 with
    | 0 => v.a | 1 => v.b | 2 => v.c | 3 => v.d | _ => 0
  word / 256^(i%4) % 256

def Vec.lookup (v indices : Vec) :=
  let byteAt := fun i => v.byte (indices.byte i)
  let lane := fun i => byteAt i + 256 * byteAt (i+1) +
    65536 * byteAt (i+2) + 16777216 * byteAt (i+3)
  Vec.mk (lane 0) (lane 4) (lane 8) (lane 12)

def Vec.lo64 (v : Vec) := W v.a + W v.b * 4294967296
def Vec.hi64 (v : Vec) := W v.c + W v.d * 4294967296
def Vec.pair64 (x y : Nat) : Vec :=
  ⟨W x,W (x/4294967296),W y,W (y/4294967296)⟩

def Vec.sum (v : Vec) := W (v.a + v.b + v.c + v.d)

structure Flags where
  z : Bool
  c : Bool

def Flags.test (f : Flags) : Cond → Bool
  | .eq => f.z
  | .ne => !f.z
  | .lo => !f.c
  | .hs => f.c
  | .ls => !f.c || f.z
  | .hi => f.c && !f.z

def compare32 (a b : Nat) : Flags := ⟨a == b, decide (a ≥ b)⟩

structure Env where
  origin : Nat
  read : Nat → Option Nat
  output : Nat

structure State where
  r : Nat → Nat
  v : Nat → Vec
  f : Flags
  result : Option Nat

def State.set (s : State) (d k : Nat) := {s with r := fun i => if i = d then k else s.r i}
def State.vec (s : State) (d : Nat) (q : Vec) := {s with v := fun i => if i = d then q else s.v i}
def State.flags (s : State) (f : Flags) := {s with f}
def State.low (s : State) (i : Nat) := if i = 31 then 0 else W (s.r i)
def clip (wide : Bool) (n : Nat) := if wide then X n else W n

def Addr.get (s : State) (a : Nat) : Addr → Nat
  | .plus k => X (a+k)
  | .minus k => X (a+18446744073709551616-k)
  | .index b k => X (a+s.r b * 2^k)

def Operand.get (s : State) (wide : Bool) : Operand → Nat
  | .imm n => n
  | .lsl b k => s.r b * 2^k
  | .lsr b k => clip wide (s.r b) / 2^k
  | .uxtw b k => W (s.r b) * 2^k

def Env.load (e : Env) (s : State) (p : Nat) : Option Nat := do
  guard s.result.isNone
  guard (p%4 == 0 && p < 2^64)
  return W (← e.read p)

def Env.quad (e : Env) (s : State) (p : Nat) : Option Vec := do
  return ⟨← e.load s p, ← e.load s (p+4), ← e.load s (p+8), ← e.load s (p+12)⟩

def compareLane (equal : Bool) (a b : Nat) :=
  if a > b || (equal && a == b) then 4294967295 else 0

def leading (n : Nat) := if n = 0 then 32 else 31 - n.log2

def exec (e : Env) (pc : Nat) (s : State) : Action → Option State
  | .nop => some s
  | .copyWide d a => some (s.set d (X (s.r a)))
  | .loadPost d a off => do
    return (s.set d (← e.load s (s.r a))).set a (off.get s (s.r a))
  | .loadWW d b a off => do
    let p := off.get s (s.r a)
    return (s.set d (← e.load s p)).set b (← e.load s (p+4))
  | .longPairs d a =>
    let v := s.v a
    some (s.vec d (Vec.pair64 (W v.a + W v.b) (W v.c + W v.d)))
  | .addDouble d a b =>
    let v := s.v a
    let u := s.v b
    some (s.vec d (Vec.pair64 (v.lo64+u.lo64) (v.hi64+u.hi64)))
  | .sumDouble d a =>
    let v := s.v a
    some (s.vec d (Vec.pair64 (v.lo64+v.hi64) 0))
  | .lowDouble d a => some (s.set d (s.v a).lo64)
  | .dupLast d a =>
    let k := W (s.v a).d
    some (s.vec d ⟨k,k,k,k⟩)
  | .mov d k => some (s.set d k)
  | .keepWord d high imm =>
    let x := s.low d
    some (s.set d (if high then 65536*imm + x%65536 else 65536*(x/65536) + imm))
  | .insertDouble d a high =>
    let old := s.v d
    let lo := W (s.r a)
    let hi := W (s.r a / 4294967296)
    some (s.vec d (if high then ⟨old.a,old.b,lo,hi⟩ else ⟨lo,hi,old.c,old.d⟩))
  | .copy d a => some (s.set d (s.low a))
  | .clz d a => some (s.set d (leading (s.low a)))
  | .shr d a b => some (s.set d (s.low a / 2^(s.low b % 32)))
  | .add wide d a b => some (s.set d (clip wide (s.r a + b.get s wide)))
  | .sub wide d a b =>
    some (s.set d (clip wide (s.r a + 18446744073709551616 - X (b.get s wide))))
  | .and32 d a b => some (s.set d ((s.low a) &&& (s.low b)))
  | .orShift d a b k => some (s.set d (X (s.r a ||| (s.r b <<< k))))
  | .adds32 d a i =>
    let total := s.low a + i
    some ((s.set d (W total)).flags ⟨W total == 0, decide (total ≥ 4294967296)⟩)
  | .subs32 d a i =>
    some ((s.set d (subWord (s.low a) i)).flags (compare32 (s.low a) i))
  | .adr d addr => some (s.set d (addr.get s (e.origin + 4*pc)))
  | .cmpExtended a b =>
    let x := X (s.r a)
    let y := s.low b
    some (s.flags ⟨x == y, decide (x ≥ y)⟩)
  | .cmp a b => some (s.flags (compare32 (s.low a) (W (b.get s false))))
  | .ccmp a b c k => some (s.flags (if s.f.test c then compare32 (s.low a) (s.low b)
                                    else ⟨k/4%2 == 1, k/2%2 == 1⟩))
  | .select wide d a b c =>
    some (s.set d (clip wide (if s.f.test c then s.r a else s.r b)))
  | .csneg d a b c => some (s.set d (if s.f.test c then s.low a else W (4294967296 - s.low b)))
  | .csinc d a b c => some (s.set d (if s.f.test c then s.low a else W (s.low b+1)))
  | .load d a off => do return s.set d (← e.load s (off.get s (s.r a)))
  | .store d a off => do
    guard (s.result.isNone && off.get s (s.r a) == e.output)
    return {s with result := some (s.low d)}
  | .dup d a => let x := s.low a; some (s.vec d ⟨x,x,x,x⟩)
  | .loadQ d a off => do return s.vec d (← e.quad s (off.get s (s.r a)))
  | .loadQQ d b a off => do
    let p := off.get s (s.r a)
    return (s.vec d (← e.quad s p)).vec b (← e.quad s (p+16))
  | .vectorCmp ge d a b => some (s.vec d ((s.v a).zip (compareLane ge) (s.v b)))
  | .transposeEven d a b =>
    let p := s.v a
    let q := s.v b
    some (s.vec d ⟨p.a,q.a,p.c,q.c⟩)
  | .table d a b => some (s.vec d ((s.v a).lookup (s.v b)))
  | .vectorAdd d a b => some (s.vec d ((s.v a).zip (fun x y => W (x+y)) (s.v b)))
  | .sum d a => some (s.vec d ⟨(s.v a).sum,0,0,0⟩)
  | .lowLane d a => some (s.set d (W (s.v a).a))

def next (e : Env) (pc : Nat) (s : State) : Op → Option (Nat × State)
  | .act a => (exec e pc s a).map (pc+1, ·)
  | .jump d => some (d,s)
  | .branch c d => some (if s.f.test c then d else pc+1,s)
  | .zero a d => some (if s.low a == 0 then d else pc+1,s)
  | .nonzero a d => some (if s.low a = 0 then pc+1 else d,s)
  | .loadByte .. | .storePost .. | .output64 .. | .pairStoreW .. | .pairStore .. => none
  | .indirect a => do
    let off := X (s.r a + 18446744073709551616 - e.origin)
    guard (off%4 == 0)
    return (off/4,s)
  | .ret => none

-- Termination is by a finite derivation of successful steps. A fault,
-- a missing instruction or a return cannot stand for a continuation.
inductive Runs (ws : Words) (e : Env) : Nat → State → Nat → State → Prop where
  | same {pc s} : Runs ws e pc s pc s
  | step {pc s a to t last u} :
    fetch ws pc = some a → next e pc s a = some (to,t) →
    Runs ws e to t last u → Runs ws e pc s last u

theorem Runs.thenRun {ws e pc s to t last u} (h : Runs ws e pc s to t)
    (k : Runs ws e to t last u) : Runs ws e pc s last u := by
  induction h with
  | same => exact k
  | step f a _ ih => exact .step f a (ih k)

def matchesAt (ws : Words) (pc : Nat) (ops : List Action) : Bool :=
  match ops with
  | [] => true
  | a :: rest => decide (fetch ws pc = some (.act a)) && matchesAt ws (pc+1) rest

def segment (e : Env) (pc : Nat) (s : State) : List Action → Option State
  | [] => some s
  | a :: rest => (exec e pc s a).bind fun t => segment e (pc+1) t rest

theorem compose {ws e pc s ops t} (code : matchesAt ws pc ops = true)
    (done : segment e pc s ops = some t) :
    Runs ws e pc s (pc+ops.length) t := by
  induction ops generalizing pc s with
  | nil =>
    simp only [segment, Option.some.injEq] at done
    subst t
    exact .same
  | cons a rest ih =>
    simp only [matchesAt, Bool.and_eq_true, decide_eq_true_eq] at code
    rw [segment] at done
    cases h : exec e pc s a with
    | none => rw [h] at done; contradiction
    | some v =>
      rw [h] at done
      have r := ih code.2 done
      rw [List.length_cons, show pc + (rest.length+1) = pc+1+rest.length by omega]
      exact .step code.1 (by rw [next,h]; rfl) r
end ArmBlock
