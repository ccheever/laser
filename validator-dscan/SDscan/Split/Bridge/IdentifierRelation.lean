import SDscan.Split.Bridge.Statements
import SDscan.Split.InlineIdent.Replay.Initial
import SDscan.Split.InlineIdent.Replay.Boundary
import SDscan.Split.InlineIdent.Replay.Exit

/-! [inferred] The single identifier replay invariant. The scalar state is
always execution of a consumed prefix of the same shape trace. Target history
is retained because the existing macro lemmas take an actual target prefix.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — retain output ghosts and the full vector ABI across joins.
-/
namespace SDscan.Split.Bridge
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false

/-- [inferred] Policy used by LocalReplay: its emitted list pays for safety,
reserved state and footprints at every instruction, including macro interiors. -/
structure ReplayPolicy (a : EntryInput) (slots : List Nat)
    (instruction : Instr) (state : FragmentV1Machine.State) : Prop where
  safe : ∀ event ∈ Lower.accesses instruction state.machine, AccessAllowed state event
  reserved : ReservedInstruction instruction
  footprint : Footprint a slots instruction state

/-- [inferred] Admission is carried by an actual Run 1; no Inline row is
assumed. The shape witness has the exact nested scalar initial state. -/
structure IdentifierContext where
  run : Run 1
  old : SShape.Run
  input : old.a = run.a
  initial : old.target = InlineIdent.originalInitial run

/-- [inferred] Exhaustion has no interior origin node. Output bytes include
initialized ghosts; the callee vector relation lives in IdentifierRelated. -/
structure IdentifierExit (c : IdentifierContext) (target : FragmentV1Machine.State) : Prop where
  live : InlineIdent.ReplayLive InlineIdent.replayExit
    (Word.execute c.old.shaped c.old.target).machine target.machine
  memory : InlineIdent.ReplayMemory c.old.a InlineIdent.replayExit
    (Word.execute c.old.shaped c.old.target) target
  tokens : ∀ byte, byte < 16*c.old.a.tokenCapacity →
    (Word.execute c.old.shaped c.old.target).machine.mem (c.old.a.tokens+BitVec.ofNat 64 byte) =
      target.machine.mem (c.old.a.tokens+BitVec.ofNat 64 byte) ∧
    (Word.execute c.old.shaped c.old.target).initialized (c.old.a.tokens+BitVec.ofNat 64 byte) =
      target.initialized (c.old.a.tokens+BitVec.ofNat 64 byte)
  refusals : ∀ byte, byte < 240 →
    (Word.execute c.old.shaped c.old.target).machine.mem (c.old.a.refusals+BitVec.ofNat 64 byte) =
      target.machine.mem (c.old.a.refusals+BitVec.ofNat 64 byte) ∧
    (Word.execute c.old.shaped c.old.target).initialized (c.old.a.refusals+BitVec.ofNat 64 byte) =
      target.initialized (c.old.a.refusals+BitVec.ofNat 64 byte)

/-- [inferred] Every slice consumes and restores precisely this relation.
The same node mask governs live registers and private memory. Demands are
contextual: a join must restore its actual mask, not a blanket zero mask. -/
structure IdentifierRelated (c : IdentifierContext) (slots : List Nat)
    (head : List Instr) (target : FragmentV1Machine.State) : Prop where
  sourcePrefix : ∃ tail, c.old.shaped = head++tail
  history : ∃ code, target = Word.execute code c.run.target ∧
    EncodedPath (before 2) (ReplayPolicy c.old.a slots) code c.run.target
  entry : target.entry = c.run.target.entry
  regions : (Word.execute head c.old.target).entry.regions = target.entry.regions
  pc : (Word.execute head c.old.target).machine.pc = target.machine.pc
  stack : (Word.execute head c.old.target).machine.sp = target.machine.sp
  vectors : ∀ r : Fin 32, 8 ≤ r.val → r.val < 16 →
    (Word.execute head c.old.target).machine.v r = target.machine.v r
  runtime : SClean.ExecutablePath.Runtime lexerS3 (before 2) target
  boundary : (head = c.old.shaped ∧ IdentifierExit c target) ∨
    (head ≠ c.old.shaped ∧ ∃ number, number < 4669 ∧
      InlineIdent.OriginReplayBoundary c.old number (Word.execute head c.old.target) ∧
      InlineIdent.ReplayLive (InlineIdent.replayRow number).live
        (Word.execute head c.old.target).machine target.machine ∧
      InlineIdent.ReplayMemory c.old.a (InlineIdent.replayRow number).live
        (Word.execute head c.old.target) target)

/-- [inferred] Exactly the conclusion required by LocalReplay.step. -/
def IdentifierAdvance (c : IdentifierContext) (slots : List Nat)
    (head : List Instr) (instruction : Instr) (tail : List Instr)
    (target : FragmentV1Machine.State) : Prop :=
  ∃ consumed remaining emitted,
    instruction::tail = consumed++remaining ∧ 0 < consumed.length ∧
    EncodedPath (before 2) (ReplayPolicy c.old.a slots) emitted target ∧
    IdentifierRelated c slots (head++consumed) (Word.execute emitted target)

/-- [inferred] These are precisely ReplayPath's three endpoint fields. -/
structure ReplayEndpoint (stage : Fin 4) (a : EntryInput)
    (initial : FragmentV1Machine.State) (observation : Observation)
    (final : FragmentV1Machine.State) : Prop where
  returned : final.machine.pc = initial.entry.machine.x 30
  observed : (before stage).machine.observation a final = some observation
  abi : ABIFrame initial.entry.machine final.machine

end SDscan.Split.Bridge
