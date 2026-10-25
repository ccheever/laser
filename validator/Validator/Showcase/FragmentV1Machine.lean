import Validator.Showcase.LexerS3
import Validator.Lower.AccessTrace

/-!
[inferred] (orchestrator) The concrete encoded machine and repaired S3 boundary.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — actual fetch/decode, ghosts and universal entries.
-/
namespace Validator.Showcase.FragmentV1
namespace FragmentV1Machine

structure PoolOffset where
  name : Name
  offset : Nat
  bytes : Nat
  deriving Repr, DecidableEq

structure Artifact where
  words : List (BitVec 32)
  entryOffset : Nat
  /-- One bit per word; false includes literal pools and padding. -/
  codeBitmap : List Bool
  poolOffsets : List PoolOffset
  deriving Repr

structure Snapshot where
  machine : Arm64.State
  input : EntryInput
  regions : List Region

structure State where
  machine : Arm64.State
  initialized : Addr → Bool
  entry : Snapshot

/-- Caller bytes are never silently initialized by the ghost lift. -/
def lift (p : Program) (a : EntryInput) (s : Arm64.State) : State :=
  ⟨s, entryInitialized p a, ⟨s, a, entryRegions p a⟩⟩

def written (i : Arm64.Instr) (s : Arm64.State) (addr : Addr) : Bool :=
  (Arm64.Conformance.stores i s).any fun (base, bytes) =>
    (List.range bytes).any fun k => addr == base + BitVec.ofNat 64 k

/-- The machine result is Arm64.step; decoding is repeated only to update ghosts. -/
def step (s : State) : Option State := do
  let t ← Arm64.step s.machine
  let i ← Arm64.decode (s.machine.mem.readLE s.machine.pc 4)
  return ⟨t, fun addr => s.initialized addr || written i s.machine addr, s.entry⟩

def run : Nat → State → Option State
  | 0, s => some s
  | n+1, s => do run n (← step s)

@[simp] theorem step_projection (s : State) :
    (step s).map State.machine = Arm64.step s.machine := by
  cases hd : Arm64.decode (s.machine.mem.readLE s.machine.pc 4) <;>
    simp [step, Arm64.step, hd]

theorem run_projection (k : Nat) (s : State) :
    (run k s).map State.machine = Arm64.run k s.machine := by
  induction k generalizing s with
  | zero => rfl
  | succ k ih =>
    cases hs : step s with
    | none =>
      have hp := step_projection s
      simp only [hs, Option.map_none] at hp
      simp [run, hs, Arm64.run, ← hp]
    | some t =>
      have hp := step_projection s
      simp only [hs, Option.map_some] at hp
      simpa [run, hs, Arm64.run, ← hp] using ih t

/-- Includes EVERY image word, even nonfetchable pool and padding words. -/
def Placed (words : List (BitVec 32)) (base : Addr) (m : Mem) : Prop :=
  ∀ j (hj : j < words.length), m.readLE (base + BitVec.ofNat 64 (4*j)) 4 = words[j]

def InsideImage (words : List (BitVec 32)) (base pc : Addr) : Prop :=
  base.toNat ≤ pc.toNat ∧ pc.toNat < base.toNat + 4*words.length

def CodePC (words : List (BitVec 32)) (bitmap : List Bool) (base pc : Addr) : Prop :=
  pc.toNat % 4 = 0 ∧ InsideImage words base pc ∧
    bitmap[(pc.toNat - base.toNat)/4]? = some true

def AccessAllowed (s : State) (e : Lower.Access) : Prop :=
  e.addr.toNat + e.bytes ≤ 2^64 ∧
  ∃ r ∈ s.entry.regions, r.NoWrap ∧ r.base.toNat ≤ e.addr.toNat ∧
    e.addr.toNat + e.bytes ≤ r.base.toNat + r.bytes ∧
    (if e.load then ∀ i, i < e.bytes → s.initialized (e.addr + BitVec.ofNat 64 i) = true
     else r.writable = true ∧ r.role ≠ .source ∧ r.role ≠ .constant)

def DataSafe (a : EntryInput) (fuel : Nat) (s : State) : Prop :=
  s.entry.input = a ∧ ∀ k, k < fuel → ∀ t, run k s = some t →
    ∀ i, Arm64.decode (t.machine.mem.readLE t.machine.pc 4) = some i →
    ∀ e ∈ Lower.accesses i t.machine, AccessAllowed t e

def FetchedPCsValid (words : List (BitVec 32)) (bitmap : List Bool)
    (fuel : Nat) (s : State) : Prop :=
  ∀ k, k < fuel → ∀ t, Arm64.run k s.machine = some t →
    CodePC words bitmap s.entry.input.imageBase t.pc

