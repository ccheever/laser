import Validator.Showcase.FragmentV1Check

/-!
[inferred] Observation-based S2/S3 boundary, with independent access safety.
No lowering or machine-correctness theorem is asserted here.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — exact-root refinement, separate budgets.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — counts and selected output prefix.
-/
namespace Validator.Showcase.FragmentV1

local instance [DecidableEq ε] [DecidableEq α] : DecidableEq (Except ε α)
  | .ok a, .ok b => if h : a = b then isTrue (congrArg Except.ok h)
    else isFalse (fun e => h (Except.ok.inj e))
  | .error a, .error b => if h : a = b then isTrue (congrArg Except.error h)
    else isFalse (fun e => h (Except.error.inj e))
  | .ok _, .error _ => isFalse (fun e => nomatch e)
  | .error _, .ok _ => isFalse (fun e => nomatch e)

structure Region where
  name : Name
  role : BufferRole
  base : Addr
  bytes : Nat
  alignment : Nat
  writable : Bool
  deriving Repr, DecidableEq

def Region.NoWrap (r : Region) : Prop := r.base.toNat + r.bytes ≤ 2^64

def Region.Contains (r : Region) (a : Addr) : Prop :=
  r.base.toNat ≤ a.toNat ∧ a.toNat < r.base.toNat + r.bytes

def Region.Disjoint (a b : Region) : Prop :=
  a.base.toNat + a.bytes ≤ b.base.toNat ∨ b.base.toNat + b.bytes ≤ a.base.toNat

/-- A literal pool may be a read-only view into the mapped image. Its bytes
are checked against the pool declaration; all mutable regions stay disjoint. -/
def Region.ImagePool (image pool : Region) : Prop :=
  image.name = "$image" ∧ image.role = .constant ∧ pool.role = .constant ∧
    image.writable = false ∧ pool.writable = false ∧
    image.base.toNat ≤ pool.base.toNat ∧
    pool.base.toNat + pool.bytes ≤ image.base.toNat + image.bytes

def Region.Compatible (a b : Region) : Prop :=
  a.Disjoint b ∨ a.ImagePool b ∨ b.ImagePool a

instance (a b : Region) : Decidable (a.Compatible b) := by
  unfold Region.Compatible Region.Disjoint Region.ImagePool
  infer_instance

structure PoolPlacement where
  name : Name
  base : Addr
  deriving Repr, DecidableEq

structure EntryInput where
  source : Addr
  tokens : Addr
  refusals : Addr
  scratch : Addr
  frames : Addr
  n : Nat
  tokenCapacity : Nat
  pools : List PoolPlacement := []
  imageBase : Addr := 0
  imageBytes : Nat := 0
  deriving Repr, DecidableEq

def tokenLayout : Layout := ⟨"Token", 16, 4,
  [⟨"start", 0, .int .w32 .unsigned⟩, ⟨"end", 4, .int .w32 .unsigned⟩,
   ⟨"line", 8, .int .w32 .unsigned⟩, ⟨"col_kind", 12, .int .w32 .unsigned⟩]⟩
def refusalLayout : Layout := ⟨"Refusal", 12, 4,
  [⟨"id", 0, .int .w32 .unsigned⟩, ⟨"line", 4, .int .w32 .unsigned⟩,
   ⟨"col", 8, .int .w32 .unsigned⟩]⟩
def levelLayout : Layout := ⟨"Level", 16, 8,
  [⟨"indent", 0, .int .w64 .unsigned .size⟩, ⟨"attributes", 8, .bool⟩]⟩
def sourceLayout : Layout := ⟨"u8", 1, 1, [⟨"value", 0, .int .w8 .unsigned⟩]⟩

def poolRegions (p : Program) (a : EntryInput) : List Region := p.constants.filterMap fun pool =>
  (a.pools.find? (·.name == pool.name)).map fun placement =>
    ⟨pool.name, .constant, placement.base, pool.bytes.length, pool.alignment, false⟩

