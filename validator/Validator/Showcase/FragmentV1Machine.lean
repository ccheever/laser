import Validator.Showcase.LexerS3
import Validator.Lower.AccessTrace

/-!
[inferred] (orchestrator) The concrete encoded machine and repaired S3 boundary.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — actual fetch/decode, ghosts and universal entries.
-/
namespace Validator.Showcase.FragmentV1
namespace FragmentV1Machine

set_option maxRecDepth 65536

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

/-- Reserved registers and full callee-saved vectors stay fixed at every prefix;
x19–x28 may be saved and restored and are checked by ABIFrame on completion. -/
def ReservedConstant (fuel : Nat) (s : State) : Prop :=
  ∀ k, k ≤ fuel → ∀ t, Arm64.run k s.machine = some t →
    t.x 18 = s.machine.x 18 ∧ t.x 29 = s.machine.x 29 ∧
    ∀ r : Fin 32, 8 ≤ r.val → r.val < 16 → t.v r = s.machine.v r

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

/-- Machine-side laws shared with the lowerer's ImagePlacement. All offsets
are natural byte offsets; pools and padding are outside the fetchable prefix.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — bind fetch validity to image structure.
-/
structure PlacementLaws (image : Artifact) (codeWords : Nat) : Prop where
  codeNonempty : 0 < codeWords
  codeBound : codeWords ≤ image.words.length
  bitmap : ∀ j, j < image.words.length →
    image.codeBitmap[j]? = some (decide (j < codeWords))
  pools : ∀ off ∈ image.poolOffsets,
    4*codeWords ≤ off.offset ∧ off.offset < 4*image.words.length ∧
    off.offset + off.bytes ≤ 4*image.words.length
  disjoint : image.poolOffsets.Pairwise (fun a b =>
    a.offset + a.bytes ≤ b.offset ∨ b.offset + b.bytes ≤ a.offset)

/-- Each offset describes the corresponding declaration, including every byte;
The zip below prevents same-name offsets from sharing an unchecked witness. -/
def PoolBytes (image : Artifact) (off : PoolOffset) (pool : Constant) : Prop :=
  off.name = pool.name ∧ off.bytes = pool.bytes.length ∧
  off.offset + off.bytes ≤ 4*image.words.length ∧
  pool.alignment > 0 ∧ off.offset % pool.alignment = 0 ∧
  ∀ j, j < pool.bytes.length →
    (image.words[(off.offset+j)/4]?.getD 0).extractLsb'
      (8*((off.offset+j)%4)) 8 = pool.bytes[j]!

/-- Pure image metadata, independent of execution and lexical content. -/
def Compatible (image : Artifact) (p : Program) : Prop :=
  0 < image.words.length ∧ 4*image.words.length ≤ 2^32 ∧
  image.codeBitmap.length = image.words.length ∧ image.entryOffset % 4 = 0 ∧
  image.codeBitmap[image.entryOffset/4]? = some true ∧
  image.poolOffsets.map (·.name) = p.constants.map (·.name) ∧
  (∀ pair ∈ image.poolOffsets.zip p.constants, PoolBytes image pair.1 pair.2) ∧
  ∃ codeWords, PlacementLaws image codeWords

theorem Compatible.placement (h : Compatible image p) :
    ∃ codeWords, PlacementLaws image codeWords := h.2.2.2.2.2.2.2

/-- Bitmap validity now implies membership in the actual code prefix. -/
theorem PlacementLaws.codePC (h : PlacementLaws image codeWords)
    (pc : CodePC image.words image.codeBitmap base addr) :
    (addr.toNat - base.toNat)/4 < codeWords := by
  have bound : (addr.toNat - base.toNat)/4 < image.words.length := by
    have := pc.2.1
    unfold InsideImage at this
    omega
  have bit := pc.2.2
  rw [h.bitmap _ bound] at bit
  exact of_decide_eq_true (Option.some.inj bit)