def ExternalReturnOnlyAtCompletion (words : List (BitVec 32)) (fuel : Nat) (s : State) : Prop :=
  ∀ k, k ≤ fuel → ∀ t, Arm64.run k s.machine = some t →
    (k < fuel → InsideImage words s.entry.input.imageBase t.pc) ∧
    (k = fuel → t.pc = s.entry.machine.x 30 ∧
      t.pc.toNat % 4 = 0 ∧ ¬ InsideImage words s.entry.input.imageBase t.pc)

def SPConstant (fuel : Nat) (s : State) : Prop :=
  ∀ k, k ≤ fuel → ∀ t, Arm64.run k s.machine = some t → t.sp = s.machine.sp

def Immutable (s t : State) : Prop :=
  ∀ r ∈ s.entry.regions, r.writable = false →
    ∀ addr, r.Contains addr → t.machine.mem addr = s.machine.mem addr

/-- Apple ABI: full vectors, reserved x18, callee saves, SP and original LR. -/
def ABIFrame (s t : Arm64.State) : Prop :=
  t.sp = s.sp ∧ t.x 30 = s.x 30 ∧ t.x 18 = s.x 18 ∧
    (∀ r : Fin 31, 19 ≤ r.val → r.val ≤ 29 → t.x r = s.x r) ∧
    (∀ r : Fin 32, 8 ≤ r.val → r.val < 16 → t.v r = s.v r)

def entryRaw (a : EntryInput) (m : Mem) : Arm64.State :=
  { mem := m, x := fun r =>
      if r = 0 then a.source else if r = 1 then BitVec.ofNat 64 a.n
      else if r = 2 then a.tokens else if r = 3 then BitVec.ofNat 64 a.tokenCapacity
      else if r = 4 then a.refusals else if r = 5 then a.scratch
      else if r = 6 then a.frames else 0 }

theorem entryCoverage (p : Program) (a : EntryInput) (m : Mem) :
    ∃ s : State, MachineEntry p (·.machine.mem) (·.initialized) (·.machine.x) a m s := by
  refine ⟨lift p a (entryRaw a m), ?_⟩
  exact ⟨by intros; rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl⟩

/-- Its only constructor parameters are concrete image data. -/
def model (words : List (BitVec 32)) (_entryOffset : Nat) (codeBitmap : List Bool)
    (_poolOffsets : List PoolOffset) : MachineModel State where
  words := words
  imagePlaced := fun ws a s => Placed ws a.imageBase s.machine.mem
  run := run
  mem := fun s => s.machine.mem
  initialized := State.initialized
  reg := fun s => s.machine.x
  entryCoverage := fun p a m _ => entryCoverage p a m
  normalReturn := fun s => s.machine.pc = s.entry.machine.x 30
  dataSafe := DataSafe
  fetchedPCsValid := FetchedPCsValid words codeBitmap
  externalReturnOnlyAtCompletion := ExternalReturnOnlyAtCompletion words
  spConstant := SPConstant
  linkRestored := fun s t => t.machine.x 30 = s.machine.x 30
  immutablePreserved := fun _ => Immutable

def Artifact.model (image : Artifact) : MachineModel State :=
  FragmentV1Machine.model image.words image.entryOffset image.codeBitmap image.poolOffsets

/-- Pure image metadata, independent of execution and lexical content. -/
def Compatible (image : Artifact) (p : Program) : Prop :=
  0 < image.words.length ∧ 4*image.words.length ≤ 2^32 ∧
  image.codeBitmap.length = image.words.length ∧ image.entryOffset % 4 = 0 ∧
  image.codeBitmap[image.entryOffset/4]? = some true ∧
  image.poolOffsets.map (·.name) = p.constants.map (·.name) ∧
  ∀ pool ∈ p.constants, ∃ off ∈ image.poolOffsets, off.name = pool.name ∧
    off.bytes = pool.bytes.length ∧ off.offset + off.bytes ≤ 4*image.words.length ∧
    pool.alignment > 0 ∧ off.offset % pool.alignment = 0 ∧
    ∀ j, j < pool.bytes.length →
      (image.words[ (off.offset+j)/4 ]?.getD 0).extractLsb'
        (8*((off.offset+j)%4)) 8 = pool.bytes[j]!