/-- The source contract's private frame region; stronger machine ABI alignment
is a separate placement obligation on the same base. -/
def privateFrameRegion (p : Program) (a : EntryInput) : Region :=
  ⟨p.entry.frameArea, .frames, a.frames, p.entry.frameBytes, p.entry.frameAlignment, true⟩

def entryRegions (p : Program) (a : EntryInput) : List Region :=
  let e := p.entry
  [⟨e.source, .source, a.source, a.n + e.paddingBytes, 1, false⟩,
   ⟨e.tokens, .tokens, a.tokens, a.tokenCapacity * 16, 4, true⟩,
   ⟨e.refusals, .refusals, a.refusals, 20 * 12, 4, true⟩,
   ⟨e.levels, .levels, a.scratch, e.levelCount * e.levelStride, 8, true⟩,
   ⟨e.saved, .saved, a.scratch + BitVec.ofNat 64 (e.levelCount * e.levelStride),
      e.levelCount * e.levelStride, 8, true⟩,
   privateFrameRegion p a,
   ⟨"$image", .constant, a.imageBase, a.imageBytes, 4, false⟩] ++ poolRegions p a

def entryBuffers (p : Program) (a : EntryInput) : List Buffer :=
  let e := p.entry
  [⟨e.source, e.source, .source, a.source, a.n + e.paddingBytes, "u8", false⟩,
   ⟨e.tokens, e.tokens, .tokens, a.tokens, a.tokenCapacity, "Token", true⟩,
   ⟨e.refusals, e.refusals, .refusals, a.refusals, 20, "Refusal", true⟩,
   ⟨e.levels, e.levels, .levels, a.scratch, e.levelCount, "Level", true⟩,
   ⟨e.saved, e.saved, .saved, a.scratch + BitVec.ofNat 64 (e.levelCount * e.levelStride),
      e.levelCount, "Level", true⟩,
   ⟨e.frameArea, e.frameArea, .frames, a.frames, e.frameBytes, "u8", true⟩] ++
  (poolRegions p a).map (fun r => ⟨r.name, r.name, .constant, r.base, r.bytes, "u8", false⟩)

/-- Strict scalar UTF-8: excludes overlong encodings, surrogates, and > U+10FFFF. -/
def utf8 : List Byte → Bool
  | [] => true
  | a :: xs =>
    if a.toNat < 128 then utf8 xs else
    match xs with
    | [] => false
    | b :: ys =>
      if 194 ≤ a.toNat && a.toNat ≤ 223 && 128 ≤ b.toNat && b.toNat ≤ 191 then utf8 ys else
      match ys with
      | [] => false
      | c :: zs =>
        let cont := 128 ≤ b.toNat && b.toNat ≤ 191 && 128 ≤ c.toNat && c.toNat ≤ 191
        if 224 ≤ a.toNat && a.toNat ≤ 239 && cont &&
            (a.toNat != 224 || 160 ≤ b.toNat) && (a.toNat != 237 || b.toNat < 160) then utf8 zs else
        match zs with
        | [] => false
        | d :: rest =>
          240 ≤ a.toNat && a.toNat ≤ 244 && cont && 128 ≤ d.toNat && d.toNat ≤ 191 &&
          (a.toNat != 240 || 144 ≤ b.toNat) && (a.toNat != 244 || b.toNat < 144) && utf8 rest

/-- Check the exact descriptor selected by find?, never a different same-name
placement. Ambiguous placement metadata is rejected before it can justify reads. -/
def poolsMatch (p : Program) (a : EntryInput) (m : Mem) : Bool :=
  distinct (a.pools.map (·.name)) && p.constants.all (fun pool =>
    match a.pools.find? (·.name == pool.name) with
    | none => false
    | some placement => pool.bytes.zipIdx.all (fun (byte, i) =>
        m (placement.base + BitVec.ofNat 64 i) == byte))

