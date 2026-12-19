-- @ref LLP 0049.017.013.006#the-reusable-check
namespace Batch
open Local Local.Final Group

-- A stored word can end at the address-space boundary. An advancing
-- cursor needs the stronger property that the end itself fits in X.
def Ends (r : Wide) :=
  ∀ b, Root b → Local.Final.address r b (low r (b+1)).toNat < 2^64

-- Raw ABI assumptions. The caller supplies the lifetime, access and
-- observer facts for the entire call. Distinct symbolic roots alone
-- cannot establish disjoint physical storage.
structure Host where
  words : Nat → Option Word
  sp : Nat
  readableStable : Nat → Nat → Prop
  exclusiveWritable : Nat → Nat → Prop
  ordinaryNoObserversOrFaults : Prop

def separate (a len b size : Nat) := len = 0 ∨ size = 0 ∨ a+len ≤ b ∨ b+size ≤ a
def extent (r : Wide) (b : Nat) := 4 * (low r (b+1)).toNat
def outPtr (r : Wide) (params : List Param) := (r (params.length+2)).toNat
def edits (params : List Param) (b : Nat) :=
  match (start false 0 params).lookup b with | some (.addr _ true) => True | _ => False

structure Premises (r : Wide) (m : Memory) (params : List Param) (stack : Nat) (h : Host) : Prop where
  initialized : Storage r m h.words
  endFits : Ends r
  ordinary : h.ordinaryNoObserversOrFaults
  readable : ∀ b, Root b → (r b).toNat % 4 = 0 ∧ h.readableStable (r b).toNat (extent r b)
  writable : ∀ b, Root b → edits params b → h.exclusiveWritable (r b).toNat (extent r b)
  apart : edits params 0 ∨ edits params 2 →
    separate (r 0).toNat (extent r 0) (r 2).toNat (extent r 2)
  output : outPtr r params % 4 = 0 ∧ outPtr r params + 4 ≤ 2^64 ∧
    h.exclusiveWritable (outPtr r params) 4
  frame : h.sp % 16 = 0 ∧ stack ≤ h.sp ∧ h.sp < 2^64 ∧
    h.exclusiveWritable (h.sp-stack) stack
  isolated : separate (outPtr r params) 4 (h.sp-stack) stack ∧ ∀ b, Root b →
    separate (r b).toNat (extent r b) (outPtr r params) 4 ∧
    separate (r b).toNat (extent r b) (h.sp-stack) stack

theorem cursor {r : Wide} {mem : Memory} {host : Nat → Option Word}
    (live : Storage r mem host) (ends : Ends r) (b i n k j : Nat) (root : Root b)
    (ready : Ready (low r 1) (low r 3) i n) (room : k ≤ n) (off : j ≤ k) :
    Local.Final.address r b (i+j) < 2^64 ∧
    (BitVec.ofNat 64 (Local.Final.address r b i) + BitVec.ofNat 64 (4*j)).toNat = Local.Final.address r b (i+j) ∧
    (j < k → Local.Final.address r b (i+j) % 4 = 0 ∧ Local.Final.address r b (i+j) + 4 ≤ 2^64 ∧
      host (Local.Final.address r b (i+j)) = some (mem b (i+j))) := by
  have len : i+k ≤ (low r (b+1)).toNat := by
    unfold Ready Root at *
    rcases root with rfl|rfl
    · change i+k ≤ (low r 1).toNat; omega
    · change i+k ≤ (low r 3).toNat; omega
  have endOK := ends b root
  refine ⟨?_,?_,fun h => live b root _ (by omega)⟩
  · unfold Local.Final.address at *; omega
  · simp only [BitVec.toNat_add, BitVec.toNat_ofNat]
    unfold Local.Final.address at *; omega

inductive Item where
  | plain (op : Local.Op)
  | ext (d a b n : Nat)
  | bif (d a b : Nat)
  deriving DecidableEq

def decodeItem (pc w : Nat) : Option Item := do
  let d := w%32
  let a := w/32%32
  let b := w/65536%32
  let fields := d+32*a+65536*b
  let n := w/8192%4
  if w == 0x6ee01c00 + fields || w == 0x6e000000 + fields + n*8192 then
    guard (Quad.allowed d && Quad.allowed a && Quad.allowed b)
    return if w == 0x6ee01c00 + fields then .bif d a b else .ext d a b n
  return .plain (← decodeOp pc w)

def decodeItems (ws : List Nat) := ws.zipIdx.mapM fun (w,i) => decodeItem i w

-- Keep PC numbering for the existing scalar private-leaf proof. An
-- extended vector opcode can never occur inside these private bodies.
def scalarParts (code : List Item) : List Local.Op :=
  code.map fun op => match op with | .plain x => x | _ => .frame

structure File where
  regs : Env
  stores : List ((Nat × Nat) × E) := []
  active : Bool := false

def ptr (regs : Env) (a : Nat) : Option (Nat × Nat × Bool) := do
  match ← regs.lookup a with
  | .addr b edit => return (b,0,edit)
  | .derived b (.lit j) edit => return (b,j,edit)
  | _ => none

def File.access (f : File) (a width offset size : Nat) (writing : Bool) :
    Option (Nat × Nat) := do
  let (b,j,edit) ← ptr f.regs a
  guard ((!writing || edit) && j+offset+size ≤ width)
  return (b,j+offset)

