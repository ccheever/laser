import SDscan.Split.Bridge.IdentifierRelation
import SDscan.Split.Bridge.PolicyAdapters
import SDscan.Split.Quote.Macro
import SDscan.Split.Quote.Terminal

/-! [inferred] Frozen internal task types. Every open statement is a Prop
definition, consumed as an explicit hypothesis by SlicesAssembly. Physical
macro entries are helper 1832 and inline wrapper 3360, never 3361.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — local statements must suffice for the actual whole-run boundary.
-/
namespace SDscan.Split.Bridge
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false

/-- [inferred] P: all shape reads, including saved links, and generalized
good-slot store scope. Quote Q-load bytes are already closed in PolicyAdapters. -/
def PSlice : Prop := ∀ (old : SShape.Run) (slots : List Nat), GoodSlots slots →
  PolicyPath (Footprint old.a slots) old.shaped old.target

/-- [inferred] O owns entry and all ordinary steps, including terminal RET,
ADR and control. A terminal successor must establish IdentifierExit. -/
structure OSlice : Prop where
  initial : ∀ (c : IdentifierContext) (slots : List Nat), GoodSlots slots →
    IdentifierRelated c slots [] c.run.target
  ordinary : ∀ (c : IdentifierContext) (slots : List Nat), GoodSlots slots →
    PolicyPath (Footprint c.old.a slots) c.old.shaped c.old.target →
    ∀ head instruction tail target,
      c.old.shaped = head++instruction::tail → IdentifierRelated c slots head target →
      (Word.execute head c.old.target).machine.pc ≠ c.old.a.imageBase+7328 →
      (Word.execute head c.old.target).machine.pc ≠ c.old.a.imageBase+13440 →
      IdentifierAdvance c slots head instruction tail target

/-- [inferred] I-helper: consume the complete scalar helper path at 1832;
the emitted path includes every native instruction before rejoining at 1889. -/
def IHelperSlice : Prop := ∀ (c : IdentifierContext) (slots : List Nat), GoodSlots slots →
  PolicyPath (Footprint c.old.a slots) c.old.shaped c.old.target →
  ∀ head instruction tail target,
    c.old.shaped = head++instruction::tail → IdentifierRelated c slots head target →
    (Word.execute head c.old.target).machine.pc = c.old.a.imageBase+7328 →
    IdentifierAdvance c slots head instruction tail target

/-- [inferred] I-inline: consume the wrapper from 3360 and rejoin at 3446,
with the join's demanded private homes and actual origin context restored. -/
def IInlineSlice : Prop := ∀ (c : IdentifierContext) (slots : List Nat), GoodSlots slots →
  PolicyPath (Footprint c.old.a slots) c.old.shaped c.old.target →
  ∀ head instruction tail target,
    c.old.shaped = head++instruction::tail → IdentifierRelated c slots head target →
    (Word.execute head c.old.target).machine.pc = c.old.a.imageBase+13440 →
    IdentifierAdvance c slots head instruction tail target

/-- [inferred] E is endpoint extraction only; it cannot choose another path
or another observation. There is no interior-node premise at exhaustion. -/
def ESlice : Prop := ∀ (c : IdentifierContext) (slots : List Nat), GoodSlots slots →
  ∀ target, IdentifierRelated c slots c.old.shaped target →
    ReplayEndpoint 2 c.old.a c.run.target c.old.observation target

/-- [inferred] X1 instruments Quote's existing ordinary and terminal steps.
The scalar suffix policy is inherited from the actual stage-2 replay. -/
structure X1Slice : Prop where
  ordinary : ∀ (run : Run 2) (slots : List Nat), GoodSlots slots →
    ∀ (i j : Nat) (s t : FragmentV1Machine.State) (future : Quote.Future run s),
      Quote.ContextBoundary run i s t → i ≠ 3669 → j ∈ Quote.Dead.next i →
      (Word.exec (Quote.Dead.code i) s).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*j) →
      Word.Safe [Quote.Dead.code i] s →
      (∀ event ∈ Lower.accesses (Quote.Dead.code i) s.machine, event.load = true →
        ∀ byte, byte < event.bytes → Quote.commonByte run.a (event.addr+BitVec.ofNat 64 byte)) →
      Footprint run.a slots (Quote.Dead.code i) s →
      Quote.TargetPath [Quote.Dead.code i] t ∧
        PolicyPath (Footprint run.a slots) [Quote.Dead.code i] t ∧
        Quote.ContextBoundary run j (Word.exec (Quote.Dead.code i) s) (Word.exec (Quote.Dead.code i) t)
  terminal : ∀ (run : Run 2) (slots : List Nat), GoodSlots slots →
    ∀ (i : Nat) (s t : FragmentV1Machine.State) (future : Quote.Future run s),
      Quote.ContextBoundary run i s t → i ≠ 3669 → future.code = [Quote.Dead.code i] →
      PolicyPath (Footprint run.a slots) future.code s →
      ∃ result : Quote.FutureResult run s t future,
        PolicyPath (Footprint run.a slots) result.code t

/-- [inferred] X2 includes every hit, backedge, exhaustion and refusal/recovery
instruction through the actual ContextBoundary at 3677 or caller 761. Merely
covering classify or the first exit at 3719 does not satisfy this statement. -/
def X2Slice : Prop := ∀ (run : Run 2) (slots : List Nat), GoodSlots slots →
  ∀ (s t : FragmentV1Machine.State) (future : Quote.Future run s),
    Quote.ContextBoundary run 3669 s t → Quote.QuoteEntryFacts run s →
    PolicyPath (Footprint run.a slots) future.code s →
    ∃ outcome : Quote.ScanOutcome run s t,
      PolicyPath (Footprint run.a slots) outcome.targetCode t

end SDscan.Split.Bridge
