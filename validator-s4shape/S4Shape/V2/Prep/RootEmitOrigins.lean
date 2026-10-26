import S4Shape.V2.Prep.RootEmitOccurrences
import S4Shape.V2.Prep.RootSnapshotEmitCheckpoint
import S4Shape.V2.Prep.RootPushEmitCheckpoint
import S4Shape.V2.Prep.RootPopEmitCheckpoint
import S4Shape.V2.Prep.RootNewlineCheckpoint
import S4Shape.V2.Prep.RootEofDedentCheckpoint
import S4Shape.V2.Prep.EpochAdmission

-- @ref LLP 0002.003#118-s4-the-route — all non-final root emit admissions are constructed from named existing S3 stage contexts; only their source provenance remains a row hypothesis.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootSplit RootSplit.Structural RootSplit.Snapshot RootSplit.IndentScan
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 65536
set_option maxHeartbeats 4000000

inductive RootEmitContext (a : EntryInput) (point : Config) : RootEmitSite → Prop
  | snapshot {s : LexState} {count : Nat} {tail : List Task} :
      Current a point s count → Credit a s.ntok 1 → point.todo = .stmt fallbackNewline :: tail →
      RootEmitContext a point .snapshot
  | push {l : Line} {s : LexState} {count savedDepth top : Nat} {suffix : List Task} :
      LineContext a point l s count savedDepth → IndentStack a point a.scratch count s.base → Ledger a s count →
      levelIndent point a.scratch (count-1) < l.pos-s.base →
      CoreRules.Symbolic.Agrees point.frame point.state (pushAdmittedEnv s count (l.pos-s.base) top l.finish l.pos) →
      point.todo = .stmt pushBranch :: afterIndentTasks suffix → RootEmitContext a point .push
  | pop {l : Line} {s : LexState} {count savedDepth i available : Nat} {tail : List Task} :
      LineContext a point l s count savedDepth → Credit a s.ntok (available-i) → i < available →
      point.todo = .stmt (loopBody dedentLoop) :: tail → RootEmitContext a point .pop
  | newline {s : LexState} {count finish : Nat} {tail : List Task} :
      Current a point s count → s.base ≤ finish → finish ≤ a.n → Inputs point [("end@5725",u64 finish)] →
      Credit a s.ntok (if s.nref = 0 then 1 else 0) → point.todo = .stmt newlineYes :: tail →
      RootEmitContext a point .newline
  | eofDedent {s : LexState} {count consumed i : Nat} {tail : List Task} :
      Eof.Ready a point s count consumed (count-i+1) → Inputs point (Eof.loopEnv a s count consumed i) →
      s.nref = 0 → 1 ≤ i → i < count → point.todo = .stmt Eof.loopBody :: tail →
      RootEmitContext a point .eofDedent

 theorem root_emit_checkpoint_of_context
    (pre : RootPre a entry)
    (reached : Steps lexerS3 steps {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} point)
    (same : point.frame = entry.frame) (context : RootEmitContext a point occurrence) :
    ∃ p n, Steps lexerS3 n point p ∧ p.frame = point.frame ∧ p.state.nextCell = point.state.nextCell ∧
      EmitSiteFacts .root a entry p (rootWrites a) := by
  cases context with
  | snapshot current credit pending => exact root_snapshot_emit_checkpoint pre reached same current credit pending
  | push ctx stack ledger larger agree pending => exact root_push_emit_checkpoint pre reached same ctx stack ledger larger agree pending
  | pop ctx credit more pending => exact root_pop_emit_checkpoint pre reached same ctx credit more pending
  | newline current ordered upper reads credit pending => exact root_newline_checkpoint pre reached same current ordered upper reads credit pending
  | eofDedent ready reads enabled lower inside pending => exact root_eof_dedent_checkpoint pre reached same ready reads enabled lower inside pending

/-- A source-only cover by an actual earlier S3 stage state. The stage proofs
construct every emit precondition, continuation, footprint and prepared entry. -/
def RootEmitContextOrigins (occurrence : RootEmitSite) : Prop :=
  ∀ (a : EntryInput) (entry c : Config) count, RootPre a entry →
    Steps lexerS3 count {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} c →
    c.frame = entry.frame → ∀ rest, c.todo = .stmt occurrence.statement :: rest →
      ∃ (point : Config) (prefixCount : Nat),
        Steps lexerS3 prefixCount {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} point ∧
        point.frame = entry.frame ∧ RootEmitContext a point occurrence ∧ NoAllocationSourcePrefix point c

 theorem root_emit_source_row_of_context_origins (origins : RootEmitContextOrigins occurrence) :
    RootEmitSourceRow occurrence := by
  intro a entry c count pre reached same rest pending
  obtain ⟨point,prefixCount,prefix_,frame,context,epoch⟩ := origins a entry c count pre reached same rest pending
  have checkpoint := root_emit_checkpoint_of_context pre prefix_ frame context
  cases occurrence <;> exact emit_admission_on_source_epoch checkpoint epoch pending

 theorem root_other_emit_of_context_origins
    (origins : ∀ occurrence, occurrence ≠ .finalEof → RootEmitContextOrigins occurrence) : RootOtherEmitResources :=
  root_other_emit_of_occurrence_rows
    (root_emit_source_row_of_context_origins (origins .snapshot (by decide)))
    (root_emit_source_row_of_context_origins (origins .push (by decide)))
    (root_emit_source_row_of_context_origins (origins .pop (by decide)))
    (root_emit_source_row_of_context_origins (origins .newline (by decide)))
    (root_emit_source_row_of_context_origins (origins .eofDedent (by decide)))

#print axioms root_emit_checkpoint_of_context
#print axioms root_emit_source_row_of_context_origins
#print axioms root_other_emit_of_context_origins
end S4Shape.Callee
