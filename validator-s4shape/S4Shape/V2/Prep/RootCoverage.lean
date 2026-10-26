import S4Shape.V2.Prep.RootEofSource
import Validator.Showcase.LexerCore.Composition

-- @ref LLP 0002.003#118-s4-the-route — cover every root call by an actual interval of S3's staged outer-loop execution, once for all resource rows.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootSplit
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

/-- The existing S3 assertions at the entrances to the root's seven stages. -/
inductive RootStageStart (a : EntryInput) (entry : Config) : Config → Prop
  | initialization : RootPre a entry → RootStageStart a entry entry
  | physical (h : Head) : HeaderInv a h → RootStageStart a entry h.c
  | snapshot {c : Config} (l : Line) : LineReady a c l → RootStageStart a entry c
  | indentation {c : Config} (l : Line) (s : LexState) (depth : Nat) :
      SnapshotReady a c l s depth → RootStageStart a entry c
  | recovery {c : Config} (l : Line) (s : LexState) (count depth refusal badCol : Nat) :
      ScannedReady a c l s count depth refusal badCol → refusal ≠ 0 → RootStageStart a entry c
  | structural {c : Config} (l : Line) (s : LexState) (count depth refusal badCol : Nat) :
      ScannedReady a c l s count depth refusal badCol → refusal = 0 → RootStageStart a entry c
  | eof {c : Config} : Exited a c → RootStageStart a entry c

/-- A finite decomposition of a real execution; each interval retains its
original S3 precondition, safety, effects, and exact continuation. -/
inductive RootStageTrace (a : EntryInput) (entry : Config) : Nat → Config → Config → Prop
  | nil (c : Config) : RootStageTrace a entry 0 c c
  | cons {c m t : Config} {n : Nat} (context : RootStageStart a entry c) (path : Path a c m) :
      RootStageTrace a entry n m t → RootStageTrace a entry (path.count+n) c t

theorem RootStageTrace.append (first : RootStageTrace a entry n c m)
    (second : RootStageTrace a entry k m t) : RootStageTrace a entry (n+k) c t := by
  induction first with
  | nil => simpa only [Nat.zero_add] using second
  | cons context path tail ih => simpa only [Nat.add_assoc] using RootStageTrace.cons context path (ih second)

theorem root_line_stage_trace (a : EntryInput) (entry : Config) (h : Head) (inv : HeaderInv a h) :
    ∃ c n, Path a h.c c ∧ RootStageTrace a entry n h.c c ∧ Progressed a h.s.base c := by
  obtain ⟨c,front,result⟩ := physical_line_step a (helper_summaries a) h inv
  rcases result with complete | ⟨l,header,lineReady⟩
  · exact ⟨c,_,front,.cons (.physical h inv) front (.nil c),complete⟩
  · obtain ⟨t,s,depth,copied,saved⟩ := snapshot_step a (helper_summaries a) c l lineReady
    obtain ⟨u,after,count,refusal,badCol,scanned,ready⟩ :=
      indentation_scan_step a (helper_summaries a) (scan_line_summary a (helper_summaries a)) t l s depth saved
    have next : ∃ v n, Path a u v ∧ RootStageTrace a entry n u v ∧ Progressed a l.header.s.base v := by
      by_cases zero : refusal = 0
      · obtain ⟨v,finished,progress⟩ := structural_success_step a (helper_summaries a) u l after count depth refusal badCol ready zero
        exact ⟨v,_,finished,.cons (.structural l after count depth refusal badCol ready zero) finished (.nil v),progress⟩
      · obtain ⟨v,finished,progress⟩ := refusal_recovery_step a u l after count depth refusal badCol ready zero
        exact ⟨v,_,finished,.cons (.recovery l after count depth refusal badCol ready zero) finished (.nil v),progress⟩
    obtain ⟨v,_,finished,trace,progress⟩ := next
    exact ⟨v,_,front.trans (copied.trans (scanned.trans finished)),
      .cons (.physical h inv) front (.cons (.snapshot l lineReady) copied
        (.cons (.indentation l s depth saved) scanned trace)),by simpa only [header] using progress⟩

theorem root_outer_stage_trace (a : EntryInput) (entry : Config) :
    ∀ h, HeaderInv a h → ∃ t n, Path a h.c t ∧ RootStageTrace a entry n h.c t ∧ Exited a t := by
  suffices ∀ rank h, a.n-h.s.base = rank → HeaderInv a h →
      ∃ t n, Path a h.c t ∧ RootStageTrace a entry n h.c t ∧ Exited a t by
    intro h inv
    exact this _ h rfl inv
  intro rank
  induction rank using Nat.strongRecOn with
  | ind rank ih =>
    intro h rankEq inv
    obtain ⟨c,_,path,trace,progress⟩ := root_line_stage_trace a entry h inv
    rcases progress with exited | ⟨next,nextInv,same,advanced⟩
    · exact ⟨c,_,path,trace,exited⟩
    · have bounded : next.s.base ≤ a.n := nextInv.1.2.1.2.2.2.2.1
      have decrease : a.n-next.s.base < rank := by omega
      obtain ⟨t,_,rest,tail,exited⟩ := ih (a.n-next.s.base) decrease next rfl nextInv
      subst c
      exact ⟨t,_,path.trans rest,trace.append tail,exited⟩

