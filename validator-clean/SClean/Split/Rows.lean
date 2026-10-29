import SClean.ScopedPathLift
import SClean.Position

/-!
[inferred] Frozen parallel split: every row talks about the same deterministic
projection of the actual promoted path. No new intermediate-state invariant
is imposed on another lane. In particular, an arbitrary Boundary.Related pair
does not silently acquire a pool bound or named read provenance.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain actual execution, initialized access safety, observation and ABI in the split.
-/
namespace SClean.Split
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

/-- Recover the source word coordinate modulo 2^64; no Nat subtraction of
absolute addresses, and no assumption that the shrinking map is injective. -/
def sourceIndex (source : FragmentV1Machine.State) : Nat :=
  (source.machine.pc-source.entry.input.imageBase).toNat/4

/-- Follow the actual source execution, selecting zero or one literal target
instructions at each source PC. This function asserts no target correctness. -/
def project : List Arm64.Instr → FragmentV1Machine.State → List Arm64.Instr
  | [], _ => []
  | instruction::rest, source =>
    let index := sourceIndex source
    let tail := project rest (Word.exec instruction source)
    if Position.kept index then Position.target (Position.point index)::tail else tail

/-- Exactly the universally quantified data and premises of
ScopedCleanupPathLift, with no target-path premise. -/
structure Run where
  a : EntryInput
  memory : Mem
  target : FragmentV1Machine.State
  base : Nat
  observation : Observation
  instructions : List Arm64.Instr
  contract : InputContract lexerS3 a memory
  machine : MachineEntry lexerS3 cleanImage.machine.mem cleanImage.machine.initialized cleanImage.machine.reg a memory target
  entry : ArtifactEntryFor lexerS3 cleanImage.toArtifact a target
  space : ReferenceEntry.Space a base target
  located : Word.Located SPromote.promotedImage instructions (ReferenceEntry.state a base target)
  safe : Word.Safe instructions (ReferenceEntry.state a base target)
  scope : SPromote.AccessClass.Path a.frames (BitVec.ofNat 64 base) SPromote.Context.proposal.taken instructions (ReferenceEntry.state a base target)
  returned : (Word.execute instructions (ReferenceEntry.state a base target)).machine.pc = (ReferenceEntry.state a base target).entry.machine.x 30
  observed : SPromote.promotedImage.machine.observation (ReferenceEntry.input a base) (Word.execute instructions (ReferenceEntry.state a base target)) = some observation
  abi : ABIFrame (ReferenceEntry.state a base target).entry.machine (Word.execute instructions (ReferenceEntry.state a base target)).machine

def Run.cleaned (run : Run) : List Arm64.Instr :=
  project run.instructions (ReferenceEntry.state run.a run.base run.target)

def Run.sourceFinal (run : Run) : FragmentV1Machine.State :=
  Word.execute run.instructions (ReferenceEntry.state run.a run.base run.target)

def Run.targetFinal (run : Run) : FragmentV1Machine.State :=
  Word.execute run.cleaned run.target

/-- Row 1: every selected instruction is at the actual target PC, and the
complete projected path ends at the caller's saved return address. -/
def ControlRow : Prop := ∀ run : Run,
  Word.Located cleanImage run.cleaned run.target ∧
  run.targetFinal.machine.pc = run.target.entry.machine.x 30

/-- Row 2: all actual target accesses have permission, no wrap, and (for
loads) initialization. This includes relocated pool reads. -/
def SafetyRow : Prop := ∀ run : Run, Word.Safe run.cleaned run.target

/-- Exact byte and ghost equalities used by the existing observation adapter.
Private dead payloads and the differently placed pools are excluded. -/
def OutputMemory (a : EntryInput) (source target : FragmentV1Machine.State) : Prop :=
  (∀ i, i < 16*a.tokenCapacity →
    source.machine.mem (a.tokens+BitVec.ofNat 64 i) = target.machine.mem (a.tokens+BitVec.ofNat 64 i) ∧
    source.initialized (a.tokens+BitVec.ofNat 64 i) = target.initialized (a.tokens+BitVec.ofNat 64 i)) ∧
  (∀ i, i < 240 →
    source.machine.mem (a.refusals+BitVec.ofNat 64 i) = target.machine.mem (a.refusals+BitVec.ofNat 64 i) ∧
    source.initialized (a.refusals+BitVec.ofNat 64 i) = target.initialized (a.refusals+BitVec.ofNat 64 i))

/-- Row 3: output memory and initialized ghosts agree at completion. -/
def MemoryRow : Prop := ∀ run : Run,
  OutputMemory run.a run.sourceFinal run.targetFinal

/-- Row 4: the three observed counts and nonreserved callee saves agree;
the target link register has its own caller's original value. -/
def ValuesRow : Prop := ∀ run : Run,
  (∀ r : Fin 31, r.val ∈ [0,1,2] → run.sourceFinal.machine.x r = run.targetFinal.machine.x r) ∧
  (∀ r : Fin 31, 19 ≤ r.val → r.val < 29 → run.sourceFinal.machine.x r = run.targetFinal.machine.x r) ∧
  run.targetFinal.machine.x 30 = run.target.entry.machine.x 30

end SClean.Split
