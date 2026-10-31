import SDscan.SourceWitness
import SShape.Run
import SDscan.Split.HelperIdent.FrameScope

/-! [inferred] Frozen resplit interfaces. `StageBridge` is an open proof task,
not an axiom or a theorem. Local substitutions must retain policy evidence
for their interior instructions as well as a relation at their continuation.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — retain one actual encoded execution and every completion clause.
-/
namespace SDscan.Split.Bridge
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false

def PublicByte (a : EntryInput) (address : Addr) : Prop :=
  ¬ (a.imageBase.toNat ≤ address.toNat ∧ address.toNat < a.imageBase.toNat+24420) ∨
    ∃ byte, byte < 309 ∧ address = a.imageBase+24108+BitVec.ofNat 64 byte

def DirectFrameStore : Instr → Bool
  | .memory false _ _ base (.offset _) => base == 6
  | _ => false

def GoodSlots (slots : List Nat) : Prop := ∀ offset ∈ slots,
  offset%8 = 0 ∧ offset+8 ≤ 25904 ∧ offset ∉ SPromote.Context.proposal.taken

structure Footprint (a : EntryInput) (slots : List Nat)
    (instruction : Instr) (state : FragmentV1Machine.State) : Prop where
  reads : ∀ event ∈ Lower.accesses instruction state.machine, event.load = true →
    ∀ byte, byte < event.bytes → PublicByte a (event.addr+BitVec.ofNat 64 byte)
  stores : DirectFrameStore instruction = false →
    ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores instruction state.machine →
      SPromote.Scope.Outside a.frames slots address bytes

def PolicyPath (policy : Instr → FragmentV1Machine.State → Prop) :
    List Instr → FragmentV1Machine.State → Prop
  | [],_ => True
  | instruction::rest,state => policy instruction state ∧
      PolicyPath policy rest (Word.exec instruction state)

structure EncodedPath (image : Image) (policy : Instr → FragmentV1Machine.State → Prop)
    (code : List Instr) (initial : FragmentV1Machine.State) : Prop where
  decoded : Word.Decodes code initial
  inCode : Word.InCode image.toArtifact code initial
  holds : PolicyPath policy code initial

/-- [inferred] `related` can carry checked call context, live GP/flags,
retained bytes, demanded private homes, ghosts, SP and runtime placement.
Its first argument is the consumed prefix of the actual scalar trace. -/
structure LocalReplay (source : List Instr) (image : Image)
    (initial : FragmentV1Machine.State)
    (related : List Instr → FragmentV1Machine.State → Prop)
    (policy : Instr → FragmentV1Machine.State → Prop) : Prop where
  start : related [] initial
  step : ∀ head instruction tail target,
    source = head++instruction::tail → related head target →
    ∃ consumed remaining emitted,
      instruction::tail = consumed++remaining ∧ 0 < consumed.length ∧
      EncodedPath image policy emitted target ∧
      related (head++consumed) (Word.execute emitted target)

/-- [inferred] The one generic macro-consuming induction to implement.
No pointwise equality of dead homes or scalar/native instruction counts. -/
def ReplayPrinciple : Prop := ∀ (source : List Instr) (image : Image)
    (initial : FragmentV1Machine.State)
    (related : List Instr → FragmentV1Machine.State → Prop)
    (policy : Instr → FragmentV1Machine.State → Prop),
  LocalReplay source image initial related policy →
    ∃ emitted, EncodedPath image policy emitted initial ∧
      related source (Word.execute emitted initial)

def PrefixPolicy (image : Image) (initial : FragmentV1Machine.State)
    (policy : Instr → FragmentV1Machine.State → Prop) : Prop :=
  ∀ head instruction, Word.Decodes head initial → Word.InCode image.toArtifact head initial →
    Arm64.decode ((Word.execute head initial).machine.mem.readLE
      (Word.execute head initial).machine.pc 4) = some instruction →
    CodePC image.words image.codeBitmap (Word.execute head initial).entry.input.imageBase
      (Word.execute head initial).machine.pc →
    policy instruction (Word.execute head initial)

def scalarInitial (stage : Fin 4) (a : EntryInput) (initial : FragmentV1Machine.State) :
    FragmentV1Machine.State :=
  match stage.val with
  | 0 => initial
  | 1 => Reference.state 0 a initial
  | 2 => Reference.state 0 a (Reference.state 1 a initial)
  | _ => Reference.state 0 a (Reference.state 1 a (Reference.state 2 a initial))

structure ReplayPath (stage : Fin 4) (a : EntryInput) (initial : FragmentV1Machine.State)
    (observation : Observation) (slots : List Nat) where
  code : List Instr
  decoded : Word.Decodes code initial
  safe : Word.Safe code initial
  inCode : Word.InCode (before stage).toArtifact code initial
  reserved : ∀ instruction ∈ code, ReservedInstruction instruction
  footprints : PolicyPath (Footprint a slots) code initial
  returned : (Word.execute code initial).machine.pc = initial.entry.machine.x 30
  observed : (before stage).machine.observation a (Word.execute code initial) = some observation
  abi : ABIFrame initial.entry.machine (Word.execute code initial).machine

/-- [inferred] A replay is built from the reviewed shape, at the actual
admitted entry of this stage. It also exposes all interior access footprints.
The observation is the shape observation, not a new arbitrary observation. -/
def StageReplay (stage : Fin 4) (slots : List Nat) : Prop :=
  ∀ (a : EntryInput) (memory : Mem) (initial : FragmentV1Machine.State),
    InputContract lexerS3 a memory →
    MachineEntry lexerS3 (before stage).machine.mem (before stage).machine.initialized
      (before stage).machine.reg a memory initial →
    ArtifactEntryFor lexerS3 (before stage).toArtifact a initial →
    ∃ old : SShape.Run, old.a = a ∧ old.target = scalarInitial stage a initial ∧
      Nonempty (ReplayPath stage a initial old.observation slots)

/-- [inferred] Open shared obligation. Stage 2 supplies Inline's target and
Quote's source; stage 3 supplies Line's source. Stage 4 is unnecessary here. -/
def StageBridge : Prop := ∀ stage : Fin 4, (stage = 2 ∨ stage = 3) →
  ∀ slots : List Nat, GoodSlots slots → StageReplay stage slots

def IdentifierBridge : Prop := ∀ slots : List Nat, GoodSlots slots → StageReplay 2 slots

def QuoteExtension : Prop := IdentifierBridge →
  ∀ slots : List Nat, GoodSlots slots → StageReplay 3 slots

end SDscan.Split.Bridge
