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
  | access (op : Access)
  | ext (d a b n : Nat)
  | bif (d a b : Nat)
  | extend (op : Bits)
  | above (hi : Bool) (dst : Nat)
  | bit (nonzero : Bool) (a k dst : Nat)
  | unsigned (d a b cond : Nat)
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
  if let some op := decodeOp pc w then return .plain op
  if let some m := Access.decode w then return .access m
  let j := w/32%524288
  if w = 0x54000008 + j*32 ∨ w = 0x54000009 + j*32 then
    return .above (w%2 == 0) (← relative pc 19 j)
  let k := w/2^19%32
  let t := w/32%16384
  let base := 0x36000000+k*2^19+t*32+d
  if w = base ∨ w = base+2^24 then
    guard (d < 16)
    return .bit (w != base) d k (← relative pc 14 t)
  let c := w/4096%16
  if w == 0x1a800000+fields+c*4096 then
    guard (d < 16 && (a < 16 || a == 31) && (b < 16 || b == 31) &&
      [2,3,8,9].contains c)
    return .unsigned d a b c
  return .extend (← Bits.decode w)

-- Old encodings deliberately overlap with Access.decode. The
-- ordered decoder has one answer. A new access can only be selected
-- if the earlier decoder had no interpretation for these bits.
theorem accessOrigin {pc w : Nat} {op : Access}
    (ok : decodeItem pc w = some (.access op)) :
    decodeOp pc w = none ∧ Access.decode w = some op := by
  unfold decodeItem at ok
  dsimp only at ok
  split at ok
  · split at ok <;> simp [guard, Option.bind_eq_some_iff] at ok
  · cases ho : decodeOp pc w <;> simp [ho] at ok
    cases ha : Access.decode w with
    | some m => simp [ha] at ok; exact ⟨rfl,by rw [ok]⟩
    | none =>
      simp [ha] at ok
      split at ok
      · simp [Option.bind_eq_some_iff] at ok
      split at ok
      · simp [guard,Option.bind_eq_some_iff] at ok
      split at ok <;> simp [guard,Option.bind_eq_some_iff] at ok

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

def File.cells (f : File) : Window := fun b i =>
  (f.stores.lookup (b,i)).getD (fresh b i)

def File.store (f : File) (b i : Nat) (v : E) : File :=
  {f with stores := ((b,i),v) :: f.stores}

def File.set (f : File) (d : Nat) (v : Value) : File :=
  {f with regs := assignReg f.regs d v}

-- A W destination retires both halves, even for flag setters
-- and extracts. Compare has no destination and changes neither.
def File.word (f : File) (d : Nat) (v : E) : File := f.set d (.whole v 0)

def wordResult (env : Env) : Option Env :=
  match env with
  | (d,.data x)::tail => some ((d,.whole x 0)::tail)
  | _ => none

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

def File.math (f : File) (writes : List Nat) (count : Option Nat) (op : Quad) : Option File := do
  let store := fun d v => do
    guard (writes.contains (32+d))
    f.four d v
  let r := f.regs
  match op with
  | .splat d k => store d fun _ => .lit k
  | .broadcast d a =>
    let v ← datum r a
    let word := Counts.fold count v
    store d fun _ => word
  | .insert d j a =>
    guard (writes.contains (32+d))
    return f.set (Quad.slot d+j) (.data (Counts.fold count (← datum r a)))
  | .extract d a j =>
    guard (writes.contains d)
    return f.word d (← datum r (Quad.slot a+j))
  | .sum d a =>
    let v ← Quad.get r a
    let sum := E.calc .plus (.calc .plus (v 0) (v 1)) (.calc .plus (v 2) (v 3))
    store d fun j => if j = 0 then sum else .lit 0
  | .zero d a =>
    let x ← Quad.get r a
    store d fun j => Quad.mask (x j)
  | .accumulate d a scalar => store d (← Quad.accumulateLanes r d a scalar)
  | .binary op d a b =>
    let x ← Quad.get r a
    let y ← Quad.get r b
    store d fun j => if op == .band then Bits.masked (x j) (y j) else .calc op (x j) (y j)
  | .clear d a b =>
    let x ← Quad.get r a
    let y ← Quad.get r b
    store d fun j => match y j with
      | .lit k => Bits.masked (x j) (.lit (4294967295 - k%2^32))
      | mask => Quad.clearBits (x j) mask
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

-- @ref LLP 0049.017.013.010#memory-effects
-- Each instruction is transactional. Every address is computed in
-- the incoming file. A pair either reads two disjoint ranges into
-- distinct registers or writes two ranges without changing registers.
-- Nothing can observe a partial pair or an intermediate writeback.
def File.transfer (f : File) (width : Nat) (writes : List Nat) (op : Access) : Option File := do
  let (b,j,edit) ← ptr f.regs op.base
  unless op.authorized edit writes do
    dbg_trace "transfer lacks authority or overlaps a destination"
    none
  let some (i,next) := op.positions j width | do
    dbg_trace "transfer or cursor outside group"
    none
  let update := op.mode != .offset
  let part := fun (s : File) d k => do
    if op.vector then s.vector writes op.load d b k
    else if op.load then
      guard (writes.contains d)
      return s.word d (f.cells b k)
    else return s.store b k (← datum f.regs d)
  let low ← part f op.first i
  let both ← match op.second with
    | none => some low
    | some d => part low d (i + if op.vector then 4 else 1)
  let result := if update then both.set op.base (.derived b (.lit next) edit) else both
  return {result with active := true}

