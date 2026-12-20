-- @ref LLP 0049.017.014#chunk-contracts
import ByteLeaf

-- A read-only little-endian SIMD extension. Q is authoritative here.
-- Only scalar instructions that cannot access the older D slots may mix.
namespace Wide
open Route Return ByteLeaf

abbrev Q := Fin 16 → UInt8

def get (v : Q) (i : Nat) := if h : i < 16 then v ⟨i,h⟩ else 0

def shrink (v : Q) : Q := fun i =>
  if i.val < 8 then
    UInt8.ofNat (((get v (2*i.val)).toNat + 256*(get v (2*i.val+1)).toNat)/16)
  else 0

def packAt (v : Q) (i : Nat) : Nat → Nat
  | 0 => 0
  | n+1 => (get v i).toNat + 256 * packAt v (i+1) n

def moveD (v : Q) := BitVec.ofNat 64 (packAt v 0 8)

def load (m : Journal.Memory) (a : Word) : Q :=
  fun i => ByteView.read m (a + BitVec.ofNat 64 i.val)

inductive Binary | above | greater | equal | union deriving DecidableEq

def signed (b : UInt8) : Int := (b.toNat : Int) - if b < 128 then 0 else 256
def mask (b : Bool) : UInt8 := if b then 255 else 0

def lane (op : Binary) (a b : UInt8) : UInt8 :=
  match op with
  | .above => mask (decide (b < a))
  | .greater => mask (decide (signed b < signed a))
  | .equal => mask (a == b)
  | .union => a ||| b

def zip (op : Binary) (v u : Q) : Q := fun i => lane op (v i) (u i)

inductive Inst
  | fill (d value : Nat)
  | read (d a : Nat) (index : Option Nat)
  | pair (op : Binary) (d a b : Nat)
  | narrow (d a : Nat)
  | move (d a : Nat)
  deriving DecidableEq

def parse (w : Nat) : Option Inst := do
  guard (w < 2^32)
  let d := dst w
  let a := base w
  let b := src w
  if w &&& 0xfff8fc00 == 0x4f00e400 then return .fill d (a + (b%8)*32)
  if w &&& 0xfffffc00 == 0x3dc00000 && a != 31 then return .read d a none
  if w &&& 0xffe0fc00 == 0x3ce06800 && a != 31 && b != 31 then return .read d a (some b)
  if w &&& 0xffe0fc00 == 0x6e203400 then return .pair .above d a b
  if w &&& 0xffe0fc00 == 0x4e203400 then return .pair .greater d a b
  if w &&& 0xffe0fc00 == 0x6e208c00 then return .pair .equal d a b
  if w &&& 0xffe0fc00 == 0x4ea01c00 then return .pair .union d a b
  if w &&& 0xfffffc00 == 0x0f0c8400 then return .narrow d a
  if w &&& 0xfffffc00 == 0x9e660000 && d != 31 then return .move d a
  none

structure Bank where
  q : Nat → Q
  log : Log
  permits : Word → Nat → Bool

def Bank.put (b : Bank) (d : Nat) (v : Q) : Bank :=
  {b with q := fun i => if i == d then v else b.q i}

def fetchQ (m : Journal.Memory) (b : Bank) (d : Nat) (a : Word) :=
  let v := load m a
  {b.put d v with log := visits a (List.ofFn v) b.log}

def within (a : Word) (n : Nat) (p : Word) (width : Nat) : Bool :=
  a.toNat ≤ p.toNat && p.toNat+width ≤ a.toNat+n && a.toNat+n < 2^64

def apply (m : Journal.Memory) (s : State) (b : Bank) : Inst → Option (State × Bank)
  | .fill d k => some (s,b.put d (fun _ => UInt8.ofNat k))
  | .read d a i =>
    let p := match i with | none => s.r a | some n => s.r a + s.r n
    if b.permits p 16 then some (s,fetchQ m b d p) else none
  | .pair op d a c => some (s,b.put d (zip op (b.q a) (b.q c)))
  | .narrow d a => some (s,b.put d (shrink (b.q a)))
  | .move d a => some (s.set d (moveD (b.q a)),b)

def decode (pc w : Nat) : Option Op := do
  guard (pc % 4 == 0)
  if (parse w).isSome then return .plugin w
  let op ← extended pc w
  match op with
  | .imm d _ => guard (d < 31)
  | .branchZero .. | .cmpW .. | .ls .. | .lo .. | .hs ..
  | .add32 .. | .cmpImm .. | .copy .. | .subFlagW .. => pure ()
  | .subImm d a _ | .addImm d a _ => guard (a < 31 && d < 31)
  | _ => none
  return op

structure Cut where
  pc : Nat
  s : State
  b : Bank

def policy (m : Journal.Memory) (exits : List Nat) : Policy Bank Cut where
  fetch := decode
  step w s b := (parse w).bind (apply m s b)
  call _ _ _ _ := none
  exits := exits
  obs s b act := match act with
    | .exit pc => some ⟨pc,s,b⟩
    | .read .. => none

end Wide
