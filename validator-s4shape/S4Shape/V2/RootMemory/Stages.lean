import S4Shape.V2.RootMemory.CallLockstep
import S4Shape.V2.RootMemory.InitialScalar

-- @ref LLP 0002.003#118-s4-the-route — pin residual replay rows to the frozen S3 stages and corresponding literal continuations.
namespace S4Shape.V2.RootMemory.Stages
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option maxRecDepth 32768
set_option maxHeartbeats 2000000

def outer : Stmt := match shapeRoot.body with
  | .seq _ (.seq _ (.seq _ (.seq (.seq _ (.seq loop _)) _))) => loop
  | _ => .skip
def eof : Stmt := match shapeRoot.body with
  | .seq _ (.seq _ (.seq _ (.seq (.seq _ (.seq _ eof)) _))) => eof
  | _ => .skip
def prep : Stmt := match outer with | .while p _ _ _ => p | _ => .skip
def condition : Expr := match outer with | .while _ e _ _ => e | _ => .lit (.bool false)
def annotation : LoopAnn := match outer with
  | .while _ _ ann _ => ann
  | _ => ⟨"unreachable",[],.lit (u64 0),⟨"",0,0,[]⟩,[],[],[]⟩
def body : Stmt := match outer with | .while _ _ _ b => b | _ => .skip
def lineTail : Stmt := RootSplit.right body
def afterSnapshot : Stmt := RootSplit.right lineTail
def recovery : Stmt := RootSplit.right (RootSplit.left (RootSplit.right (RootSplit.right afterSnapshot)))
def advance : Stmt := RootSplit.right (RootSplit.right (RootSplit.right afterSnapshot))
def outerRest : List Task := [.stmt eof,.stmt Return.setup]
def headTasks (previous : Option (List Nat)) : List Task :=
  .loopHead prep condition annotation body previous :: outerRest
def marker (base n : Nat) : List Task :=
  .loopNext prep condition annotation body [n-base] :: outerRest

theorem outer_shape : outer = .while prep condition annotation body := rfl
theorem condition_shape : condition =
    .binary .lt .unsigned (.local "s@5117.base") (.local "n@4773") := rfl
theorem after_snapshot_shape : afterSnapshot =
    .seq (RootSplit.left afterSnapshot) (.seq (RootSplit.left (RootSplit.right afterSnapshot))
      (.seq (.seq (RootSplit.left (RootSplit.left (RootSplit.right (RootSplit.right afterSnapshot)))) recovery) advance)) := rfl

inductive Stage where
  | header (previous : Option (List Nat))
  | lineTail (base : Nat)
  | afterSnapshot (base : Nat)
  | recovery (base : Nat)
  | eof
  | returned

def coreNames : List Name :=
  ["n@4773","tok_cap@4807","s@5117.ntok","s@5117.nref","s@5117.depth",
   "s@5117.line","s@5117.base","s@5117.seen","s@5117.first","s@5117.second",
   "count@5214","consumed@5293"]
def lineNames : List Name := ["pos@5780","end@5725","next@5638","tab@5805"]

/-- Compare the named source inputs live at this stage. Temporary aliases
inside a stage remain local replay obligations; stale locals are unconstrained. -/
def readNames : Stage → List Name
  | .header _ | .eof => coreNames
  | .lineTail _ => coreNames ++ lineNames
  | .afterSnapshot _ => coreNames ++ lineNames ++ ["indent@6095","saved_count@6571","saved_depth@6599"]
  | .recovery _ => coreNames ++ lineNames ++
    ["saved_count@6571","saved_depth@6599","refusal@6753","bad_col@6782"]
  | .returned => ["s@5117.ntok","s@5117.nref","consumed@5293"]

structure StatePair (af : EntryInput) (stage : Stage) (c d : Config) : Prop where
  memory : PublicEqual (Public af) c d
  buffers : ∀ name ∈ ["b","toks","refs","levels","saved","$threshold"],
    c.frame.buffer name = d.frame.buffer name
  live : LiveFrame shapeRoot d
  callers : d.callers = []
  reads : ∀ name ∈ readNames stage, c.frame.read c.state name = d.frame.read d.state name
  bufferDistinct : distinct (d.frame.buffers.map (·.name)) = true

