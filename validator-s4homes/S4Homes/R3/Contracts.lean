import S4Homes.Compiler
import S4Homes.Homes
import S4Homes.R3.Representation
import Validator.Lower.FragmentV1.Simulation.Statements.Split
import Validator.Lower.FragmentV1.Simulation.Frames.Split

/-!
[inferred] R3 contracts mirror S3's rows. Static contains successful configured
compilation and its existing checker guarantees, never a run premise. The
expression slice uses the actual S4 builder and shared resolver, not S3's
legacy recipe certificate.
-- @ref LLP 0002.003#117-s3-the-generic-verified-lowering-proved — retain independent call, return, data and control rows.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3
open Showcase.FragmentV1

structure Static (p : Program) (candidate : AllocationCandidate) (image : Image) : Prop where
  compiled : (compiler nozeroWide).compile_with p candidate = .ok image
  valid : p.validate = .ok ()
  allocationIdentity : image.allocation = candidate
  allocation : AllocationValid p image.allocation
  placement : ImagePlacement p image

theorem static_of_compile (p : Program) (candidate : AllocationCandidate) (image : Image)
    (compiled : (compiler nozeroWide).compile_with p candidate = .ok image) :
    Static p candidate image := by
  obtain ⟨valid, checked, identity, placement⟩ := (placementSound nozeroWide).1 _ _ _ compiled
  exact ⟨compiled, valid, identity, identity.symm ▸ checkerSound nozeroWide p candidate checked, placement⟩

def ContextAt (p : Program) (image : Image) (ir : Config) (ctx : S4Homes.Context) : Prop :=
  ctx.options = nozeroWide ∧ ctx.program = p ∧ ctx.allocation = image.allocation ∧
  p.function ir.frame.function = .ok ctx.fn ∧ ctx.fn.name = ir.frame.function ∧
  ctx.frame ∈ image.allocation.frames ∧ ctx.frame.function = ir.frame.function ∧
  staticFrame p ctx.fn = .ok ctx.types ∧
  ctx.locations = ctx.frame.homes.foldl (fun map h => map.insert h.name h) {}

def ExpressionSlice (image : Image) (ctx : S4Homes.Context) (depth : Nat)
    (expr : Expr) (startByte endByte : Nat) : Prop :=
  ∃ (fresh : Nat) (output : FragmentV1Alloc.BuildState)
    (codeLabels allLabels : FragmentV1Alloc.Labels) (instructions : List Arm64.Instr),
    (S4Homes.expression ctx depth expr).run {fresh} = .ok ((), output) ∧
    FragmentV1Alloc.gatherLabels output.items.reverse startByte {} = .ok (codeLabels, endByte) ∧
    FragmentV1Alloc.withPools codeLabels image.poolOffsets = .ok allLabels ∧
    FragmentV1Alloc.resolveItems codeLabels allLabels output.items.reverse startByte = .ok instructions ∧
    startByte % 4 = 0 ∧ startByte + 4*instructions.length ≤ 4*image.codeWords ∧
    (image.intentions.drop (startByte/4)).take instructions.length = instructions

def EvaluationFrame (a : EntryInput) (ctx : S4Homes.Context) (depth : Nat)
    (s t : FragmentV1Machine.State) : Prop :=
  ∀ addr, (∀ k, depth ≤ k → k < ctx.frame.temporaries.length →
    ∀ j, j < 8 → addr ≠ a.frames + BitVec.ofNat 64
      (ctx.frame.offset + ctx.frame.temporaries[k]!) + BitVec.ofNat 64 j) →
    t.machine.mem addr = s.machine.mem addr ∧ t.initialized addr = s.initialized addr

def ExpressionCorrect (p : Program) (image : Image) : Prop :=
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

abbrev FrameTransfer := Simulation.FrameTransfer
abbrev AtStatement := Simulation.Statements.AtStatement
abbrev DataStatement := Simulation.Statements.DataStatement
abbrev AtomicErased := Simulation.Statements.AtomicErased
abbrev JumpStatement := Simulation.Statements.JumpStatement
abbrev LoopExitCase := Simulation.Statements.LoopExitCase

def NextSteps (p : Program) (image : Image) : Prop :=
  ∀ a ir next s, StateRel p image a ir s → step p ir = .next next →
    SafeTransition p a ir.state next.state →
    ∃ t, Word.Segment image s t ∧ StateRel p image a next t

def StatementSteps (p : Program) (image : Image) : Prop :=
  ∀ a ir next s, StateRel p image a ir s → ¬ FrameTransfer ir →
    step p ir = .next next → SafeTransition p a ir.state next.state →
    ∃ t, Word.Segment image s t ∧ StateRel p image a next t

def FrameSteps (p : Program) (image : Image) : Prop :=
  ∀ a ir next s, StateRel p image a ir s → FrameTransfer ir →
    step p ir = .next next → SafeTransition p a ir.state next.state →
    ∃ t, Word.Segment image s t ∧ StateRel p image a next t