theorem File.authority {f g : File} {w : Nat} {ws : List Nat} {op : Access}
    (ok : f.transfer w ws op = some g) :
    ∃ b j edit i k, ptr f.regs op.base = some (b,j,edit) ∧
      op.authorized edit ws ∧ op.positions j w = some (i,k) ∧ g.active := by
  unfold transfer at ok
  cases h : ptr f.regs op.base with
  | none => simp [h] at ok
  | some p =>
    obtain ⟨b,j,e⟩ := p
    cases a : op.authorized e ws
    · simp [h,a] at ok
      contradiction
    cases v : op.positions j w with
    | none => simp [h,a,v] at ok; contradiction
    | some pos =>
      obtain ⟨i,k⟩ := pos
      refine ⟨b,j,e,i,k,rfl,a,v,?_⟩
      cases c : op.second <;> simp [h,a,v,c,Option.bind_eq_some_iff] at ok
      · obtain ⟨_,_,rfl⟩ := ok
        rfl
      · obtain ⟨_,_,_,_,rfl⟩ := ok
        rfl

-- @ref LLP 0049.017.013.012#known-bits
def File.extend (f : File) (width : Nat) (count : Option Nat) (writes : List Nat)
    (op : Bits) : Option File := do
  let get := Bits.lowBits f.regs count
  let put := fun d (x : Nat) => do
    guard (writes.contains d)
    return f.set d (.whole (.lit (x%2^32)) (x/2^32%2^32))
  let vec := fun d (x : Nat) => do
    guard (writes.contains (32+d))
    f.four d fun j => .lit (x / 2^(32*j) % 2^32)
  let two := fun base => do
    let lo ← get base 32
    let hi ← get (base+1) 32
    return lo+hi*2^32
  match op with
  | .invert wide d imm => put d (2^(if wide then 64 else 32)-1-imm)
  | .field wide signed d a r s =>
    let v ← get a (s+1)
    put d (Bits.fieldValue signed (if wide then 64 else 32) r s v)
  | .shift wide right d a b =>
    let n := if wide then 64 else 32
    let v ← get a n
    let k ← get b (if wide then 6 else 5)
    put d (if right then v / 2^k else v * 2^k % 2^n)
  | .offset sub d a b k =>
    guard (writes.contains d)
    let (root,j,edit) ← ptr f.regs a
    let bytes := Bits.delta sub (← get b (64-k)) k
    let some pos := Bits.position j width bytes | do
      dbg_trace "shifted cursor outside group"
      none
    return {f.set d (.derived root (.lit pos) edit) with active := f.active || pos != j}
  | .accessX load vector d a b scaled =>
    let (_,j,_) ← ptr f.regs a
    let k := if scaled then (if vector then 4 else 2) else 0
    let bytes := Bits.delta false (← get b (64-k)) k
    let pos ← Bits.position j width bytes
    f.transfer width writes ⟨load,vector,d,none,a,.offset,4*((pos : Int)-j)⟩
  | .move wide into d a =>
    if into then
      guard (writes.contains (32+d))
      if wide then vec d (← get a 64)
      else
        let v ← datum f.regs a
        f.four d fun j => if j == 0 then v else .lit 0
    else
      guard (writes.contains d)
      if wide then put d (← two (Quad.slot a))
      else return f.word d (← datum f.regs (Quad.slot a))
  | .widen upper unsigned d a n k =>
    let v ← two (Quad.slot a + if upper then 2 else 0)
    vec d (Bits.widened unsigned n k v)

def File.issue (f : File) (width : Nat) (count : Option Nat) (writes : List Nat) (op : Item) : Option File := do
  let r := f.regs
  match op with
  | .extend bits => f.extend width count writes bits
  | .ext d a b n =>
    f.mix writes d fun j =>
      datum r (if j+n < 4 then Quad.slot a+(j+n) else Quad.slot b+(j+n-4))
  | .bif d a b =>
    f.mix writes d fun j => do
      let .choose test (.lit 4294967295) (.lit 0) ← datum r (Quad.slot b+j) | none
      return .choose test (← datum r (Quad.slot d+j)) (← datum r (Quad.slot a+j))
  | .access m => f.transfer width writes m
  | .plain (.arm (.basic (.mem load d a offset))) =>
    f.transfer width writes ⟨load,false,d,none,a,.offset,4*offset⟩
  | .plain (.arm (.basic (.offset false .plus d a bytes))) =>
    guard (writes.contains d && bytes%4 == 0)
    let (b,j,edit) ← ptr r a
    guard (j+bytes/4 ≤ width)
    return {f.set d (.derived b (.lit (j+bytes/4)) edit) with active := f.active || bytes != 0}
  | .plain (.arm (.basic (.copy false d a))) =>
    guard (writes.contains d)
    let _ ← ptr r a
    return f.set d (← r.lookup a)
  | .plain (.arm (.basic (.binary false .plus d a b))) =>
    f.extend width count writes (.offset false d a b 0)
  | .plain (.arm (.basic (.binary false .minus d a b))) =>
    f.extend width count writes (.offset true d a b 0)
  | .plain (.arm (.basic ins)) =>
    return {f with regs := (← wordResult (← dataStep writes r ins))}
  -- @ref LLP 0049.017.013.011#implementation
  | .plain (.arm (.quad (.address d a i))) =>
    guard (writes.contains d)
    let (b,j,edit) ← ptr r a
    let some k := Counts.index count (← datum r i) j width | do
      dbg_trace "scaled cursor needs a known in-window index"
      none
    return {f.set d (.derived b (.lit k) edit) with active := f.active || j != k}
  | .plain (.arm (.quad q)) =>
    match q with
    | .load d a | .save d a =>
      f.transfer width writes ⟨q == .load d a,true,d,none,a,.offset,0⟩
    | .pair d e a | .savePair d e a =>
      f.transfer width writes ⟨q == .pair d e a,true,d,some e,a,.offset,0⟩
    | _ => f.math writes count q
  | _ => none

end Batch
