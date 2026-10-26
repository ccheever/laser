import S4Shape.V2.Root.ProgressLiteralInit
import S4Shape.V2.Root.ProgressLiteralReturn
import Validator.Showcase.LexerCore.Composition

/-!
[inferred] Concrete root replay boundaries use the frozen stage invariants.
Every open row produces actual frozen and variant prefixes between fixed tasks;
relation selection, terminal execution, and fuel independence are not hidden
parameters. Only live reads at a boundary are compared.
-- @ref LLP 0002.003#118-s4-the-route — specialize lockstep replay to this literal root and the proved frozen stages.
-/
namespace S4Shape.V2.RootProgress.Literal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open Hoare.CoreRules
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

/-- The input/address facts are static; initial memories need not agree outside
public regions and the two private-frame addresses may differ. -/
def ReplayContext (af av : EntryInput) : Prop :=
  (∃ mf mv, FragmentV1Machine.SameCaller lexerS3 af av mf mv) ∧
  (∃ memory, InputContract shapeProgram av memory) ∧
  ∀ pool ∈ shapeProgram.constants,
    ∃ placement, av.pools.find? (·.name == pool.name) = some placement ∧
      (RootSplit.Init.frame af).buffer pool.name = .ok ⟨pool.name,pool.name,.constant,
        placement.base,pool.bytes.length,"u8",false⟩

/-- EntryPair and PoolsReady pin the same selected immutable descriptors. SameCaller
alone permits different pool placements and is insufficient for later calls. -/
theorem replay_context_of_entry (af av : EntryInput) (c d : Config) (pre : RootPre af c)
    (entries : EntryPair LaserFragment.fn_935 shapeRoot (Public af) c d)
    (same : FragmentV1Machine.SameCaller lexerS3 af av c.state.mem d.state.mem)
    (contract : InputContract shapeProgram av d.state.mem) (pools : PoolsReady av d) : ReplayContext af av := by
  refine ⟨⟨c.state.mem,d.state.mem,same⟩,⟨d.state.mem,contract⟩,?_⟩
  intro pool member
  obtain ⟨placement,selected,descriptor,_bytes⟩ := pools pool member
  have sourceMember : pool ∈ lexerS3.constants := by rw [← constants_eq]; exact member
  have sourceDescriptor := entries.constants pool sourceMember
  obtain ⟨_,m,input,start⟩ := pre
  have canonical := RootSplit.Init.entry_config start
  have sourceFrame : c.frame = RootSplit.Init.frame af := by rw [canonical]; rfl
  rw [sourceFrame] at sourceDescriptor
  exact ⟨placement,selected,sourceDescriptor.trans descriptor⟩

def headerNames : List Name := RootSplit.Observation.keep
def lineNames : List Name := headerNames ++ ["pos@5780","end@5725","next@5638","tab@5805"]
def snapshotNames : List Name := lineNames ++ ["indent@6095","saved_count@6571","saved_depth@6599","refusal@6753"]
def scannedNames : List Name := snapshotNames ++ ["bad_col@6782"]
def outputNames : List Name := ["s@5117.ntok","s@5117.nref","consumed@5293"]
def descriptorNames : List Name := ["b","toks","refs","levels","saved","$threshold"]

structure StatePair (a : EntryInput) (names : List Name) (c d : Config) : Prop where
  live : LiveFrame shapeRoot d
  callers : d.callers = []
  descriptors : ∀ name ∈ descriptorNames, c.frame.buffer name = d.frame.buffer name
  reads : ∀ name ∈ names, c.frame.read c.state name = d.frame.read d.state name
  memory : PublicEqual (Public a) c d

def HeaderPair (a : EntryInput) (h : RootSplit.Head) (d : Config) : Prop :=
  StatePair a headerNames h.c d ∧ d.todo = headTasks h.previous

def LinePair (a : EntryInput) (c : Config) (l : RootSplit.Line) (d : Config) : Prop :=
  StatePair a lineNames c d ∧ d.todo = .stmt lineTail :: marker l.header.s.base a.n

def SnapshotPair (a : EntryInput) (c : Config) (l : RootSplit.Line) (d : Config) : Prop :=
  StatePair a snapshotNames c d ∧ d.todo = .stmt afterSnapshot :: marker l.header.s.base a.n

def ScannedPair (a : EntryInput) (c : Config) (l : RootSplit.Line) (d : Config) : Prop :=
  StatePair a scannedNames c d ∧ d.todo = recoveryTasks l.header.s.base a.n

def ExitedPair (a : EntryInput) (c d : Config) : Prop :=
  StatePair a headerNames c d ∧ d.todo = outerRest

def EofPair (a : EntryInput) (c d : Config) : Prop :=
  StatePair a outputNames c d ∧ d.todo = [.stmt returnSetup]

def ProgressPair (a : EntryInput) (oldBase : Nat) (c d : Config) : Prop :=
  (RootSplit.Exited a c ∧ ExitedPair a c d) ∨
  ∃ h, RootSplit.HeaderInv a h ∧ h.c = c ∧ oldBase < h.s.base ∧ HeaderPair a h d