structure ArtifactEntryFor (p : Program) (image : Artifact) (a : EntryInput) (s : State) : Prop where
  compatible : Compatible image p
  extent : a.imageBytes = 4*image.words.length
  pools : a.pools = image.poolOffsets.map (fun pool =>
    ⟨pool.name, a.imageBase + BitVec.ofNat 64 pool.offset⟩)
  placed : Placed image.words a.imageBase s.machine.mem
  aligned : a.imageBase.toNat % 4 = 0
  /-- Together with Compatible's aligned offsets, aligns every actual pool. -/
  poolBaseAligned : ∀ pool ∈ p.constants, a.imageBase.toNat % pool.alignment = 0
  noWrap : a.imageBase.toNat + a.imageBytes ≤ 2^64
  entryInCode : CodePC image.words image.codeBitmap a.imageBase s.machine.pc
  pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 image.entryOffset
  returnAligned : (s.machine.x 30).toNat % 4 = 0
  returnOutside : ¬ InsideImage image.words a.imageBase (s.machine.x 30)
  frameAligned : a.frames.toNat % 16 = 0
  frameNoWrap : (privateFrameRegion p a).NoWrap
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

private theorem missing_slot (xs : List Nat) (hlen : xs.length < 6) :
    ∃ i, i < 6 ∧ i ∉ xs := by
  classical
  apply Classical.byContradiction
  intro h
  have sub : List.range 6 ⊆ xs := by
    intro i hi
    have := List.mem_range.mp hi
    exact Classical.byContradiction (fun hn => h ⟨i, this, hn⟩)
  have := (List.nodup_range (n := 6)).length_le_of_subset sub
  simp only [List.length_range] at this
  omega

/-- Six separated slots suffice for the five public regions. Their endpoints
identify at most one intersected slot each, including callers near 2^64. -/
private theorem fresh_slot (rs : List Region) (hlen : rs.length = 5)
    (small : ∀ r ∈ rs, r.bytes ≤ 2^57) :
    ∃ base : Nat, base % 16 = 0 ∧ base + 2^33 < 2^64 ∧
      ∀ r ∈ rs, base + 2^33 ≤ r.base.toNat ∨ r.base.toNat + r.bytes ≤ base := by
  obtain ⟨i, hi, missing⟩ := missing_slot
    (rs.map (fun r => (r.base.toNat + r.bytes) / 2^58)) (by simp [hlen])
  refine ⟨i * 2^58, by omega, by omega, ?_⟩
  intro r hr
  have hb := small r hr
  have hn : (r.base.toNat + r.bytes) / 2^58 ≠ i := by
    intro he
    apply missing
    exact List.mem_map.mpr ⟨r, hr, he⟩
  omega

private theorem addr_add (base : Addr) (offset : Nat)
    (h : base.toNat + offset < 2^64) :
    (base + BitVec.ofNat 64 offset).toNat = base.toNat + offset := by
  simp only [BitVec.toNat_add, BitVec.toNat_ofNat]
  omega

/-- Natural offset bounds plus the mapped image's nonwrap law also prevent a
pool pointer from wrapping, including for a zero-byte pool. -/
theorem ArtifactEntryFor.pool_noWrap (h : ArtifactEntryFor p image a s)
    (off : PoolOffset) (member : off ∈ image.poolOffsets) :
    (a.imageBase + BitVec.ofNat 64 off.offset).toNat = a.imageBase.toNat + off.offset ∧
    (a.imageBase + BitVec.ofNat 64 off.offset).toNat + off.bytes ≤ 2^64 := by
  obtain ⟨_, placement⟩ := h.compatible.placement
  have range := placement.pools off member
  have nowrap := h.noWrap
  rw [h.extent] at nowrap
  have address := addr_add a.imageBase off.offset (by omega)
  exact ⟨address, by rw [address]; omega⟩

private abbrev publicRegions (a : EntryInput) : List Region :=
  (entryRegions lexerS3 a).take 5

private def threshold : Constant := LaserFragment.program.constants[0]

private theorem constants_eq : lexerS3.constants = [threshold] := by rfl