def File.cells (f : File) : Window := fun b i =>
  (f.stores.lookup (b,i)).getD (fresh b i)

def File.store (f : File) (b i : Nat) (v : E) : File :=
  {f with stores := ((b,i),v) :: f.stores}

def File.set (f : File) (d : Nat) (v : Value) : File :=
  {f with regs := assignReg f.regs d v}

def File.four (f : File) (d : Nat) (v : Quad.Lanes) : Option File := do
  guard ((List.range 4).all fun j => small (v j))
  return {f with regs := Quad.set f.regs d v}

def File.vector (f : File) (writes : List Nat) (load : Bool) (d b i : Nat) : Option File := do
  if load then
    guard (writes.contains (32+d))
    f.four d fun j => f.cells b (i+j)
  else
    let v ← Quad.get f.regs d
    return (((f.store b i (v 0)).store b (i+1) (v 1)).store b (i+2) (v 2)).store b (i+3) (v 3)

def File.math (f : File) (writes : List Nat) (op : Quad) : Option File := do
  let store := fun d v => do
    guard (writes.contains (32+d))
    f.four d v
  let r := f.regs
  match op with
  | .splat d k => store d fun _ => .lit k
  | .broadcast d a =>
    let v ← datum r a
    store d fun _ => v
  | .insert d j a =>
    guard (writes.contains (32+d))
    return f.set (Quad.slot d+j) (.data (← datum r a))
  | .extract d a j =>
    guard (writes.contains d)
    return f.set d (.data (← datum r (Quad.slot a+j)))
  | .sum d a =>
    let v ← Quad.get r a
    let sum := E.calc .plus (.calc .plus (v 0) (v 1)) (.calc .plus (v 2) (v 3))
    store d fun j => if j = 0 then sum else .lit 0
  | .zero d a =>
    let x ← Quad.get r a
    store d fun j => Quad.mask (x j)
  | .binary op d a b =>
    let x ← Quad.get r a
    let y ← Quad.get r b
    store d fun j => .calc op (x j) (y j)
  | .clear d a b =>
    let x ← Quad.get r a
    let y ← Quad.get r b
    store d fun j => Quad.clearBits (x j) (y j)
  | _ => none

-- Snapshot all four lanes before updating the destination. In particular
-- EXT #12 consumes exactly lane 3 of a and lanes 0 through 2 of b.
def File.mix (f : File) (writes : List Nat) (d : Nat) (lane : Nat → Option E) :
    Option File := do
  guard (writes.contains (32+d))
  let x ← lane 0
  let y ← lane 1
  let z ← lane 2
  let w ← lane 3
  f.four d fun j => match j with | 0 => x | 1 => y | 2 => z | _ => w

def File.operate (f : File) (width : Nat) (writes : List Nat) (op : Item) : Option File := do
  let r := f.regs
  match op with
  | .ext d a b n =>
    f.mix writes d fun j =>
      datum r (if j+n < 4 then Quad.slot a+(j+n) else Quad.slot b+(j+n-4))
  | .bif d a b =>
    f.mix writes d fun j => do
      let .choose test (.lit 4294967295) (.lit 0) ← datum r (Quad.slot b+j) | none
      return .choose test (← datum r (Quad.slot d+j)) (← datum r (Quad.slot a+j))
  | .plain (.arm (.basic (.mem load d a offset))) =>
    let (b,i) ← f.access a width offset 1 (!load)
    if load then
      guard (writes.contains d)
      return f.set d (.data (f.cells b i))
    return f.store b i (← datum r d)
  | .plain (.arm (.basic (.offset false .plus d a bytes))) =>
    guard (writes.contains d && bytes%4 == 0)
    let (b,j,edit) ← ptr r a
    guard (j+bytes/4 ≤ width)
    return f.set d (.derived b (.lit (j+bytes/4)) edit)
  | .plain (.arm (.basic (.copy false d a))) =>
    guard (writes.contains d)
    let _ ← ptr r a
    return f.set d (← r.lookup a)
  | .plain (.arm (.basic ins)) => return {f with regs := ← dataStep writes r ins}
  | .plain (.arm (.quad q)) =>
    match q with
    | .load d a | .save d a =>
      let load := q == .load d a
      let (b,i) ← f.access a width 0 4 (!load)
      f.vector writes load d b i
    | .pair d e a | .savePair d e a =>
      let load := q == .pair d e a
      let (b,i) ← f.access a width 0 8 (!load)
      let lo ← f.vector writes load d b i
      lo.vector writes load e b (i+4)
    | _ => f.math writes q
  | _ => none

-- @ref LLP 0049.017.013.007#obligations-at-a-join
-- Moving a pointer above the original base needs room even when a
-- later instruction discards it. No test can license a prior use.
def File.issue (f : File) (width : Nat) (writes : List Nat) (op : Item) : Option File := do
  let next ← f.operate width writes op
  match op with
  | .plain (.arm (.basic (.mem ..)))
  | .plain (.arm (.quad (.load ..))) | .plain (.arm (.quad (.save ..)))
  | .plain (.arm (.quad (.pair ..))) | .plain (.arm (.quad (.savePair ..))) =>
    return {next with active := true}
  | .plain (.arm (.basic (.offset false .plus _ _ bytes))) =>
    return {next with active := f.active || bytes != 0}
  | _ => return next

end Batch
