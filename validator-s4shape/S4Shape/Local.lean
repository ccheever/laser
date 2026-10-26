import S4Shape.Functions

-- @ref LLP 0002.003#118-s4-the-route — exact function-local equality under frozen entry predicates.
namespace S4Shape
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

def inoutNames (fn : Function) : List Name := fn.params.flatMap fun p =>
  match p with | .inout ns => ns | _ => []

/-- Cells reachable by a suspended caller, and every formal inout cell,
are visible. Fresh private cells need not have the same numbers or cardinality. -/
structure CellMap (fn : Function) (c d : Config) where
  owns : Nat → Prop
  rename : Nat → Nat
  injective : ∀ i j, owns i → owns j → rename i = rename j → i = j
  callers : ∀ caller ∈ c.callers, ∀ b ∈ caller.frame.bindings, owns b.cell
  inouts : ∀ ns, Param.inout ns ∈ fn.params → ∀ name ∈ ns,
    ∃ b e, c.frame.binding name = .ok b ∧ d.frame.binding name = .ok e ∧
      owns b.cell ∧ rename b.cell = e.cell
  bounds : ∀ cell, owns cell → cell < c.state.nextCell ∧ rename cell < d.state.nextCell
  values : ∀ cell, owns cell → c.state.cells cell = d.state.cells (rename cell)
  publicOnly : ∀ cell, owns cell →
    (∃ caller ∈ c.callers, ∃ b ∈ caller.frame.bindings, b.cell = cell) ∨
    (∃ name ∈ inoutNames fn, ∃ b, c.frame.binding name = .ok b ∧ b.cell = cell)
  frozenSeparation : ∀ b ∈ c.frame.bindings, owns b.cell → b.decl.name ∈ inoutNames fn
  variantSeparation : ∀ b ∈ d.frame.bindings, ∀ cell, owns cell → rename cell = b.cell →
    b.decl.name ∈ inoutNames fn

/-- Retains both scalar-cell and record-root aliases, including forwarded borrows. -/
def AliasEqual (fn : Function) (c d : Config) : Prop :=
  ∀ ns, Param.inout ns ∈ fn.params → ∀ x ∈ ns, ∀ y ∈ ns,
    ∀ b e b' e', c.frame.binding x = .ok b → c.frame.binding y = .ok e →
      d.frame.binding x = .ok b' → d.frame.binding y = .ok e' →
      (b.cell = e.cell ↔ b'.cell = e'.cell) ∧ (b.root = e.root ↔ b'.root = e'.root)

def PublicEqual (visible : Addr → Prop) (c d : Config) : Prop :=
  ∀ addr, visible addr → c.state.mem addr = d.state.mem addr ∧
    c.state.initialized addr = d.state.initialized addr

structure EntryPair (fn vn : Function) (visible : Addr → Prop) (c d : Config) where
  frozenReady : FrameReady fn c
  variantReady : FrameReady vn d
  parameterModes : vn.params = fn.params
  frozenBindings : ∀ b ∈ c.frame.bindings, c.frame.binding b.decl.name = .ok b
  variantBindings : ∀ b ∈ d.frame.bindings, d.frame.binding b.decl.name = .ok b
  variantBufferDistinct : distinct (d.frame.buffers.map (·.name)) = true
  variantPrivateFresh : ∀ caller ∈ d.callers, ∀ owned ∈ caller.frame.bindings,
    ∀ privateCell ∈ d.frame.bindings, privateCell.decl.name ∉ inoutNames vn →
      privateCell.cell ≠ owned.cell
  /-- Suspended target cells precede every nested allocation. Root identities
  are tracked independently by AliasEqual. -/
  variantCallerBounds : ∀ caller ∈ d.callers, ∀ b ∈ caller.frame.bindings,
    b.cell < d.state.nextCell
  formals : ∀ name ∈ fn.params.flatMap paramNames,
    c.frame.read c.state name = d.frame.read d.state name
  buffers : ∀ spec, Param.buffer spec ∈ fn.params → c.frame.buffer spec.name = d.frame.buffer spec.name
  constants : ∀ pool ∈ lexerS3.constants, c.frame.buffer pool.name = d.frame.buffer pool.name
  cells : CellMap fn c d
  aliases : AliasEqual fn c d
  memory : PublicEqual visible c d

/-- The original pool and all five caller regions are visible; image and private
frames differ. Added table bytes have their own exact immutable entry obligation. -/
def Public (a : EntryInput) (addr : Addr) : Prop :=
  ∃ r ∈ entryRegions lexerS3 a, r.role ≠ .frames ∧ r.name ≠ "$image" ∧ r.Contains addr

/-- Retained and added pools are real immutable regions with pinned contents and initialized bytes.
InputContract V separately establishes nonwrap, alignment and all disjointness. -/
def TablesReady (a : EntryInput) (c : Config) : Prop :=
  ∀ pool ∈ shapeProgram.constants,
    ∃ placement, a.pools.find? (·.name == pool.name) = some placement ∧
      c.frame.buffer pool.name = .ok ⟨pool.name, pool.name, .constant,
        placement.base, pool.bytes.length, "u8", false⟩ ∧
      ∀ j, j < pool.bytes.length →
        c.state.mem (placement.base + BitVec.ofNat 64 j) = pool.bytes[j]! ∧
        c.state.initialized (placement.base + BitVec.ofNat 64 j) = true