private theorem public_eq (a : EntryInput) : publicRegions a =
    [⟨"b", .source, a.source, a.n+64, 1, false⟩,
     ⟨"toks", .tokens, a.tokens, a.tokenCapacity*16, 4, true⟩,
     ⟨"refs", .refusals, a.refusals, 240, 4, true⟩,
     ⟨"levels", .levels, a.scratch, 92688, 8, true⟩,
     ⟨"saved", .saved, a.scratch + BitVec.ofNat 64 92688, 92688, 8, true⟩] := by rfl

private theorem pool_shape (image : Artifact) (h : Compatible image lexerS3) :
    ∃ off, image.poolOffsets = [off] ∧ off.name = "$threshold" ∧
      off.bytes = threshold.bytes.length ∧ off.offset + off.bytes ≤ 4*image.words.length ∧
      ∀ j, j < threshold.bytes.length →
        (image.words[(off.offset+j)/4]?.getD 0).extractLsb'
          (8*((off.offset+j)%4)) 8 = threshold.bytes[j]! := by
  have names := h.2.2.2.2.2.1
  rw [constants_eq] at names
  have len := congrArg List.length names
  simp only [List.length_map, List.length_cons, List.length_nil] at len
  obtain ⟨off, hoff⟩ := List.length_eq_one_iff.mp len
  refine ⟨off, hoff, ?_⟩
  have hn : off.name = "$threshold" := by
    rw [hoff] at names
    change [off.name] = [threshold.name] at names
    exact (List.cons.inj names).1
  have bytes := h.2.2.2.2.2.2.1 (off, threshold)
    (by rw [hoff, constants_eq]; exact List.mem_singleton_self _)
  exact ⟨hn, bytes.2.1, bytes.2.2.1, bytes.2.2.2.2.2⟩

theorem overlay_byte (image : Artifact) (base : Addr) (m : Mem) (k : Nat)
    (hk : k < 4*image.words.length) (hw : base.toNat + 4*image.words.length ≤ 2^64) :
    Overlay image base m (base + BitVec.ofNat 64 k) =
      (image.words[k/4]?.getD 0).extractLsb' (8*(k%4)) 8 := by
  have ha := addr_add base k (by omega)
  simp [Overlay, ha, show base.toNat ≤ base.toNat + k by omega,
    show base.toNat + k < base.toNat + 4*image.words.length by omega]

theorem overlay_preserves (image : Artifact) (base : Addr) (m : Mem) (r : Region)
    (disjoint : base.toNat + 4*image.words.length ≤ r.base.toNat ∨
      r.base.toNat + r.bytes ≤ base.toNat) (addr : Addr) (inside : r.Contains addr) :
    Overlay image base m addr = m addr := by
  unfold Overlay
  rw [ite_eq_right]
  unfold Region.Contains at inside
  omega

