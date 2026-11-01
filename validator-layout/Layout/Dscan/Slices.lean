import Layout.Dscan.Relation

/-! [inferred] Frozen internal tasks. These are propositions, not postulates.
Every task is consumed by `headline_of_slices`; no `Transfer` premise remains.
-- @ref LLP 0002.003.001#714-the-direct-scan-image-proved — freeze internal contracts against one invariant before proving independent slices.
-/
namespace Layout.Dscan
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false

def MetadataSlice : Prop := ∀ c : Candidate, check c = true → Compatible c.artifact lexerS3

def EntrySlice : Prop := ∀ (c : Candidate), check c = true →
  ∀ e : Entry c, Nonempty (Pairing e)

def SourceSlice : Prop := ∀ (c : Candidate), check c = true →
  ∀ (e : Entry c) (p : Pairing e) ir o,
    entryStart lexerS3 p.a p.memory = .ok ir → Composition.SourceResult lexerS3 p.a ir o →
    ∃ ir', entryStart lexerS3 e.a e.memory = .ok ir' ∧ Composition.SourceResult lexerS3 e.a ir' o

def TypingSlice : Prop := ∀ (c : Candidate), check c = true →
  ∀ (e : Entry c) (p : Pairing e) (run : OldExecution p), Nonempty (Typing run)

def directFrame : Instr → Bool
  | .memory _ _ _ 6 (.offset _) => true
  | _ => false

/-- P-frame includes every LR save/reload; P-other includes register-indexed
accesses, pointer homes and the bounded pool. Both quantify full byte ranges. -/
def AccessSlice (frame : Bool) : Prop := ∀ (c : Candidate), check c = true →
  ∀ (e : Entry c) (p : Pairing e) (run : OldExecution p) (typing : Typing run),
    ∀ k, k < run.fuel → ∀ s i, FragmentV1Machine.run k p.initial = some s →
      decode (s.machine.mem.readLE s.machine.pc 4) = some i → directFrame i = frame →
      AccessAt p (typing.env k) i s

def isStore : Instr → Bool
  | .memory false .. | .pair false .. => true
  | _ => false

/-- The non-frame work has separate read/pool and store assignments. The
false branch also handles instructions without any data access. -/
def IndirectSlice (store : Bool) : Prop := ∀ (c : Candidate), check c = true →
  ∀ (e : Entry c) (p : Pairing e) (run : OldExecution p) (typing : Typing run),
    ∀ k, k < run.fuel → ∀ s i, FragmentV1Machine.run k p.initial = some s →
      decode (s.machine.mem.readLE s.machine.pc 4) = some i →
      directFrame i = false → isStore i = store → AccessAt p (typing.env k) i s

def InitialSlice : Prop := ∀ (c : Candidate), check c = true →
  ∀ (e : Entry c) (p : Pairing e) (run : OldExecution p) (typing : Typing run),
    Related run typing 0 p.initial e.initial

/-- [inferred] Shared extraction from the holes-aware checker. These are
local finite map/word facts; none assumes the pilot's full Layout.check. -/
structure BlockFacts (c : Candidate) (b : Block) : Prop where
  positive : 0 < b.words
  oldBound : b.oldStart+b.words ≤ c.map.oldCodeWords
  newBound : b.newStart+b.newWords ≤ c.map.newCodeWords
  nonopaque : opaqueBlock oldWords c.words b = false
  checked : Layout.block c.map oldWords c.words b = true
  bodyNext : ∀ k, k+1 < b.words →
    c.map.relocate (4*(b.oldStart+k+1)) = some (4*(b.newStart+k+1))
  terminator : ∃ i, oldWords[b.oldStart+b.words-1]?.bind decode = some i
  unchanged : b.edit = .unchanged →
    instruction c.map oldWords c.words (b.oldStart+b.words-1) (b.newStart+b.words-1) = true ∧
    ∀ i, oldWords[b.oldStart+b.words-1]?.bind decode = some i →
      (match i with
      | .branch false .. | .branchReg 30 true => True
      | _ => fallthrough c.map (b.oldStart+b.words) (b.newStart+b.words) = true)
  complemented : b.edit = .complement →
    complement c.map oldWords c.words (b.oldStart+b.words-1) (b.newStart+b.words-1) = true
  deleted : b.edit = .deleteJump → ∃ off,
    oldWords[b.oldStart+b.words-1]?.bind decode = some (.branch false off) ∧
    c.map.isLeader (target (4*(b.oldStart+b.words-1)) off) = true ∧
    c.map.relocate (target (4*(b.oldStart+b.words-1)) off) = some (4*(b.newStart+b.words-1))
  inserted : b.edit = .insertJump →
    instruction c.map oldWords c.words (b.oldStart+b.words-1) (b.newStart+b.words-1) = true ∧
    c.map.isLeader (4*(b.oldStart+b.words)) = true ∧ ∃ dst,
      c.map.relocate (4*(b.oldStart+b.words)) = some dst ∧
      jumpTo c.words (b.newStart+b.words) dst = true

def AdapterSlice : Prop := ∀ (c : Candidate), check c = true →
  ∀ (oldBase newBase : Addr) (s : Arm64.State) (newPC : Addr) (i : Instr),
    CodeRel c.map oldBase newBase s.pc newPC →
    Placed oldImage.words oldBase s.mem → decode (s.mem.readLE s.pc 4) = some i →
    ∃ b ∈ c.map.blocks.toList, ∃ k, k < b.words ∧
      s.pc = oldBase+BitVec.ofNat 64 (4*(b.oldStart+k)) ∧
      newPC = newBase+BitVec.ofNat 64 (4*(b.newStart+k)) ∧
      oldWords[b.oldStart+k]?.bind decode = some i ∧ BlockFacts c b

inductive StepClass where
  | data | address | flow | link
  deriving DecidableEq

def stepClass : Instr → StepClass
  | .adr .. | .literal .. => .address
  | .branch true _ | .branchReg .. => .link
  | .branch false _ | .branchCond .. | .compareBranch .. | .testBranch .. => .flow
  | _ => .data

/-- Each step supplies at most two actual target instructions, possibly zero
for deletion. No successor proof is demanded after the completed old run. -/
def StepSlice (kind : StepClass) : Prop := AdapterSlice → ∀ (c : Candidate), check c = true →
  ∀ (e : Entry c) (p : Pairing e) (run : OldExecution p) (typing : Typing run),
    AccessPolicy run typing → ∀ k s t s' i,
      k < run.fuel → Related run typing k s t →
      decode (s.machine.mem.readLE s.machine.pc 4) = some i →
      FragmentV1Machine.step s = some s' → stepClass i = kind →
      Advance run typing k s' t

/-- E cannot choose a different observation, path or old completion. Full
ABI vectors, output bytes and initialized bits are available in Related. -/
def EndpointSlice : Prop := ∀ (c : Candidate), check c = true →
  ∀ (e : Entry c) (p : Pairing e) (run : OldExecution p) (typing : Typing run) t,
    Related run typing run.fuel run.final t →
      c.image.machine.observation e.a t = some run.observation ∧
      ABIFrame e.initial.entry.machine t.machine

structure Slices : Prop where
  metadata : MetadataSlice
  entry : EntrySlice
  source : SourceSlice
  typing : TypingSlice
  frame : AccessSlice true
  indirectReads : IndirectSlice false
  indirectStores : IndirectSlice true
  initial : InitialSlice
  adapters : AdapterSlice
  data : StepSlice .data
  address : StepSlice .address
  flow : StepSlice .flow
  link : StepSlice .link
  endpoint : EndpointSlice

end Layout.Dscan
