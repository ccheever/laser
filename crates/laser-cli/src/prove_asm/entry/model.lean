-- @ref LLP 0049.019.001#evidence — standalone replay, Lean core only.
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000
namespace Laser.Entry

inductive MathOp where
  | plus | minus | bxor | band | bor | times
  deriving DecidableEq

-- An E denotes a low word. A whole machine value may separately
-- supply high bits. Neither form can supply a pointer.
inductive E where
  | arg (reg : Nat)
  | lit (n : Nat)
  | sample (index : Nat)
  | clip (v : E)
  | calc (op : MathOp) (a b : E)
  | choose (test yes no : E)
  deriving DecidableEq

inductive Trace where
  | done (status resultSlot : E)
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
  | .times => a * b

-- A dirty upper half of a register cannot change the modeled word.
theorem projection (op : MathOp) (a b : BitVec 64) :
    (operate op a b).setWidth 32 = operate op (a.setWidth 32) (b.setWidth 32) := by
  have h : 32 ≤ 64 := by decide
  cases op <;> simp only [operate, BitVec.setWidth_xor, BitVec.setWidth_or,
    BitVec.setWidth_mul _ _ h, BitVec.setWidth_and, BitVec.sub_eq_add_neg, BitVec.neg_eq_not_add,
    BitVec.setWidth_add _ _ h, BitVec.setWidth_not h]
  rfl

def E.eval (args samples : Inputs) : E → Word
  | .clip v => v.eval args samples
  | .arg n => args n
  | .sample n => samples n
  | .lit n => BitVec.ofNat 32 n
  | .choose v y z =>
    if v.eval args samples = 0 then y.eval args samples else z.eval args samples
  | .calc op x y =>
    operate op (x.eval args samples) (y.eval args samples)

-- Roots denote whole views. Only immutable roots can overlap.
-- A read after a write observes the new value. Out is a distinct slot.
def Trace.run (args : Inputs) (mem : Memory) (samples : Inputs) (n : Nat) :
    Trace → Word × Word × Memory
  | .done status v => (status.eval args samples, v.eval args samples, mem)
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
  | .clip v => ((v.wide regs samples).setWidth 32).setWidth 64
  | .arg n => regs n
  | .sample n => (samples n).setWidth 64
  | .lit n => BitVec.ofNat 64 n
  | .choose v y z =>
    if (v.wide regs samples).setWidth 32 = 0 then y.wide regs samples else z.wide regs samples
  | .calc op x y => operate op (x.wide regs samples) (y.wide regs samples)

-- @ref LLP 0049.019.002#experiment — retain every W write until the
-- proof that dropping truncation nodes preserves all low observations.
def E.erase : E → E
  | .clip x => x.erase
  | .choose v y z => .choose v.erase y.erase z.erase
  | .calc op x y => .calc op x.erase y.erase
  | v => v

def Trace.erase : Trace → Trace
  | .done status v => .done status.erase v.erase
  | .read r i k => .read r i k.erase
  | .write r i v k => .write r i v.erase k.erase
  | .zero v y z => .zero v.erase y.erase z.erase

theorem E.narrow (e : E) (regs : Wide) (samples : Inputs) :
    (e.wide regs samples).setWidth 32 = e.erase.eval (low regs) samples := by
  induction e with
  | arg => rfl
  | sample => simp [wide, erase, eval, BitVec.setWidth_setWidth_of_le]
  | clip x ih => simp [wide, erase, ih]
  | lit => simp [wide, erase, eval]
  | choose v y z hv hy hz =>
    rw [wide, erase, eval, hv]
    split <;> assumption
  | «calc» op x y ih jh => rw [wide, projection, ih, jh, erase, eval]