theorem root_stage_trace (pre : RootPre a entry) :
    ∃ t n, Path a entry t ∧ RootStageTrace a entry n entry t ∧ EofReady a t := by
  obtain ⟨head,initialized,inv,_,_,_⟩ := root_initialization a entry pre
  obtain ⟨e,_,loop,trace,exited⟩ := root_outer_stage_trace a entry head inv
  obtain ⟨t,finish,ready⟩ := eof_step a (helper_summaries a) e exited
  exact ⟨t,_,initialized.trans (loop.trans finish),
    .cons (.initialization pre) initialized (trace.append (.cons (.eof exited) finish (.nil t))),ready⟩

/-- Locate a strict prefix in one interval of a staged path. The prefix is
transported to the caller's original outer continuation without changing state. -/
theorem RootStageTrace.steps (trace : RootStageTrace a entry n c t) : Steps lexerS3 n c t := by
  induction trace with
  | nil => exact .refl _
  | cons context path tail ih => exact path.steps.trans ih

theorem RootStageTrace.locate (trace : RootStageTrace a entry total initial terminal)
    (reached : Steps lexerS3 count (outerSuffix suffix initial) c)
    (before : count < total) :
    ∃ point finish, ∃ interval : Path a point finish, ∃ prior localCount,
      Steps lexerS3 prior initial point ∧ RootStageStart a entry point ∧
      Steps lexerS3 localCount (outerSuffix suffix point) c ∧ localCount < interval.count := by
  induction trace generalizing count with
  | nil => omega
  | cons context first tail ih =>
    by_cases early : count < first.count
    · exact ⟨_,_,first,0,count,.refl _,context,reached,early⟩
    · have remaining := cancel_prefix (steps_outerSuffix (suffix := suffix) first.steps) reached (by omega)
      obtain ⟨point,finish,interval,prior,localCount,prefix_,context',localPath,within⟩ :=
        ih remaining (by omega)
      exact ⟨point,finish,interval,_,localCount,first.steps.trans prefix_,context',localPath,within⟩

theorem root_source_initial_eq (pre : RootPre a entry) :
    outerSuffix entry.todo entry = {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} := by
  obtain ⟨_,m,contract,started⟩ := pre
  rw [RootSplit.Init.entry_config started]
  rfl

def rootNoCalls : Stmt → Bool
  | .call .. => false
  | _ => true

theorem root_return_no_calls : HeadTasks rootNoCalls [.stmt returnSetup] := by
  constructor <;> decide +kernel

/-- Every pending call in the original root activation lies strictly inside a
stage of the S3 execution. Initialization, all repeated physical lines, both
recovery routes, EOF, and the call-free return suffix are covered. -/
theorem root_source_stage_coverage (pre : RootPre a entry)
    (reached : Steps lexerS3 count {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} c)
    (same : c.frame = entry.frame)
    (pending : c.todo = .stmt (.call dst name args site) :: rest) :
    ∃ point finish, ∃ interval : Path a point finish, ∃ prior localCount,
      Steps lexerS3 prior entry point ∧ RootStageStart a entry point ∧
      Steps lexerS3 localCount (outerSuffix entry.todo point) c ∧ localCount < interval.count := by
  obtain ⟨t,total,path,trace,ready⟩ := root_stage_trace pre
  have initial := root_source_initial_eq pre
  have reached' : Steps lexerS3 count (outerSuffix entry.todo entry) c := by rwa [initial]
  by_cases before : count < total
  · exact trace.locate reached' before
  · have tail := cancel_prefix (steps_outerSuffix (suffix := entry.todo) trace.steps) reached' (by omega)
    obtain ⟨s,count',consumed,live,callers,resources,bounded,full,reads,todo⟩ := ready
    have old := root_oldActivation (root_pre_ready pre)
    have frame : (outerSuffix entry.todo t).frame = entry.frame := path.effect.1
    have initialScope : ScopeInvariant entry.frame entry.todo (HeadTasks rootNoCalls) (outerSuffix entry.todo t) := by
      refine ⟨fun _ => ⟨[.stmt returnSetup],?_,root_return_no_calls⟩,?_⟩
      · simp only [outerSuffix,callers,List.isEmpty_nil,ite_true,todo,List.cons_append,List.nil_append]
      · intro saved member _
        simp only [outerSuffix,callers,outerCallers,List.not_mem_nil] at member
    have bound : entry.state.nextCell ≤ (outerSuffix entry.todo t).state.nextCell := by
      change entry.state.nextCell ≤ t.state.nextCell
      exact steps_nextCell_mono trace.steps
    have scope := headSyntax_steps old bound initialScope tail
    have heads := source_scope_head scope same pending
    cases heads

#print axioms root_stage_trace
#print axioms root_source_stage_coverage
end S4Shape.Callee