theorem overlay_placed (image : Artifact) (base : Addr) (m : Mem)
    (hw : base.toNat + 4*image.words.length ≤ 2^64) :
    Placed image.words base (Overlay image base m) := by
  intro j hj
  have hb (i : Nat) (hi : i < 4) := overlay_byte image base m (4*j+i) (by omega) hw
  have he (i : Nat) (hi : i < 4) :
      Overlay image base m (base + BitVec.ofNat 64 (4*j+i)) =
        image.words[j].extractLsb' (8*i) 8 := by
    simpa [show (4*j+i)/4 = j by omega, show (4*j+i)%4 = i by omega,
      List.getElem?_eq_getElem hj] using hb i hi
  have h0 := he 0 (by decide)
  have h1 := he 1 (by decide)
  have h2 := he 2 (by decide)
  have h3 := he 3 (by decide)
  simp only [Nat.add_zero] at h0
  simp only [Mem.readLE, BitVec.cast_eq, BitVec.ofNat_eq_ofNat]
  simp only [BitVec.ofNat_add, ← BitVec.add_assoc] at h1 h2 h3
  rw [h0, h1]
  have a2 : base + BitVec.ofNat 64 (4*j) + 1#64 + 1#64 = base + BitVec.ofNat 64 (4*j) + 2#64 := by simp only [BitVec.add_assoc]; rfl
  have a3 : base + BitVec.ofNat 64 (4*j) + 1#64 + 1#64 + 1#64 = base + BitVec.ofNat 64 (4*j) + 3#64 := by simp only [BitVec.add_assoc]; rfl
  rw [a3, a2, h2, h3]
  simp only [BitVec.zero_width_append, BitVec.cast_eq, Nat.reduceMul]
  rw [BitVec.extractLsb'_append_extractLsb'_eq_extractLsb' (show 24 = 16+8 from rfl)]
  rw [BitVec.extractLsb'_append_extractLsb'_eq_extractLsb' (show 16 = 8+8 from rfl)]
  rw [BitVec.extractLsb'_append_extractLsb'_eq_extractLsb' (show 8 = 0+8 from rfl)]
  exact BitVec.extractLsb'_eq_self

private def placedInput (image : Artifact) (caller : EntryInput) (base : Nat) : EntryInput :=
  { caller with
    imageBase := BitVec.ofNat 64 base
    imageBytes := 4*image.words.length
    -- Constant first: projecting this record must not unfold 2^32 Nat.add successors.
    frames := BitVec.ofNat 64 (2^32 + base)
    pools := image.poolOffsets.map (fun off => ⟨off.name, BitVec.ofNat 64 base + BitVec.ofNat 64 off.offset⟩) }

private theorem placed_public (image : Artifact) (caller : EntryInput) (base : Nat) :
    publicRegions (placedInput image caller base) = publicRegions caller := by
  rfl

private theorem placed_regions (image : Artifact) (caller : EntryInput) (base : Nat)
    (off : PoolOffset) (hoff : image.poolOffsets = [off]) (hn : off.name = "$threshold") :
    entryRegions lexerS3 (placedInput image caller base) = publicRegions caller ++
      [⟨"$frames", .frames, BitVec.ofNat 64 (2^32+base), 25904, 8, true⟩,
       ⟨"$image", .constant, BitVec.ofNat 64 base, 4*image.words.length, 4, false⟩,
       ⟨"$threshold", .constant, BitVec.ofNat 64 base + BitVec.ofNat 64 off.offset,
         threshold.bytes.length, 1, false⟩] := by
  simp only [entryRegions, poolRegions, placedInput, hoff, List.map_cons, List.map_nil]
  rw [public_eq]
  change _ ++ _ = _
  simp only [hn]
  rfl

private theorem coverage_at (image : Artifact) (hi : Compatible image lexerS3)
    (caller : EntryInput) (m : Mem) (hc : CallerValid lexerS3 caller m)
    (base : Nat) (halign : base % 16 = 0) (hbound : base + 2^33 < 2^64)
    (gap : ∀ r ∈ publicRegions caller,
      base + 2^33 ≤ r.base.toNat ∨ r.base.toNat + r.bytes ≤ base) :
    ∃ a initial, SameCaller lexerS3 caller a m initial.machine.mem ∧
      initial.machine.mem = Overlay image a.imageBase m ∧
      InputContract lexerS3 a initial.machine.mem ∧
      MachineEntry lexerS3 image.model.mem image.model.initialized image.model.reg
        a initial.machine.mem initial ∧ ArtifactEntry image a initial := by
  obtain ⟨off, hoff, hn, hb, hpool, hbytes⟩ := pool_shape image hi
  let a := placedInput image caller base
  let m' := Overlay image a.imageBase m
  have hsize := hi.2.1
  have bnat : (BitVec.ofNat 64 base).toNat = base := by simp; omega
  have fnat : (BitVec.ofNat 64 (2^32+base)).toNat = 2^32+base := by simp; omega
  have pnat : (BitVec.ofNat 64 base + BitVec.ofNat 64 off.offset).toNat = base+off.offset := by
    rw [addr_add, bnat] <;> omega
  have preserve : ∀ r ∈ publicRegions caller, ∀ addr, r.Contains addr → m' addr = m addr := by
    intro r hr addr ha
    apply overlay_preserves image a.imageBase m r _ addr ha
    change (BitVec.ofNat 64 base).toNat + 4*image.words.length ≤ r.base.toNat ∨
      r.base.toNat + r.bytes ≤ (BitVec.ofNat 64 base).toNat
    rw [bnat]
    have := gap r hr
    omega
  have hregions := placed_regions image caller base off hoff hn
  change entryRegions lexerS3 a = _ at hregions
  have hw : a.imageBase.toNat + 4*image.words.length ≤ 2^64 := by
    change (BitVec.ofNat 64 base).toNat + 4*image.words.length ≤ 2^64
    rw [bnat]; omega
  have hsource (j : Nat) (hj : j < caller.n+64) :
      m' (caller.source + BitVec.ofNat 64 j) = m (caller.source + BitVec.ofNat 64 j) := by
    apply preserve ⟨"b", .source, caller.source, caller.n+64, 1, false⟩
      (by rw [public_eq]; simp)
    have hs := hc.2.2.2.2.2.2.1 ⟨"b", .source, caller.source, caller.n+64, 1, false⟩
      (by change _ ∈ publicRegions caller; rw [public_eq]; simp)
    have ha := addr_add caller.source j (by have := hs.1; unfold Region.NoWrap at this; dsimp at this; omega)
    change caller.source.toNat ≤ _ ∧ _ < caller.source.toNat + (caller.n+64)
    rw [ha]; omega
  have poolView :
      (Region.mk "$image" .constant (BitVec.ofNat 64 base) (4*image.words.length) 4 false).ImagePool
        ⟨"$threshold", .constant, BitVec.ofNat 64 base + BitVec.ofNat 64 off.offset,
          threshold.bytes.length, 1, false⟩ := by
    refine ⟨rfl, rfl, rfl, rfl, rfl, ?_, ?_⟩
    · change (BitVec.ofNat 64 base).toNat ≤
        (BitVec.ofNat 64 base + BitVec.ofNat 64 off.offset).toNat
      rw [bnat, pnat]; omega
    · change (BitVec.ofNat 64 base + BitVec.ofNat 64 off.offset).toNat + threshold.bytes.length ≤
        (BitVec.ofNat 64 base).toNat + 4*image.words.length
      rw [bnat, pnat]; omega
  have input : InputContract lexerS3 a m' := by
    refine ⟨hc.1, hc.2.1, hc.2.2.1, hc.2.2.2.1, ?_, ?_, ?_, ?_, ?_, ?_⟩
    · have eq : (List.range a.n).map (fun i => m' (a.source + BitVec.ofNat 64 i)) =
          (List.range caller.n).map (fun i => m (caller.source + BitVec.ofNat 64 i)) := by
        change (List.range caller.n).map (fun i => m' (caller.source + BitVec.ofNat 64 i)) = _
        apply List.map_congr_left
        intro i hi
        exact hsource i (by have := List.mem_range.mp hi; change i < caller.n at this; omega)
      rw [eq]; exact hc.2.2.2.2.1
    · intro i hi
      change m' (caller.source + BitVec.ofNat 64 (caller.n+i)) = 10
      rw [hsource _ (by omega)]
      exact hc.2.2.2.2.2.1 i hi
    · intro r hr
      rw [hregions, List.mem_append] at hr
      rcases hr with hr | hr
      · exact hc.2.2.2.2.2.2.1 r hr
      · simp only [List.mem_cons, List.not_mem_nil, or_false] at hr
        rcases hr with rfl | rfl | rfl <;>
          simp only [Region.NoWrap, fnat, bnat, pnat] <;> omega
    · intro r hr t ht hne
      rw [hregions, List.mem_append] at hr ht
      have pd := hc.2.2.2.2.2.2.2.1
      rcases hr with hr | hr <;> rcases ht with ht | ht
      · exact Or.inl (pd r hr t ht hne)
      · have hg := gap r hr
        simp only [List.mem_cons, List.not_mem_nil, or_false] at ht
        rcases ht with rfl | rfl | rfl <;> apply Or.inl <;>
          simp only [Region.Disjoint, fnat, bnat, pnat] <;> omega
      · have hg := gap t ht
        simp only [List.mem_cons, List.not_mem_nil, or_false] at hr
        rcases hr with rfl | rfl | rfl <;> apply Or.inl <;>
          simp only [Region.Disjoint, fnat, bnat, pnat] <;> omega
      · simp only [List.mem_cons, List.not_mem_nil, or_false] at hr ht
        rcases hr with rfl | rfl | rfl <;> rcases ht with rfl | rfl | rfl
        all_goals first
          | exact False.elim (hne rfl)
          | exact Or.inl (by simp only [Region.Disjoint, fnat, bnat, pnat]; omega)
          | exact Or.inr (Or.inl poolView)
          | exact Or.inr (Or.inr poolView)
    · rw [hregions, public_eq]
      change distinct ["b", "toks", "refs", "levels", "saved", "$frames", "$image", "$threshold"] = true
      decide
    · simp only [poolsMatch, constants_eq]
      change (distinct (a.pools.map (·.name)) &&
        [threshold].all (fun pool => match a.pools.find? (·.name == pool.name) with
          | none => false
          | some placement => pool.bytes.zipIdx.all (fun (byte, i) =>
            m' (placement.base + BitVec.ofNat 64 i) == byte))) = true
      have pools : a.pools = [⟨"$threshold", a.imageBase + BitVec.ofNat 64 off.offset⟩] := by
        simp [a, placedInput, hoff, hn]
      rw [pools]
      have thresholdName : threshold.name = "$threshold" := rfl
      simp only [thresholdName, List.map_cons, List.map_nil, distinct, List.eraseDups_cons,
        List.length_cons, List.length_nil, beq_self_eq_true, List.all_cons, List.all_nil,
        List.find?_cons, List.find?_nil, Bool.and_true]
      apply List.all_eq_true.mpr
      intro pair hp
      rcases pair with ⟨byte, j⟩
      obtain ⟨hj, he⟩ := List.mem_zipIdx' hp
      apply beq_iff_eq.mpr
      change m' (a.imageBase + BitVec.ofNat 64 off.offset + BitVec.ofNat 64 j) = byte
      rw [show a.imageBase + BitVec.ofNat 64 off.offset + BitVec.ofNat 64 j =
        a.imageBase + BitVec.ofNat 64 (off.offset+j) by simp [BitVec.ofNat_add, BitVec.add_assoc]]
      dsimp only [m']
      rw [overlay_byte image a.imageBase m (off.offset+j) (by omega) hw]
      exact (hbytes j hj).trans ((getElem!_pos threshold.bytes j hj).trans he.symm)
  let raw : Arm64.State :=
    { entryRaw a m' with
      pc := a.imageBase + BitVec.ofNat 64 image.entryOffset
      x := fun r => if r = 30 then BitVec.ofNat 64 ((2^32+25904)+base) else (entryRaw a m').x r }
  let initial := lift lexerS3 a raw
  refine ⟨a, initial, ?_, rfl, input, ?_, ?_⟩
  · exact ⟨rfl, rfl, rfl, rfl, rfl, rfl, preserve⟩
  · exact ⟨by intros; rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl⟩
  · have entryBound : image.entryOffset < 4*image.words.length := by
      have := List.getElem?_eq_some_iff.mp hi.2.2.2.2.1
      obtain ⟨hb, _⟩ := this
      rw [hi.2.2.1] at hb
      omega
    have pcNat : raw.pc.toNat = base+image.entryOffset := by
      change (BitVec.ofNat 64 base + BitVec.ofNat 64 image.entryOffset).toNat = _
      rw [addr_add, bnat] <;> omega
    have lrNat : (raw.x 30).toNat = (2^32+25904)+base := by
      change (BitVec.ofNat 64 ((2^32+25904)+base)).toNat = _
      simp; omega
    refine ⟨hi, rfl, rfl, overlay_placed image a.imageBase m hw, ?_, ?_, hw, ?_, rfl, ?_, ?_, ?_, ?_, rfl⟩
    · change (BitVec.ofNat 64 base).toNat % 4 = 0
      rw [bnat]; omega
    · intro pool hp
      rw [constants_eq] at hp
      have he := List.mem_singleton.mp hp
      subst pool
      exact Nat.mod_one _
    · change raw.pc.toNat % 4 = 0 ∧
        (a.imageBase.toNat ≤ raw.pc.toNat ∧ raw.pc.toNat < a.imageBase.toNat+4*image.words.length) ∧ _
      change raw.pc.toNat % 4 = 0 ∧
        ((BitVec.ofNat 64 base).toNat ≤ raw.pc.toNat ∧ raw.pc.toNat < (BitVec.ofNat 64 base).toNat+4*image.words.length) ∧
        image.codeBitmap[(raw.pc.toNat - (BitVec.ofNat 64 base).toNat)/4]? = some true
      rw [pcNat, bnat]
      refine ⟨by have := hi.2.2.2.1; omega, ⟨by omega, by omega⟩, ?_⟩
      simpa using hi.2.2.2.2.1
    · change (raw.x 30).toNat % 4 = 0
      rw [lrNat]; omega
    · change ¬ (a.imageBase.toNat ≤ (raw.x 30).toNat ∧ (raw.x 30).toNat < a.imageBase.toNat+4*image.words.length)
      change ¬ ((BitVec.ofNat 64 base).toNat ≤ (raw.x 30).toNat ∧ (raw.x 30).toNat < (BitVec.ofNat 64 base).toNat+4*image.words.length)
      rw [bnat, lrNat]; omega
    · change (BitVec.ofNat 64 (2^32+base)).toNat % 16 = 0
      rw [fnat]; omega
    · change (BitVec.ofNat 64 (2^32+base)).toNat + 25904 ≤ 2^64
      rw [fnat]; omega

/-- Phase 2, A: no execution premise; arbitrary writable bytes are retained. -/
theorem universal_coverage (image : Artifact) (h : Compatible image lexerS3) :
    Coverage lexerS3 image := by
  have cover : ∀ caller m, CallerValid lexerS3 caller m →
      ∃ a initial, SameCaller lexerS3 caller a m initial.machine.mem ∧
        initial.machine.mem = Overlay image a.imageBase m ∧
        InputContract lexerS3 a initial.machine.mem ∧
        MachineEntry lexerS3 image.model.mem image.model.initialized image.model.reg
          a initial.machine.mem initial ∧ ArtifactEntry image a initial := by
    intro caller m hc
    have small : ∀ r ∈ publicRegions caller, r.bytes ≤ 2^57 := by
      intro r hr
      rw [public_eq] at hr
      simp only [List.mem_cons, List.not_mem_nil, or_false] at hr
      have hn : caller.n ≤ 16777214 := hc.1
      have hcap := hc.2.2.1
      rcases hr with rfl | rfl | rfl | rfl | rfl <;> dsimp <;> omega
    obtain ⟨base, ha, hb, gap⟩ := fresh_slot (publicRegions caller)
      (by rw [public_eq]; rfl) small
    exact coverage_at image h caller m hc base ha hb gap
  refine ⟨cover, ?_⟩
  intro n hn bytes hlen hutf
  let caller : EntryInput :=
    { source := 0, tokens := BitVec.ofNat 64 (2^32), refusals := BitVec.ofNat 64 (2^59),
      scratch := BitVec.ofNat 64 (2^60), frames := 0, n := n, tokenCapacity := 2*n+1 }
  let m : Mem := fun addr => if addr.toNat < n then bytes[addr.toNat]! else 10
  have nbound : n ≤ 16777214 := hn
  have source (j : Nat) (hj : j < n) : m (caller.source + BitVec.ofNat 64 j) = bytes[j]! := by
    change (if (0 + BitVec.ofNat 64 j).toNat < n then bytes[(0 + BitVec.ofNat 64 j).toNat]! else 10) = _
    simp only [BitVec.ofNat_eq_ofNat, BitVec.zero_add, BitVec.toNat_ofNat]
    rw [Nat.mod_eq_of_lt (by omega)]
    simp [hj]
  have valid : CallerValid lexerS3 caller m := by
    refine ⟨hn, by dsimp [caller]; omega, by dsimp [caller]; omega,
      by change (BitVec.ofNat 64 (2^60)).toNat + 2*5793*16 ≤ 2^64; decide, ?_, ?_, ?_, ?_, ?_⟩
    · have he : (List.range n).map (fun i => m (caller.source + BitVec.ofNat 64 i)) = bytes := by
        apply List.ext_getElem
        · simp [hlen]
        · intro i hi hj
          simp only [List.getElem_map, List.getElem_range]
          exact (source i (by simpa using hi)).trans (getElem!_pos bytes i hj)
      change utf8 ((List.range n).map _) = true
      rw [he]; exact hutf
    · intro i hi
      change (if (0 + BitVec.ofNat 64 (n+i)).toNat < n then bytes[(0 + BitVec.ofNat 64 (n+i)).toNat]! else 10) = 10
      simp only [BitVec.ofNat_eq_ofNat, BitVec.zero_add, BitVec.toNat_ofNat]
      rw [Nat.mod_eq_of_lt (by omega)]
      simp; omega
    · intro r hr
      change r ∈ publicRegions caller at hr
      rw [public_eq] at hr
      simp only [List.mem_cons, List.not_mem_nil, or_false] at hr
      rcases hr with rfl | rfl | rfl | rfl | rfl <;>
        simp only [Region.NoWrap, caller, BitVec.ofNat_eq_ofNat, BitVec.toNat_ofNat, BitVec.toNat_add, Nat.reducePow, Nat.reduceMod] <;> exact ⟨by omega, by omega, trivial⟩
    · intro r hr t ht hne
      change r ∈ publicRegions caller at hr
      change t ∈ publicRegions caller at ht
      rw [public_eq] at hr ht
      simp only [List.mem_cons, List.not_mem_nil, or_false] at hr ht
      rcases hr with rfl | rfl | rfl | rfl | rfl <;>
        rcases ht with rfl | rfl | rfl | rfl | rfl
      all_goals first
        | exact False.elim (hne rfl)
        | simp only [Region.Disjoint, caller, BitVec.ofNat_eq_ofNat, BitVec.toNat_ofNat, BitVec.toNat_add, Nat.reducePow, Nat.reduceMod]; omega
    · change distinct ((publicRegions caller).map (·.name)) = true
      rw [public_eq]
      change distinct ["b", "toks", "refs", "levels", "saved"] = true
      decide
  obtain ⟨a, initial, same, overlay, contract, entry, artifact⟩ := cover caller m valid
  refine ⟨a, initial.machine.mem, initial, same.2.2.2.2.1.symm, ?_, contract, entry, artifact⟩
  intro j hj
  have he := same.2.2.2.2.2.2
    ⟨"b", .source, caller.source, n+64, 1, false⟩ (by change _ ∈ publicRegions caller; rw [public_eq]; simp [caller])
    (caller.source + BitVec.ofNat 64 j)
    (by change _ ≤ _ ∧ _ < _; simp only [caller, BitVec.ofNat_eq_ofNat, BitVec.zero_add, BitVec.toNat_ofNat]; omega)
  rw [← same.1]
  exact he.trans (source j hj)

#print axioms run_projection
#print axioms universal_coverage
#print axioms ArtifactEntryFor.pool_noWrap
#print axioms PlacementLaws.codePC
end FragmentV1Machine

/-- The repaired package uses the fixed concrete model and artifact entry. -/
def Refines (p : Program) (image : FragmentV1Machine.Artifact) : Prop :=
  ProgramContract p ∧ FragmentV1Machine.Compatible image p ∧ FragmentV1Machine.Coverage p image ∧
  ∀ a m initial, InputContract p a m →
    MachineEntry p image.model.mem image.model.initialized image.model.reg a m initial →
    FragmentV1Machine.ArtifactEntryFor p image a initial →
    ∃ ir, entryStart p a m = .ok ir ∧ RefinesAt p image.model a ir initial ∧
      ∀ fuel final, FragmentV1Machine.run fuel initial = some final →
        FragmentV1Machine.ExternalReturnOnlyAtCompletion image.words fuel initial →
        FragmentV1Machine.ABIFrame initial.machine final.machine ∧
        FragmentV1Machine.ReservedConstant fuel initial

end Validator.Showcase.FragmentV1