def Trace.runWide (regs : Wide) (mem : Memory) (samples : Inputs) (n : Nat) :
    Trace → Word × Word × Memory
  | .done status v =>
    ((status.wide regs samples).setWidth 32, (v.wide regs samples).setWidth 32, mem)
  | .read r i k =>
    k.runWide regs mem (fun j => if j = n then mem r i else samples j) (n+1)
  | .write r i v k =>
    let next := fun b j => if b = r ∧ j = i then (v.wide regs samples).setWidth 32 else mem b j
    k.runWide regs next samples n
  | .zero v y z =>
    if (v.wide regs samples).setWidth 32 = 0
    then y.runWide regs mem samples n else z.runWide regs mem samples n

theorem Trace.refines (t : Trace) (regs : Wide) (mem : Memory) (samples : Inputs) (n : Nat) :
    t.runWide regs mem samples n = t.erase.run (low regs) mem samples n := by
  induction t generalizing mem samples n <;> simp_all only [runWide, erase, run, E.narrow]

-- The ABI places the u32 length immediately after each pointer.
-- Independently insist on a nonempty path for every first-word access.
def Trace.guarded (nonempty : List Nat) : Trace → Bool
  | .done status _ => decide (status = .lit 0)
  | .read r i k | .write r i _ k =>
    i == 0 && nonempty.contains (r+1) && k.guarded nonempty
  | .zero v y z =>
    let facts := match v with
      | .arg a => a :: nonempty
      | _ => nonempty
    y.guarded nonempty && z.guarded facts

-- The ABI observes W0. Prove that even the full X0 is zero at
-- every modeled return, including across a W register copy.
def Trace.statusZero : Trace → Prop
  | .done s _ => ∀ regs samples, s.wide regs samples = 0
  | .read _ _ k | .write _ _ _ k => k.statusZero
  | .zero _ y z => y.statusZero ∧ z.statusZero

theorem E.fullZero (v : E) (h : v.erase = .lit 0) (regs : Wide) (samples : Inputs) :
    v.wide regs samples = 0 := by
  induction v with
  | clip x ih => simp [wide, ih h]
  | lit n =>
    simp only [erase, E.lit.injEq] at h
    subst n
    rfl
  | _ => simp [erase] at h

theorem Trace.status (t : Trace) (facts : List Nat) (h : t.erase.guarded facts = true) :
    t.statusZero := by
  induction t generalizing facts with
  | done s v =>
    simp only [erase, guarded, decide_eq_true_eq] at h
    exact s.fullZero h
  | read r i k ih | write r i v k ih =>
    simp only [erase, guarded, Bool.and_eq_true] at h
    exact ih _ h.2
  | zero v y z left right =>
    simp only [erase, guarded, Bool.and_eq_true] at h
    exact ⟨left _ h.1, right _ h.2⟩

-- Even allowing arbitrary read results at each decision, no executed
-- access is outside its view. The fact set is derived from the trace.
def Trace.bounded (args : Inputs) : Trace → Prop
  | .done _ _ => True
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
  | derived (reg : Nat) (index : E) (edit : Bool)
  | out
  | data (v : E)
  -- @ref LLP 0049.017.013.012#known-bits
  -- A missing high half is unknown. Replacing the value also
  -- retires any high-half fact in the old binding.
  | whole (v : E) (high : Nat)

abbrev Env := List (Nat × Value)
-- @ref LLP 0049.017.013.003#revision-before-the-trial
-- W and X share a single key. A write retires every earlier version.
def assignReg (regs : Env) (d : Nat) (v : Value) : Env :=
  (d,v) :: regs.filter (fun p => p.1 != d)

theorem onlyBinding (regs : Env) (d : Nat) (v : Value) :
    (assignReg regs d v).filter (fun p => p.1 == d) = [(d,v)] := by
  simp [assignReg, List.filter_filter]

def datum (env : Env) (n : Nat) : Option E := do
  match ← env.lookup n with
  | .data v | .whole v _ => return v
  | _ => none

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
  | .finish v => return .done (.lit 0) (← v.resolve env)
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

