import Validator.Lower.FragmentV1.Certificate
import Validator.Lower.FragmentV1.Continuations
import Validator.Lower.FragmentV1.Structured
import Validator.Lower.FragmentV1.PrefixCompletion

/-!
[inferred] Shared proof boundaries for three disjoint lanes. These predicates
contain no admitted proof, whole-program simulation, or execution oracle.
-- @ref LLP 0002.003#34-producers — bridge the independent recipe certificate to actual encoded segments.
-/
namespace Validator.Lower.FragmentV1.Simulation
open Showcase.FragmentV1

structure Static (p : Program) (candidate : AllocationCandidate) (image : Image) : Prop where
  valid : p.validate = .ok ()
  allocationIdentity : image.allocation = candidate
  allocation : AllocationValid p image.allocation
  placement : ImagePlacement p image
  certificate : Certificate.LoweringCertificate p candidate image

/-- Expressions may start inside a node; only PC is removed from StateRel. -/
def DataRel (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) : Prop :=
  ∃ pc, StateRel p image a ir (withPC s pc)

/-- The exact context used by Certificate.lowerFunction, including its lookup map. -/
def ContextAt (p : Program) (image : Image) (ir : Config) (ctx : Certificate.Context) : Prop :=
  ctx.program = p ∧ ctx.allocation = image.allocation ∧
  p.function ir.frame.function = .ok ctx.fn ∧ ctx.fn.name = ir.frame.function ∧
  ctx.frame ∈ image.allocation.frames ∧ ctx.frame.function = ir.frame.function ∧
  staticFrame p ctx.fn = .ok ctx.types ∧
  ctx.locations = ctx.frame.homes.foldl (fun map h => map.insert h.name h) {}

/-- Local labels are gathered at the actual image offset. All branch targets
are inside this expression; ADR pool targets come from the checked image. -/
def ExpressionSlice (image : Image) (ctx : Certificate.Context) (depth : Nat)
    (expr : Expr) (startByte endByte : Nat) : Prop :=
  ∃ (fresh : Nat) (output : Certificate.BuildState)
    (codeLabels allLabels : Certificate.Labels) (instructions : List Arm64.Instr),
    (Certificate.expression ctx depth expr).run {fresh} = .ok ((), output) ∧
    Certificate.gatherLabels output.items.reverse startByte {} = .ok (codeLabels, endByte) ∧
    Certificate.withPools codeLabels image.poolOffsets = .ok allLabels ∧
    Certificate.resolveItems codeLabels allLabels output.items.reverse startByte = .ok instructions ∧
    startByte % 4 = 0 ∧ startByte + 4*instructions.length ≤ 4*image.codeWords ∧
    (image.intentions.drop (startByte/4)).take instructions.length = instructions

/-- Expressions may write only their current function's evaluation slots at
or below this recursive depth. In particular, earlier result copies and a
callee's prepared arguments survive evaluation of later expressions. -/
def EvaluationFrame (a : EntryInput) (ctx : Certificate.Context) (depth : Nat)
    (s t : FragmentV1Machine.State) : Prop :=
  ∀ addr, (∀ k, depth ≤ k → k < ctx.frame.temporaries.length →
    ∀ j, j < 8 → addr ≠ a.frames + BitVec.ofNat 64
      (ctx.frame.offset + ctx.frame.temporaries[k]!) + BitVec.ofNat 64 j) →
    t.machine.mem addr = s.machine.mem addr ∧ t.initialized addr = s.initialized addr

/-- Recursive expression evaluation preserves all older evaluation slots,
including initialized-byte bits, as well as the entire source data relation. -/
def ExpressionCorrect (p : Program) (candidate : AllocationCandidate) (image : Image) : Prop :=
  ∀ a ir s ctx depth expr startByte endByte value,
    ContextAt p image ir ctx → DataRel p image a ir s →
    ExpressionSlice image ctx depth expr startByte endByte →
    s.machine.pc = a.imageBase + BitVec.ofNat 64 startByte →
    Showcase.FragmentV1.eval ir.frame ir.state expr = .ok value →
    ∃ t, Word.Segment image s t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 endByte ∧
      t.machine.x 0 = valueBits value ∧ DataRel p image a ir t ∧
      EvaluationFrame a ctx depth s t ∧
      ∀ k, k < depth → k < ctx.frame.temporaries.length →
        let addr := a.frames + BitVec.ofNat 64 (ctx.frame.offset + ctx.frame.temporaries[k]!)
        t.machine.mem.readLE addr 8 = s.machine.mem.readLE addr 8 ∧
        ∀ j, j < 8 → t.initialized (addr + BitVec.ofNat 64 j) = s.initialized (addr + BitVec.ofNat 64 j)

/-- Calls, explicit returns and implicit void returns change function frames. -/
def FrameTransfer (ir : Config) : Prop :=
  match ir.todo with
  | [] | .stmt (.call ..) :: _ | .stmt (.ret _) :: _ => True
  | _ => False

/-- Includes memory statements and all four structured exits. A return whose
step halts belongs to TerminalCorrect; a nested return belongs to FrameSteps. -/
def StatementSteps (p : Program) (image : Image) : Prop :=
  ∀ a ir next s, StateRel p image a ir s → ¬ FrameTransfer ir →
    step p ir = .next next → SafeTransition p a ir.state next.state →
    ∃ t, Word.Segment image s t ∧ StateRel p image a next t

def FrameSteps (p : Program) (image : Image) : Prop :=
  ∀ a ir next s, StateRel p image a ir s → FrameTransfer ir →
    step p ir = .next next → SafeTransition p a ir.state next.state →
    ∃ t, Word.Segment image s t ∧ StateRel p image a next t

def TerminalCorrect (p : Program) (image : Image) : Prop :=
  ∀ a ir final s outcome observation, StateRel p image a ir s →
    step p ir = .halt outcome final →
    observeResult a ⟨outcome, final⟩ = some observation →
    SafeTransition p a ir.state final.state → MachineCompletion image a s observation

end Validator.Lower.FragmentV1.Simulation