structure ArtifactEntryFor (p : Program) (image : Artifact) (a : EntryInput) (s : State) : Prop where
  extent : a.imageBytes = 4*image.words.length
  pools : a.pools = image.poolOffsets.map (fun pool =>
    ⟨pool.name, a.imageBase + BitVec.ofNat 64 pool.offset⟩)
  placed : Placed image.words a.imageBase s.machine.mem
  aligned : a.imageBase.toNat % 4 = 0
  noWrap : a.imageBase.toNat + a.imageBytes ≤ 2^64
  entryInCode : CodePC image.words image.codeBitmap a.imageBase s.machine.pc
  pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 image.entryOffset
  returnAligned : (s.machine.x 30).toNat % 4 = 0
  returnOutside : ¬ InsideImage image.words a.imageBase (s.machine.x 30)
  frameAligned : a.frames.toNat % 16 = 0
  frameNoWrap : a.frames.toNat + p.entry.frameBytes ≤ 2^64
  frameDisjoint : ∀ r ∈ entryRegions p a, r.role ≠ .frames →
    (Region.mk p.entry.frameArea .frames a.frames p.entry.frameBytes 16 true).Disjoint r
  canonical : s = lift p a s.machine

abbrev ArtifactEntry := ArtifactEntryFor lexerS3

/-- Existing caller clauses, with image and pool placement left to the overlay. -/
def CallerValid (p : Program) (a : EntryInput) (m : Mem) : Prop :=
  a.n ≤ p.entry.maxInput ∧ 2*a.n+1 ≤ a.tokenCapacity ∧ a.tokenCapacity < 2^53 ∧
  a.scratch.toNat + 2*p.entry.levelCount*p.entry.levelStride ≤ 2^64 ∧
  utf8 ((List.range a.n).map (fun i => m (a.source + BitVec.ofNat 64 i))) = true ∧
  (∀ i, i < 64 → m (a.source + BitVec.ofNat 64 (a.n+i)) = 10) ∧
  (∀ r ∈ (entryRegions p a).take 5,
    r.NoWrap ∧ r.alignment > 0 ∧ r.base.toNat % r.alignment = 0) ∧
  (∀ r ∈ (entryRegions p a).take 5, ∀ t ∈ (entryRegions p a).take 5,
    r ≠ t → r.Disjoint t) ∧
  distinct (((entryRegions p a).take 5).map (·.name)) = true

def SameCaller (p : Program) (a b : EntryInput) (m n : Mem) : Prop :=
  a.source = b.source ∧ a.tokens = b.tokens ∧ a.refusals = b.refusals ∧
  a.scratch = b.scratch ∧ a.n = b.n ∧ a.tokenCapacity = b.tokenCapacity ∧
  ∀ r ∈ (entryRegions p a).take 5, ∀ addr, r.Contains addr → n addr = m addr

/-- Placement overlays every word and preserves all arbitrary caller storage. -/
def Overlay (image : Artifact) (base : Addr) (m : Mem) : Mem := fun addr =>
  if base.toNat ≤ addr.toNat ∧ addr.toNat < base.toNat + 4*image.words.length then
    let offset := addr.toNat - base.toNat
    (image.words[offset/4]?.getD 0).extractLsb' (8*(offset%4)) 8
  else m addr

/-- Universal combined coverage, including already placed caller storage. -/
def Coverage (p : Program) (image : Artifact) : Prop :=
  (∀ caller m, CallerValid p caller m →
    ∃ a initial, SameCaller p caller a m initial.machine.mem ∧
      initial.machine.mem = Overlay image a.imageBase m ∧
      InputContract p a initial.machine.mem ∧
      MachineEntry p image.model.mem image.model.initialized image.model.reg
        a initial.machine.mem initial ∧ ArtifactEntryFor p image a initial) ∧
  (∀ n, n ≤ p.entry.maxInput → ∀ bytes : List Byte,
    bytes.length = n → utf8 bytes = true →
    ∃ a m initial, a.n = n ∧
      (∀ j, j < n → m (a.source + BitVec.ofNat 64 j) = bytes[j]!) ∧
      InputContract p a m ∧
      MachineEntry p image.model.mem image.model.initialized image.model.reg a m initial ∧
      ArtifactEntryFor p image a initial)

/-- Phase 2, A: no execution premise; arbitrary writable bytes are retained. -/
theorem universal_coverage (image : Artifact) (h : Compatible image lexerS3) :
    Coverage lexerS3 image := by
  sorry

#print axioms run_projection
end FragmentV1Machine

/-- The repaired package uses the fixed concrete model and artifact entry. -/
def Refines (p : Program) (image : FragmentV1Machine.Artifact) : Prop :=
  ProgramContract p ∧ FragmentV1Machine.Coverage p image ∧
  ∀ a m initial, InputContract p a m →
    MachineEntry p image.model.mem image.model.initialized image.model.reg a m initial →
    FragmentV1Machine.ArtifactEntryFor p image a initial →
    ∃ ir, entryStart p a m = .ok ir ∧ RefinesAt p image.model a ir initial

end Validator.Showcase.FragmentV1