-- @ref LLP 0049.017.012.000#selecting-values-across-decisions
-- Capture the operands at CMP W before their registers can change.
-- EQ/NE observe Z. A counted LO/HS guard also needs the original
-- operand and unshifted immediate to determine unsigned borrow.
inductive Decision where
  | compare (reg : Nat) (immediate : Bool) (rhs : Nat)
  | select (d a b : Nat) (eq : Bool)
  deriving DecidableEq

inductive Zero where
  | unset
  | pending (diff : E) (immediate : Option (E × Nat))
  | known (isZero : Bool)

def compareW (a b : E) := E.clip (.calc .minus a b)

theorem compareLow (a b : E) (r : Wide) (s : Inputs) :
    ((compareW a b).wide r s).setWidth 32 = 0 ↔
      (a.wide r s).setWidth 32 = (b.wide r s).setWidth 32 := by
  simp only [compareW, E.wide, BitVec.setWidth_setWidth_of_le _ (by decide : 32 ≤ 64),
    BitVec.setWidth_eq, projection]
  generalize (a.wide r s).setWidth 32 = x
  generalize (b.wide r s).setWidth 32 = y
  change x - y = 0#32 ↔ x = y
  constructor
  · intro h
    rw [← BitVec.sub_add_cancel x y, h, BitVec.zero_add]
  · intro h
    rw [h, BitVec.sub_self]

def selectSource (env : Env) (n : Nat) : Option E :=
  if n = 31 then some (.lit 0) else datum env n

-- @ref LLP 0049.017.012.000#pure-conditional-values
-- Both sources are resolved before the W write. In value mode keep the
-- captured difference, dropping the right to consume an unsigned guard.
def Decision.apply {α : Type} (op : Decision) (writes : List Nat)
    (regs : Env) (flag : Zero) (fork : E → α → α → α)
    (next : Env → Zero → Option α) (values := false) : Option α := do
  match op with
  | .compare a imm b =>
    guard (writes.contains 64)
    let lhs ← datum regs a
    let rhs ← if imm then some (.lit b) else datum regs b
    next regs (.pending (compareW lhs rhs) (if imm then some (lhs,b) else none))
  | .select d a b eq =>
    guard (writes.contains d)
    let lhs ← selectSource regs a
    let rhs ← selectSource regs b
    let put := fun zero => next (assignReg regs d (.data (.clip (if zero == eq then lhs else rhs))))
                                  (.known zero)
    match flag with
    | .unset => none
    | .known z => put z
    | .pending v _ =>
      if values then
        let result := if eq then E.choose v lhs rhs else E.choose v rhs lhs
        next (assignReg regs d (.data (.clip result))) (.pending v none)
      else return fork v (← put true) (← put false)

def decodeDecision (w : Nat) : Option Decision := do
  let d := w % 32
  let a := w / 32 % 32
  let b := w / 65536 % 32
  let k := w / 1024 % 4096
  if d = 31 ∧ a < 16 then
    if w = 0x7100001f + k*1024 + a*32 then return .compare a true k
    if b < 16 ∧ w = 0x6b00001f + b*65536 + a*32 then return .compare a false b
  guard (d < 16 ∧ (a < 16 ∨ a = 31) ∧ (b < 16 ∨ b = 31))
  let form := 0x1a800000 + b*65536 + a*32 + d
  if w = form then return .select d a b true
  guard (w = form + 4096)
  return .select d a b false

inductive Instr where
  | decision (op : Decision)
  | ret
  | jump (pc : Nat)
  | test (r : Nat) (zero : Bool) (pc : Nat)
  | imm (word : Bool) (d k : Nat)
  | copy (word : Bool) (d a : Nat)
  | offset (word : Bool) (op : MathOp) (d a k : Nat)
  | binary (word : Bool) (op : MathOp) (d a b : Nat)
  | mem (load : Bool) (d a i : Nat)
  deriving DecidableEq