/-- Exact source entry adaptation: scratch is borrowed; frame storage is private. -/
def EntryShape (p : Program) : Prop :=
  match p.function p.entry.function with
  | .error _ => False
  | .ok fn =>
    fn.params = [.buffer ⟨p.entry.source, "u8", false⟩, .value p.entry.logicalLength,
      .buffer ⟨p.entry.tokens, "Token", true⟩, .value p.entry.tokenCapacity,
      .buffer ⟨p.entry.refusals, "Refusal", true⟩,
      .buffer ⟨p.entry.levels, "Level", true⟩, .buffer ⟨p.entry.saved, "Level", true⟩] ∧
    fn.results = List.replicate 3 (.int .w64 .unsigned .size) ∧
    (fn.locals.find? (·.name == p.entry.logicalLength)).map (·.ty) = some (.int .w64 .unsigned .size) ∧
    (fn.locals.find? (·.name == p.entry.tokenCapacity)).map (·.ty) = some (.int .w64 .unsigned .size)

instance (p : Program) : Decidable (EntryShape p) := by
  unfold EntryShape
  split <;> infer_instance

/-- Program facts are positive completion evidence, never input assumptions. -/
def ProgramContract (p : Program) : Prop :=
  p.validate = .ok () ∧ EntryShape p ∧ p.entry.maxInput = 16777214 ∧ p.entry.paddingBytes = 64 ∧
  p.entry.paddingByte = 10 ∧ p.entry.levelCount = 5793 ∧ p.entry.levelStride = 16 ∧
  p.layout "u8" = .ok sourceLayout ∧ p.layout "Token" = .ok tokenLayout ∧
  p.layout "Refusal" = .ok refusalLayout ∧ p.layout "Level" = .ok levelLayout

instance (p : Program) : Decidable (ProgramContract p) := by
  unfold ProgramContract
  infer_instance

/-- Only caller-supplied input/storage facts occur in refinement's hypothesis. -/
def InputContract (p : Program) (a : EntryInput) (m : Mem) : Prop :=
  a.n ≤ p.entry.maxInput ∧ 2*a.n+1 ≤ a.tokenCapacity ∧ a.tokenCapacity < 2^53 ∧
  a.scratch.toNat + 2 * p.entry.levelCount * p.entry.levelStride ≤ 2^64 ∧
  utf8 ((List.range a.n).map (fun i => m (a.source + BitVec.ofNat 64 i))) = true ∧
  (∀ i, i < 64 → m (a.source + BitVec.ofNat 64 (a.n+i)) = 10) ∧
  (∀ r ∈ entryRegions p a, r.NoWrap ∧ r.alignment > 0 ∧ r.base.toNat % r.alignment = 0) ∧
  (∀ r ∈ entryRegions p a, ∀ s ∈ entryRegions p a, r ≠ s → r.Compatible s) ∧
  distinct ((entryRegions p a).map (·.name)) = true ∧
  poolsMatch p a m = true

theorem privateFrameRegion_mem (p : Program) (a : EntryInput) :
    privateFrameRegion p a ∈ entryRegions p a := by
  simp [entryRegions]

/-- Mutable frames cannot use the image/pool overlap exception. -/
theorem privateFrameRegion_disjoint (h : InputContract p a m)
    (hr : r ∈ entryRegions p a) (role : r.role ≠ .frames) :
    (privateFrameRegion p a).Disjoint r := by
  have ne : privateFrameRegion p a ≠ r := by
    intro eq
    exact role (congrArg Region.role eq.symm)
  rcases h.2.2.2.2.2.2.2.1 _ (privateFrameRegion_mem p a) r hr ne with hd | hi | hi
  · exact hd
  · exact False.elim (by have := hi.2.1; contradiction)
  · exact False.elim (by have := hi.2.2.1; contradiction)

/-- Outputs and scratch begin uninitialized even when their raw bytes happen to be zero. -/
def entryInitialized (p : Program) (a : EntryInput) (addr : Addr) : Bool :=
  (entryRegions p a).any fun r => !r.writable &&
    r.base.toNat ≤ addr.toNat && addr.toNat < r.base.toNat + r.bytes