/-- Includes all exit equalities and both actual-write and final-state footprints.
No equality of private locals, access logs, step counts or fresh-cell numbers. -/
def ExitPair (fn vn : Function) (visible writes : Addr → Prop) (mutable : List Name)
    (c d : Config) (entries : EntryPair fn vn visible c d) (t u : Config) : Prop :=
  PublicEqual visible t u ∧
  (∀ name ∈ fn.params.flatMap paramNames, t.frame.read t.state name = u.frame.read u.state name) ∧
  (∀ cell, entries.cells.owns cell → t.state.cells cell = u.state.cells (entries.cells.rename cell)) ∧
  Effect fn c t writes mutable ∧ Effect vn d u writes mutable

/-- Both finite executions stop immediately before their scope-local return.
Returned values agree exactly. Safety and immutability cover every prefix. -/
def FunctionRefines (fn vn : Function) (P : EntryInput → Config → Prop)
    (writes : EntryInput → Config → Addr → Prop) (mutable : List Name) : Prop :=
  ∀ af av c d, P af c → ∀ entries : EntryPair fn vn (Public af) c d,
    FragmentV1Machine.SameCaller lexerS3 af av c.state.mem d.state.mem →
    InputContract shapeProgram av d.state.mem → TablesReady av d →
    ∃ vs t u n k,
      Segment lexerS3 fn.body c .returned vs t n ∧
      Segment shapeProgram vn.body d .returned vs u k ∧
      AccessSafe lexerS3 af n { c with todo := .stmt fn.body :: c.todo } ∧
      AccessSafe shapeProgram av k { d with todo := .stmt vn.body :: d.todo } ∧
      ImmutablePreserved lexerS3 af c.state.mem t.state.mem ∧
      ImmutablePreserved shapeProgram av d.state.mem u.state.mem ∧
      ExitPair fn vn (Public af) (writes af c) mutable c d entries t u

/-- This is exactly emit_contract's frozen entry predicate, existentially packing
its scalar parameters; it does not substitute the summary's weaker postcondition. -/
def EmitPre (a : EntryInput) (c : Config) : Prop :=
  ∃ s : LexState, ∃ kind begin finish col available : Nat,
    Entry LaserFragment.fn_933 c c ∧ Tokens a c ∧ s.Bounded a ∧
    TokenPrefix a c s.ntok ∧ Credit a s.ntok available ∧
    kind ≤ 41 ∧ begin ≤ finish ∧ finish ≤ a.n ∧
    1 ≤ col ∧ col + (finish-begin) ≤ a.n+1 ∧
    (s.nref = 0 → 1 ≤ available) ∧
    Inputs c ([("kind@937", u32 kind), ("begin@948", u64 begin),
      ("end@961", u64 finish), ("col@972", u64 col)] ++ s.values "s@989")

def IdentPre (a : EntryInput) (c : Config) : Prop :=
  ∃ start limit : Nat, Entry LaserFragment.fn_945 c c ∧ Source a c ∧
    start ≤ limit ∧ limit ≤ a.n ∧ Inputs c [("start@811", u64 start), ("limit@824", u64 limit)]

def ScanPre (a : EntryInput) (c : Config) : Prop :=
  ∃ s : LexState, ∃ start finish available : Nat,
    Entry LaserFragment.fn_934 c c ∧ ScanReady a c s start finish available ∧
    Inputs c (s.values "s@1319" ++ [("start@1300", u64 start),
      ("end@1289", u64 finish), ("bad_col@1360", u32 1)])

def RootPre (a : EntryInput) (c : Config) : Prop := RootEntry a c c

def localNat (c : Config) (name : Name) : Nat :=
  match c.frame.read c.state name with | .ok (.bits _ x) => x.toNat | _ => 0

def EmitRefines : Prop := FunctionRefines LaserFragment.fn_933 shapeEmit EmitPre
  (fun a c => TokenRange a (localNat c "s@989.ntok") (if localNat c "s@989.nref" = 0 then 1 else 0))
  ["s@989.ntok"]

def IdentRefines : Prop := FunctionRefines LaserFragment.fn_945 shapeIdent IdentPre
  (fun _ _ _ => False) []

def ScanRefines : Prop := FunctionRefines LaserFragment.fn_934 shapeScan ScanPre
  (fun a c => scanWrites a
    ⟨localNat c "s@1319.ntok", localNat c "s@1319.nref", localNat c "s@1319.depth",
      localNat c "s@1319.line", localNat c "s@1319.base", localNat c "s@1319.seen",
      localNat c "s@1319.first", localNat c "s@1319.second"⟩
    (localNat c "start@1300") (localNat c "end@1289")) scanMutable

/-- The root additionally includes the actual return and checked observation,
not only the scope-local segment used for helpers. -/
def RootRefines : Prop :=
  ∀ af av c d, RootPre af c →
    ∀ entries : EntryPair LaserFragment.fn_935 shapeRoot (Public af) c d,
    FragmentV1Machine.SameCaller lexerS3 af av c.state.mem d.state.mem →
    InputContract shapeProgram av d.state.mem → TablesReady av d →
    ∃ vs t u nf nv observation,
      run lexerS3 nf c = t ∧ run shapeProgram nv d = u ∧
      t.outcome = .returned vs ∧ u.outcome = .returned vs ∧
      observeResult af t = some observation ∧ observeResult av u = some observation ∧
      AccessSafe lexerS3 af nf c ∧ AccessSafe shapeProgram av nv d ∧
      ImmutablePreserved lexerS3 af c.state.mem t.config.state.mem ∧
      ImmutablePreserved shapeProgram av d.state.mem u.config.state.mem ∧
      ExitPair LaserFragment.fn_935 shapeRoot (Public af) (rootWrites af) [] c d entries t.config u.config

end S4Shape