-- @ref LLP 0049.017.010.002#physical-order-of-continuations
-- Displacements are signed word counts relative to the branch itself.
-- Guard the subtraction so a target before the entry cannot become PC 0.
def relative (pc bits field : Nat) : Option Nat := do
  guard (field ≠ 0)
  if field < 2^(bits-1) then return pc + field
  guard (2^bits ≤ pc + field)
  return pc + field - 2^bits

-- Match all fixed bits. The walk checks that every destination exists.
def decode (pc w : Nat) : Option Instr := do
  let d := w % 32
  let a := w / 32 % 32
  let b := w / 65536 % 32
  let i := w / 1024 % 4096
  if w = 0xd65f03c0 then return .ret
  if w / 16777216 = 0x71 ∨ w / 16777216 = 0x6b ∨ w / 16777216 = 0x1a then
    return .decision (← decodeDecision w)
  if w / 2^26 = 5 then return .jump (← relative pc 26 (w % 2^26))
  guard (d < 16)
  let t := w / 32 % 524288
  if w / 16777216 = 52 ∨ w / 16777216 = 53 then
    return .test d (w / 16777216 == 52) (← relative pc 19 t)
  guard (w < 2^32)
  let word := w < 2^31
  let base := w % 2^31
  if base / 2097152 = 0x52800000 / 2097152 then return .imm (decide word) d (w / 32 % 65536)
  if b < 16 && base = 0x2a0003e0 + b*65536 + d then return .copy (decide word) d b
  guard (a < 16)
  let hi := w / 4194304
  if hi = 0xb9400000 / 4194304 then return .mem true d a i
  if hi = 0xb9000000 / 4194304 then return .mem false d a i
  if base / 4194304 = 0x11000000 / 4194304 then return .offset (decide word) .plus d a i
  if base / 4194304 = 0x51000000 / 4194304 then return .offset (decide word) .minus d a i
  guard (b < 16)
  let op := base - (b*65536 + a*32 + d)
  match op with
  | 0x0b000000 => return .binary (decide word) .plus d a b
  | 0x4b000000 => return .binary (decide word) .minus d a b
  | 0x2a000000 => return .binary (decide word) .bor d a b
  | 0x0a000000 => return .binary (decide word) .band d a b
  | 0x4a000000 => return .binary (decide word) .bxor d a b
  | _ => none

def machineWith (code : List Instr) (writes : List Nat) (fuel pc : Nat) (regs : Env)
    (n : Nat) (out : Option E) (flag : Zero) : Option Trace := do
  let fuel+1 := fuel | none
  let ins ← code[pc]?
  let step := machineWith code writes fuel (pc+1)
  let next := fun env count result => step env count result flag
  let setReg := fun d v => do
    guard (writes.contains d)
    next ((d, .data v) :: regs) n out
  let data := fun (word : Bool) d v => setReg d (if word then .clip v else v)
  match ins with
  | .decision op =>
    guard out.isNone
    op.apply writes regs flag Trace.zero (fun env z => step env n none z)
  | .ret =>
    return .done (← datum regs 0) (← out)
  | .jump dst => machineWith code writes fuel dst regs n out flag
  | .test r zero dst =>
    guard out.isNone
    let v ← datum regs r
    let taken ← machineWith code writes fuel dst regs n out flag
    let fall ← next regs n out
    return if zero then .zero v taken fall else .zero v fall taken
  | .imm _ d k => setReg d (.lit k) -- unshifted u16, already zero-extended
  | .copy word d a => data word d (← datum regs a)
  | .offset word op d a k => data word d (.calc op (← datum regs a) (.lit k))
  | .binary word op d a b => data word d (.calc op (← datum regs a) (← datum regs b))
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
    | .data _ | .whole .. | .derived .. => none

def machine (code : List Instr) (writes : List Nat) (fuel pc : Nat) (regs : Env)
    (n : Nat) (out : Option E) := machineWith code writes fuel pc regs n out .unset

def replay (ws : List Nat) : Option (List Instr) :=
  ws.zipIdx.mapM fun (w, i) => decode i w