def SourceAt (af : EntryInput) (c : Config) : Stage → Prop
  | .header previous => ∃ h : RootSplit.Head, h.c = c ∧ h.previous = previous ∧ RootSplit.HeaderInv af h
  | .lineTail base => ∃ l : RootSplit.Line, l.header.s.base = base ∧ RootSplit.LineReady af c l
  | .afterSnapshot base => ∃ l s depth, l.header.s.base = base ∧ RootSplit.SnapshotReady af c l s depth
  | .recovery base => ∃ l s count depth refusal badCol,
    l.header.s.base = base ∧ RootSplit.ScannedReady af c l s count depth refusal badCol
  | .eof => RootSplit.Exited af c
  | .returned => ∃ s : LexState, ∃ consumed : Nat,
      LiveFrame LaserFragment.fn_935 c ∧ c.callers = [] ∧
      Lexer.Inputs c (RootSplit.Observation.env s consumed) ∧
      c.todo = [.stmt RootSplit.returnSetup] ∧ s.nref < 2^64

def variantTasks (af : EntryInput) : Stage → List Task
  | .header previous => headTasks previous
  | .lineTail base => .stmt lineTail :: marker base af.n
  | .afterSnapshot base => .stmt afterSnapshot :: marker base af.n
  | .recovery base => .stmt recovery :: .stmt advance :: marker base af.n
  | .eof => outerRest
  | .returned => [.stmt Return.setup]

def Aligned (af : EntryInput) (stage : Stage) (c d : Config) : Prop :=
  SourceAt af c stage ∧ StatePair af stage c d ∧ d.todo = variantTasks af stage

def Entry (af av : EntryInput) (c d : Config) : Prop :=
  RootPre af c ∧ Nonempty (EntryPair LaserFragment.fn_935 shapeRoot (Public af) c d) ∧
  FragmentV1Machine.SameCaller lexerS3 af av c.state.mem d.state.mem ∧
  InputContract shapeProgram av d.state.mem ∧ PoolsReady av d ∧ Prepared d

def Related (af av : EntryInput) (c d : Config) : Prop := Entry af av c d ∨ ∃ stage, Aligned af stage c d

def To (af : EntryInput) (allowed : Stage → Prop) (c d : Config) : Prop :=
  ∃ stage, allowed stage ∧ Aligned af stage c d

def HeaderOrExit : Stage → Prop
  | .header _ | .eof => True
  | _ => False
def PhysicalExit : Stage → Prop
  | .header _ | .lineTail _ | .eof => True
  | _ => False

def StageTransition (af : EntryInput) (sourceStage : Stage) (allowed : Stage → Prop)
    (branch : Config → Prop := fun _ => True) : Prop :=
  ∀ c d, Aligned af sourceStage c d → branch c →
    ∃ t u, Nonempty (ByteLockstep.Chunk (rootWrites af) c d t u) ∧ To af allowed t u

/-- Each remaining hypothesis is one concrete frozen/literal stage replay.
The scalar/store/return/cell lemmas imported above discharge local pieces;
none is asserted to discharge these stage transitions. -/
structure Rows : Prop where
  initialization : EmitRefines → ScanRefines → ∀ af av c d, Entry af av c d →
    ∃ t u, Nonempty (ByteLockstep.Chunk (rootWrites af) c d t u) ∧ Aligned af (.header none) t u
  physical : EmitRefines → ScanRefines → ∀ af previous, StageTransition af (.header previous) PhysicalExit
  snapshot : EmitRefines → ScanRefines → ∀ af base,
    StageTransition af (.lineTail base) (fun stage => stage = .afterSnapshot base)
  indentationScan : EmitRefines → ScanRefines → ∀ af base,
    StageTransition af (.afterSnapshot base) (fun stage => stage = .recovery base)
  refusal : EmitRefines → ScanRefines → ∀ af base,
    StageTransition af (.recovery base) HeaderOrExit
      (fun c => c.frame.read c.state "refusal@6753" ≠ .ok (u32 0))
  success : EmitRefines → ScanRefines → ∀ af base,
    StageTransition af (.recovery base) HeaderOrExit
      (fun c => c.frame.read c.state "refusal@6753" = .ok (u32 0))
  eof : EmitRefines → ScanRefines → ∀ af,
    StageTransition af .eof (fun stage => stage = .returned)

end S4Shape.V2.RootMemory.Stages