def entryStart (p : Program) (a : EntryInput) (m : Mem) : EvalM Config :=
  startChecked p [(p.entry.logicalLength, .bits .w64 (BitVec.ofNat 64 a.n)),
    (p.entry.tokenCapacity, .bits .w64 (BitVec.ofNat 64 a.tokenCapacity))]
    (entryBuffers p a) m (entryInitialized p a)

structure Token where
  start : BitVec 32
  finish : BitVec 32
  line : BitVec 32
  colKind : BitVec 32
  deriving Repr, DecidableEq
structure Refusal where
  id : BitVec 32
  line : BitVec 32
  col : BitVec 32
  deriving Repr, DecidableEq

inductive Visible where
  | tokens (items : List Token)
  | refusals (items : List Refusal)
  deriving Repr, DecidableEq

structure Observation where
  ntok : Nat
  nref : Nat
  consumed : Nat
  visible : Visible
  deriving Repr, DecidableEq

def readToken (m : Mem) (base : Addr) (i : Nat) : Token :=
  let a := base + BitVec.ofNat 64 (16*i)
  ⟨m.readLE a 4, m.readLE (a+4) 4, m.readLE (a+8) 4, m.readLE (a+12) 4⟩
def readRefusal (m : Mem) (base : Addr) (i : Nat) : Refusal :=
  let a := base + BitVec.ofNat 64 (12*i)
  ⟨m.readLE a 4, m.readLE (a+4) 4, m.readLE (a+8) 4⟩

def observe (a : EntryInput) (m : Mem) (ntok nref consumed : Nat) : Observation :=
  ⟨ntok, nref, consumed,
    if nref = 0 then .tokens ((List.range ntok).map (readToken m a.tokens))
    else .refusals ((List.range nref).map (readRefusal m a.refusals))⟩

/-- Outputs start uninitialized. Every byte of the selected prefix must have
been written, even if its raw entry value happened to equal the desired output.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — initialized visible output.
-/
def observedInitialized (a : EntryInput) (initialized : Addr → Bool) (ntok nref : Nat) : Bool :=
  let (base, bytes) := if nref = 0 then (a.tokens, 16 * ntok) else (a.refusals, 12 * nref)
  (List.range bytes).all (fun i => initialized (base + BitVec.ofNat 64 i))

def observeChecked (a : EntryInput) (m : Mem) (initialized : Addr → Bool)
    (ntok nref consumed : Nat) : Option Observation :=
  if ntok ≤ a.tokenCapacity && nref ≤ 20 && consumed ≤ a.n &&
      observedInitialized a initialized ntok nref then
    some (observe a m ntok nref consumed)
  else none

/-- Only normally returned, initialized LexOut bundles yield an observation. -/
def observeResult (a : EntryInput) (r : Result) : Option Observation :=
  match r.outcome with
  | .returned [.bits .w64 ntok, .bits .w64 nref, .bits .w64 consumed] =>
    observeChecked a r.config.state.mem r.config.state.initialized ntok.toNat nref.toNat consumed.toNat
  | _ => none

/-- Region permission/extent and initialized reads are separate from trace equality. -/
def AccessAllowed (p : Program) (a : EntryInput) (s : State) (e : Access) : Prop :=
  ∃ r ∈ entryRegions p a, r.name = e.region ∧ r.role = e.role ∧ r.NoWrap ∧
    r.base.toNat ≤ e.addr.toNat ∧ e.addr.toNat + e.bytes ≤ r.base.toNat + r.bytes ∧
    (if e.write then r.writable = true ∧ r.role ≠ .source ∧ r.role ≠ .constant
     else ∀ i, i < e.bytes → s.initialized (e.addr + BitVec.ofNat 64 i) = true)

/-- A transition either leaves the log alone or appends one authorized access. -/
def SafeTransition (p : Program) (a : EntryInput) (s t : State) : Prop :=
  t.accesses = s.accesses ∨ ∃ e, t.accesses = e :: s.accesses ∧ AccessAllowed p a s e

