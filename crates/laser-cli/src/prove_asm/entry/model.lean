-- @ref LLP 0049.019.001#evidence — standalone replay, Lean core only.
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000
namespace Laser.Entry

inductive MathOp where
  | plus | minus | bxor | band | bor
  deriving DecidableEq

-- A data value denotes its low word. No instruction can observe a high
-- data bit, reinterpret data as a pointer, or branch on a pointer.
inductive E where
  | arg (reg : Nat)
  | lit (n : Nat)
  | sample (index : Nat)
  | calc (op : MathOp) (a b : E)
  deriving DecidableEq

inductive Trace where
  | done (value : E)
  | read (base index : Nat) (rest : Trace)
  | write (base index : Nat) (value : E) (rest : Trace)
  | zero (value : E) (yes no : Trace)
  deriving DecidableEq

abbrev Word := BitVec 32
abbrev Memory := Nat → Nat → Word
abbrev Inputs := Nat → Word

def operate {width : Nat} (op : MathOp) (a b : BitVec width) : BitVec width :=
  match op with
  | .plus => a + b
  | .minus => a - b
  | .bxor => a ^^^ b
  | .band => a &&& b
  | .bor => a ||| b

-- A dirty upper half of a register cannot change the modeled word.
theorem projection (op : MathOp) (a b : BitVec 64) :
    (operate op a b).setWidth 32 = operate op (a.setWidth 32) (b.setWidth 32) := by
  have h : 32 ≤ 64 := by decide
  cases op <;> simp only [operate, BitVec.setWidth_xor, BitVec.setWidth_or,
    BitVec.setWidth_and, BitVec.sub_eq_add_neg, BitVec.neg_eq_not_add,
    BitVec.setWidth_add _ _ h, BitVec.setWidth_not h]
  rfl

def E.eval (args samples : Inputs) : E → Word
  | .arg n => args n
  | .sample n => samples n
  | .lit n => BitVec.ofNat 32 n
  | .calc op x y =>
    operate op (x.eval args samples) (y.eval args samples)

-- Roots denote whole views. Only immutable roots can overlap.
-- A read after a write observes the new value. Out is a distinct slot.
def Trace.run (args : Inputs) (mem : Memory) (samples : Inputs) (n : Nat) :
    Trace → Word × Memory
  | .done v => (v.eval args samples, mem)
  | .read r i k =>
    k.run args mem (fun j => if j = n then mem r i else samples j) (n+1)
  | .write r i v k =>
    let next := fun b j => if b = r ∧ j = i then v.eval args samples else mem b j
    k.run args next samples n
  | .zero v y z =>
    if v.eval args samples = 0 then y.run args mem samples n else z.run args mem samples n

-- Data registers can have arbitrary upper bits at entry. A W load
-- zero-extends its value. Only a W store, W test or W result discards
-- the high half of a computed X register.
abbrev Wide := Nat → BitVec 64

def low (args : Wide) : Inputs := fun n => (args n).setWidth 32

def E.wide (regs : Wide) (samples : Inputs) : E → BitVec 64
  | .arg n => regs n
  | .sample n => (samples n).setWidth 64
  | .lit n => BitVec.ofNat 64 n
  | .calc op x y => operate op (x.wide regs samples) (y.wide regs samples)

theorem E.narrow (e : E) (regs : Wide) (samples : Inputs) :
    (e.wide regs samples).setWidth 32 = e.eval (low regs) samples := by
  induction e with
  | arg => rfl
  | sample => simp [wide, eval, BitVec.setWidth_setWidth_of_le]
  | lit => simp [wide, eval]
  | «calc» op x y ih jh => rw [wide, projection, ih, jh, eval]

def Trace.runWide (regs : Wide) (mem : Memory) (samples : Inputs) (n : Nat) :
    Trace → Word × Memory
  | .done v => ((v.wide regs samples).setWidth 32, mem)
  | .read r i k =>
    k.runWide regs mem (fun j => if j = n then mem r i else samples j) (n+1)
  | .write r i v k =>
    let next := fun b j => if b = r ∧ j = i then (v.wide regs samples).setWidth 32 else mem b j
    k.runWide regs next samples n
  | .zero v y z =>
    if (v.wide regs samples).setWidth 32 = 0
    then y.runWide regs mem samples n else z.runWide regs mem samples n