def PhysicalPair (a : EntryInput) (h : RootSplit.Head) (c d : Config) : Prop :=
  ProgressPair a h.s.base c d ∨
  ∃ l, l.header = h ∧ RootSplit.LineReady a c l ∧ LinePair a c l d

/-- Only the two stores, consumed assignment and header entry remain after the
proved scalar prefix. The produced frozen path and its first header are explicit. -/
def InitialStoresReplay : Prop :=
  AtRootEntries fun af av c d _ => Started d → ∀ u, StoresReady af d u →
    ∃ h v, RootSplit.Path af c h.c ∧ RootSplit.HeaderInv af h ∧
      Nonempty (ReplayPrefix av u v) ∧ HeaderPair af h v

def PhysicalReplay (af av : EntryInput) : Prop :=
  ∀ h d, RootSplit.HeaderInv af h → HeaderPair af h d →
    ∃ c u, RootSplit.Path af h.c c ∧ Nonempty (ReplayPrefix av d u) ∧ PhysicalPair af h c u

def SnapshotReplay (af av : EntryInput) : Prop :=
  ∀ c l d, RootSplit.LineReady af c l → LinePair af c l d →
    ∃ t s depth u, RootSplit.Path af c t ∧ RootSplit.SnapshotReady af t l s depth ∧
      Nonempty (ReplayPrefix av d u) ∧ SnapshotPair af t l u

def IndentationScanReplay (af av : EntryInput) : Prop :=
  ∀ c l s depth d, RootSplit.SnapshotReady af c l s depth → SnapshotPair af c l d →
    ∃ t after count refusal badCol u, RootSplit.Path af c t ∧
      RootSplit.ScannedReady af t l after count depth refusal badCol ∧
      Nonempty (ReplayPrefix av d u) ∧ ScannedPair af t l u

def RecoveryReplay (af av : EntryInput) : Prop :=
  ∀ c l s count depth refusal badCol d,
    RootSplit.ScannedReady af c l s count depth refusal badCol → refusal ≠ 0 → ScannedPair af c l d →
    ∃ t u, RootSplit.Path af c t ∧ Nonempty (ReplayPrefix av d u) ∧ ProgressPair af l.header.s.base t u

def StructuralReplay (af av : EntryInput) : Prop :=
  ∀ c l s count depth refusal badCol d,
    RootSplit.ScannedReady af c l s count depth refusal badCol → refusal = 0 → ScannedPair af c l d →
    ∃ t u, RootSplit.Path af c t ∧ Nonempty (ReplayPrefix av d u) ∧ ProgressPair af l.header.s.base t u

def EofReplay (af av : EntryInput) : Prop :=
  ∀ c d, RootSplit.Exited af c → ExitedPair af c d →
    ∃ t u, RootSplit.Path af c t ∧ RootSplit.EofReady af t ∧
      Nonempty (ReplayPrefix av d u) ∧ EofPair af t u

/-- Each field is a region of the quoted root, with a fixed relation and exact
source endpoints. No field assumes a returned shapeRoot execution. -/
structure RegionRows : Prop where
  initialStores : InitialStoresReplay
  physical : EmitRefines → ScanRefines → ∀ af av, ReplayContext af av → PhysicalReplay af av
  snapshot : EmitRefines → ScanRefines → ∀ af av, ReplayContext af av → SnapshotReplay af av
  indentationScan : EmitRefines → ScanRefines → ∀ af av, ReplayContext af av → IndentationScanReplay af av
  recovery : EmitRefines → ScanRefines → ∀ af av, ReplayContext af av → RecoveryReplay af av
  structural : EmitRefines → ScanRefines → ∀ af av, ReplayContext af av → StructuralReplay af av
  eof : EmitRefines → ScanRefines → ∀ af av, ReplayContext af av → EofReplay af av

/-- Source resource facts and three retained reads supply the already-proved
terminal relation; no separate returnData hypothesis remains. -/
theorem return_pair_of_eof (af : EntryInput) (c d : Config)
    (ready : RootSplit.EofReady af c) (paired : EofPair af c d) : Nonempty (ReturnPair af c d) := by
  obtain ⟨s,count,consumed,live,callers,resources,bound,full,consumedRead,todo⟩ := ready
  have inputs : Inputs c (RootSplit.Observation.env s consumed) := by
    intro nv member
    simp only [RootSplit.Observation.env,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact resources.2.2.1 _ (by simp [LexState.values])
    · exact resources.2.2.1 _ (by simp [LexState.values])
    · exact consumedRead _ (by simp)
  have variantReads : Inputs d (RootSplit.Observation.env s consumed) := by
    intro nv member
    have name : nv.1 ∈ outputNames := by
      simp only [RootSplit.Observation.env,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl | rfl <;> simp [outputNames]
    rw [← paired.1.reads nv.1 name]
    exact inputs nv member
  exact ⟨⟨s,consumed,by have := resources.2.1.2.1; omega,
    live,paired.1.live,todo,paired.2,callers,paired.1.callers,inputs,variantReads,
    public_initialized_of_equal paired.1.memory⟩⟩

#print axioms return_pair_of_eof
end S4Shape.V2.RootProgress.Literal