def CaseSteps (p : Program) (image : Image) (select : Config → Prop) : Prop :=
  ∀ a ir next s, StateRel p image a ir s → ¬ FrameTransfer ir → select ir →
    step p ir = .next next → SafeTransition p a ir.state next.state →
    ∃ t, Word.Segment image s t ∧ StateRel p image a next t

abbrev DataSteps (p : Program) (image : Image) := CaseSteps p image (AtStatement DataStatement)
abbrev FallthroughSteps (p : Program) (image : Image) := CaseSteps p image (AtStatement AtomicErased)
abbrev LoopExitSteps (p : Program) (image : Image) := CaseSteps p image LoopExitCase
abbrev JumpSteps (p : Program) (image : Image) := CaseSteps p image (AtStatement JumpStatement)

/-- S3 discharged these inside its statement assembly using legacy certificate
extraction. Name them here so the S4 assembly does not assume that certificate. -/
inductive StructuralCase (ir : Config) : Prop where
  | seq (first second : Stmt) (rest : List Task)
      (todo : ir.todo = .stmt (.seq first second)::rest)
  | ite (prep : Stmt) (condition : Expr) (yes no : Stmt) (rest : List Task)
      (todo : ir.todo = .stmt (.ite prep condition yes no)::rest)
  | «while» (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt) (rest : List Task)
      (todo : ir.todo = .stmt (.while prep condition ann body)::rest)
  | loopHead (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt)
      (previous : Option (List Nat)) (rest : List Task)
      (todo : ir.todo = .loopHead prep condition ann body previous::rest)
  | loopNext (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt)
      (rank : List Nat) (rest : List Task)
      (todo : ir.todo = .loopNext prep condition ann body rank::rest)

inductive TestCase (ir : Config) : Prop where
  | branch (condition : Expr) (yes no : Stmt) (rest : List Task)
      (todo : ir.todo = .branch condition yes no::rest)
  | loopTrue (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt)
      (previous : Option (List Nat)) (rest : List Task)
      (todo : ir.todo = .loopTest prep condition ann body previous::rest)
      (evaluated : evalBool ir.frame ir.state condition = .ok true)

inductive LaneStatement : Stmt → Prop where
  | load (destination buffer : Name) (offset : Expr) (check : Check) :
      LaneStatement (.loadLane destination buffer offset check)
  | store (buffer : Name) (offset value : Expr) (check : Check) :
      LaneStatement (.storeLane buffer offset value check)

abbrev StructuralSteps (p : Program) (image : Image) := CaseSteps p image StructuralCase
abbrev TestSteps (p : Program) (image : Image) := CaseSteps p image TestCase
abbrev UnsupportedSteps (p : Program) (image : Image) := CaseSteps p image (AtStatement LaneStatement)

abbrev ResultSlots := Simulation.Frames.ResultSlots
abbrev nestedReturn := Simulation.Frames.nestedReturn

def ReturnReady (p : Program) (image : Image) (a : EntryInput)
    (ir next : Config) (s : FragmentV1Machine.State) : Prop :=
  ∃ (values : List Value) (layout : FunctionFrame) (before after : List Arm64.Instr),
    DataRel p image a ir s ∧
    returnValues ir values = .ok (.next next) ∧
    layout ∈ image.allocation.frames ∧ layout.function = ir.frame.function ∧
    ResultSlots a layout values s ∧
    image.intentions = before ++ nestedReturn layout ++ after ∧
    s.machine.pc = a.imageBase + BitVec.ofNat 64 (4 * before.length)

def CallEntryCorrect (p : Program) (image : Image) : Prop :=
  ∀ a ir next s destinations callee args site tail,
    StateRel p image a ir s → ir.todo = .stmt (.call destinations callee args site) :: tail →
    prepareCall p {ir with todo := tail} destinations callee args = .ok next →
    SafeTransition p a ir.state next.state →
    ∃ t, Word.Segment image s t ∧ StateRel p image a next t

def ExplicitReturnCorrect (p : Program) (image : Image) : Prop :=
  ∀ a ir next s expressions values tail,
    StateRel p image a ir s → ir.todo = .stmt (.ret expressions) :: tail →
    evalList ir.frame ir.state expressions = .ok values →
    returnValues {ir with todo := tail} values = .ok (.next next) →
    SafeTransition p a ir.state next.state →
    ∃ t, Word.Segment image s t ∧ ReturnReady p image a ir next t

def ImplicitReturnCorrect (p : Program) (image : Image) : Prop :=
  ∀ a ir next s, StateRel p image a ir s → ir.todo = [] → ir.frame.results = [] →
    returnValues ir [] = .ok (.next next) → SafeTransition p a ir.state next.state →
    ∃ t, Word.Segment image s t ∧ ReturnReady p image a ir next t

def ReturnResumeCorrect (p : Program) (image : Image) : Prop :=
  ∀ a ir next s, ReturnReady p image a ir next s → SafeTransition p a ir.state next.state →
    ∃ t, Word.Segment image s t ∧ StateRel p image a next t

#print axioms static_of_compile
end Validator.Lower.FragmentV1.S4Homes.R3
