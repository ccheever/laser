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
def StepSlice (kind : StepClass) : Prop := ∀ (c : Candidate), check c = true →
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
  data : StepSlice .data
  address : StepSlice .address
  flow : StepSlice .flow
  link : StepSlice .link
  endpoint : EndpointSlice

end Layout.Dscan