theorem Trace.refines (t : Trace) (regs : Wide) (mem : Memory) (samples : Inputs) (n : Nat) :
    t.runWide regs mem samples n = t.run (low regs) mem samples n := by
  induction t generalizing mem samples n <;> simp_all only [runWide, run, E.narrow]

-- The ABI places the u32 length immediately after each pointer.
-- Independently insist on a nonempty path for every first-word access.
def Trace.guarded (nonempty : List Nat) : Trace → Bool
  | .done _ => true
  | .read r i k | .write r i _ k =>
    i == 0 && nonempty.contains (r+1) && k.guarded nonempty
  | .zero v y z =>
    let facts := match v with
      | .arg a => a :: nonempty
      | _ => nonempty
    y.guarded nonempty && z.guarded facts

-- Even allowing arbitrary read results at each decision, no executed
-- access is outside its view. The fact set is derived from the trace.
def Trace.bounded (args : Inputs) : Trace → Prop
  | .done _ => True
  | .read r i k | .write r i _ k =>
    i < (args (r+1)).toNat ∧ k.bounded args
  | .zero v y z =>
    ∀ samples, if v.eval args samples = 0 then y.bounded args else z.bounded args

theorem bounded_of_guarded (t : Trace) (args : Inputs) (facts : List Nat)
    (good : ∀ i ∈ facts, args i ≠ 0) (h : t.guarded facts = true) : t.bounded args := by
  induction t generalizing facts with
  | done => trivial
  | read r i k ih | write r i _ k ih =>
    simp only [Trace.guarded, Bool.and_eq_true, beq_iff_eq, List.contains_iff_mem] at h
    have g := good _ h.1.2
    rw [Trace.bounded, h.1.1]
    refine ⟨?_, ih facts good h.2⟩
    exact Nat.pos_of_ne_zero (fun e => g (BitVec.eq_of_toNat_eq e))
  | zero v y z left right =>
    simp only [Trace.guarded, Bool.and_eq_true] at h
    rw [Trace.bounded]
    intro s
    split
    · exact left facts good h.1
    · rename_i nz
      apply right _ _ h.2
      cases v <;> try exact good
      simp only [E.eval] at nz
      exact fun i hi => by
        rcases List.mem_cons.mp hi with rfl | m
        · exact nz
        · exact good i m

inductive Param where
  | scalar (id : Nat)
  | view (id : Nat) (edit : Bool)

inductive Value where
  | addr (reg : Nat) (edit : Bool)
  | out
  | data (v : E)

abbrev Env := List (Nat × Value)
def datum (env : Env) (n : Nat) : Option E := do
  let .data v ← env.lookup n | none
  return v

-- Construct both environments from one ordered ABI. Source length
-- expressions have their own constructor, distinct from a scalar use.
def start (src : Bool) (r : Nat) : List Param → Env
  | [] => if src then [] else [(r, .out)]
  | .scalar id :: ps =>
    ((if src then id else r), .data (.arg r)) :: start src (r+1) ps
  | .view id edit :: ps =>
    let tail := start src (r+2) ps
    let addr := Value.addr r edit
    if src then (id, addr) :: tail
    else (r, addr) :: (r+1, .data (.arg (r+1))) :: tail

inductive Term where
  | localId (id : Nat)
  | length (id : Nat)
  | lit (n : Nat)
  | calc (op : MathOp) (a b : Term)

def Term.resolve (env : Env) : Term → Option E
  | .localId id => datum env id
  | .length id => do
    let .addr r _ ← env.lookup id | none
    return .arg (r+1)
  | .lit n => some (.lit n)
  | .calc op x y => do return .calc op (← x.resolve env) (← y.resolve env)

inductive Stmt where
  | bind (id : Nat) (v : Term)
  | load (id root index : Nat)
  | store (root index : Nat) (v : Term)
  | branch (v : Term) (yes no : List Stmt)
  | finish (v : Term)