def AccessSafe (p : Program) (a : EntryInput) : Nat → Config → Prop
  | 0, _ => True
  | n+1, c => match step p c with
    | .next t => SafeTransition p a c.state t.state ∧ AccessSafe p a n t
    | .halt _ t => SafeTransition p a c.state t.state

def ImmutablePreserved (p : Program) (a : EntryInput) (before after : Mem) : Prop :=
  ∀ r ∈ entryRegions p a, r.writable = false →
    ∀ addr, r.Contains addr → after addr = before addr

/-- Fixed internal convention: x0=source, x1=n, x2=tokens, x3=capacity,
x4=refusals, x5=scratch, x6=private frame area. Return x0/x1/x2 are counts.
All entry-region bytes agree, and writable storage starts uninitialized. -/
def MachineEntry (p : Program) (mem : σ → Mem) (initialized : σ → Addr → Bool)
    (reg : σ → Fin 31 → BitVec 64) (a : EntryInput) (m : Mem) (s : σ) : Prop :=
  (∀ r ∈ entryRegions p a, ∀ addr, r.Contains addr → mem s addr = m addr) ∧
  initialized s = entryInitialized p a ∧
  reg s 0 = a.source ∧ reg s 1 = BitVec.ofNat 64 a.n ∧ reg s 2 = a.tokens ∧
  reg s 3 = BitVec.ofNat 64 a.tokenCapacity ∧ reg s 4 = a.refusals ∧
  reg s 5 = a.scratch ∧ reg s 6 = a.frames

/-- An adapter supplies the *encoded* image's runner and separate machine obligations.
No equality of traces, private storage, instruction counts, or fuel is requested. -/
structure MachineModel (σ : Type) where
  words : List (BitVec 32)
  imagePlaced : List (BitVec 32) → EntryInput → σ → Prop
  run : Nat → σ → Option σ
  mem : σ → Mem
  initialized : σ → Addr → Bool
  reg : σ → Fin 31 → BitVec 64
  /-- Structural register/ghost coverage only. Combined non-vacuity of image,
  caller memory and artifact entry is FragmentV1Machine.Coverage. -/
  entryCoverage : ∀ p a m, InputContract p a m → ∃ s, MachineEntry p mem initialized reg a m s
  normalReturn : σ → Prop
  dataSafe : EntryInput → Nat → σ → Prop
  fetchedPCsValid : Nat → σ → Prop
  externalReturnOnlyAtCompletion : Nat → σ → Prop
  spConstant : Nat → σ → Prop
  linkRestored : σ → σ → Prop
  immutablePreserved : EntryInput → σ → σ → Prop

/-- Shared observation reads actual machine memory and result registers. -/
def MachineModel.observation (machine : MachineModel σ) (a : EntryInput) (s : σ) : Option Observation :=
  observeChecked a (machine.mem s) (machine.initialized s)
    (machine.reg s 0).toNat (machine.reg s 1).toNat (machine.reg s 2).toNat

/-- Pointwise relation: independent finite budgets; completion and safety are conjuncts. -/
def RefinesAt (p : Program) (machine : MachineModel σ) (a : EntryInput)
    (ir : Config) (initial : σ) : Prop :=
  a.imageBytes = 4 * machine.words.length ∧ machine.imagePlaced machine.words a initial ∧
  ∃ irFuel machineFuel irResult machineResult observation,
    run p irFuel ir = irResult ∧ observeResult a irResult = some observation ∧
    machine.run machineFuel initial = some machineResult ∧ machine.normalReturn machineResult ∧
    machine.observation a machineResult = some observation ∧
    AccessSafe p a irFuel ir ∧ ImmutablePreserved p a ir.state.mem irResult.config.state.mem ∧
    machine.dataSafe a machineFuel initial ∧ machine.fetchedPCsValid machineFuel initial ∧
    machine.externalReturnOnlyAtCompletion machineFuel initial ∧
    machine.spConstant machineFuel initial ∧ machine.linkRestored initial machineResult ∧
    machine.immutablePreserved a initial machineResult

-- The artifact-bound Refines package lives in FragmentV1Machine.

end Validator.Showcase.FragmentV1