def portable (fuel : Nat) (env : Env) (n : Nat) (body : List Stmt) : Option Trace := do
  let fuel+1 := fuel | none
  let s :: tail := body | none
  match s with
  | .finish v => return .done (← v.resolve env)
  | .bind id v => portable fuel ((id, .data (← v.resolve env)) :: env) n tail
  | .load id root i =>
    let .addr r _ ← env.lookup root | none
    let next := (id, Value.data (.sample n)) :: env
    return .read r i (← portable fuel next (n+1) tail)
  | .store root i v =>
    let .addr r true ← env.lookup root | none
    return .write r i (← v.resolve env) (← portable fuel env n tail)
  | .branch v yes no =>
    return .zero (← v.resolve env) (← portable fuel env n (yes ++ tail))
      (← portable fuel env n (no ++ tail))

inductive Instr where
  | ret
  | jump (pc : Nat)
  | test (r : Nat) (zero : Bool) (pc : Nat)
  | imm (d k : Nat)
  | offset (op : MathOp) (d a k : Nat)
  | binary (op : MathOp) (d a b : Nat)
  | mem (load : Bool) (d a i : Nat)
  deriving DecidableEq

-- Match all fixed bits. No negative or zero displacements. A word
-- with an unrecognized shift, flag write, width or addressing mode fails.
def decode (pc w : Nat) : Option Instr := do
  let d := w % 32
  let a := w / 32 % 32
  let b := w / 65536 % 32
  let i := w / 1024 % 4096
  if w = 0xd65f03c0 then return .ret
  if w > 0x14000000 && w < 0x16000000 then return .jump (pc + (w - 0x14000000))
  guard (d < 16)
  let t := w / 32 % 524288
  if w / 16777216 = 52 ∨ w / 16777216 = 53 then
    guard (t > 0 && t < 262144)
    return .test d (w / 16777216 == 52) (pc+t)
  if w / 2097152 = 0xd2800000 / 2097152 then return .imm d (w / 32 % 65536)
  guard (a < 16)
  let hi := w / 4194304
  if hi = 0xb9400000 / 4194304 then return .mem true d a i
  if hi = 0xb9000000 / 4194304 then return .mem false d a i
  if hi = 0x91000000 / 4194304 then return .offset .plus d a i
  if hi = 0xd1000000 / 4194304 then return .offset .minus d a i
  guard (b < 16)
  let op := w - (b*65536 + a*32 + d)
  match op with
  | 0x8b000000 => return .binary .plus d a b
  | 0xaa000000 => return .binary .bor d a b
  | 0x8a000000 => return .binary .band d a b
  | 0xca000000 => return .binary .bxor d a b
  | _ => none

def machine (code : List Instr) (writes : List Nat) (fuel pc : Nat) (regs : Env)
    (n : Nat) (out : Option E) : Option Trace := do
  let fuel+1 := fuel | none
  let ins ← code[pc]?
  let next := machine code writes fuel (pc+1)
  let setReg := fun d v => do
    guard (writes.contains d)
    next ((d, .data v) :: regs) n out
  match ins with
  | .ret =>
    let .lit 0 ← datum regs 0 | none
    return .done (← out)
  | .jump dst => machine code writes fuel dst regs n out
  | .test r zero dst =>
    guard out.isNone
    let v ← datum regs r
    let taken ← machine code writes fuel dst regs n out
    let fall ← next regs n out
    return if zero then .zero v taken fall else .zero v fall taken
  | .imm d k => setReg d (.lit k)
  | .offset op d a k => setReg d (.calc op (← datum regs a) (.lit k))
  | .binary op d a b => setReg d (.calc op (← datum regs a) (← datum regs b))
  | .mem load d a i =>
    guard out.isNone
    match ← regs.lookup a with
    | .addr root edit =>
      if load then
        guard (writes.contains d)
        let env := (d, Value.data (.sample n)) :: regs
        return .read root i (← next env (n+1) none)
      guard edit
      return .write root i (← datum regs d) (← next regs n none)
    | .out =>
      guard (!load && i == 0)
      next regs n (some (← datum regs d))
    | .data _ => none

def replay (ws : List Nat) : Option (List Instr) :=
  ws.zipIdx.mapM fun (w, i) => decode i w
