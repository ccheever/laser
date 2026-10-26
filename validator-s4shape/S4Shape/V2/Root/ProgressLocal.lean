import S4Shape.V2.Root.ProgressChunks
import S4Shape.V2.Root.ProgressFrame
import S4Shape.V2.Root.ProgressSubst
import S4Shape.V2.Root.ProgressReads
import S4Shape.V2.Root.ProgressPure

/-!
[inferred] Explicit local residuals for the two cleanup passes and their call
substitutions. The relation is an explicit parameter: no concrete root control
relation, or its preservation, is claimed by this assembly.
-- @ref LLP 0002.003#118-s4-the-route — keep remaining local proof obligations visible at the original semantic row.
-/
namespace S4Shape.V2.RootProgress
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

def CallHead (c : Config) : Prop :=
  ∃ destinations name args site rest,
    c.todo = .stmt (.call destinations name args site) :: rest

def InitialAlignment (related : EntryInput → EntryInput → Config → Config → Prop) : Prop :=
  AtRootEntries fun af av c d _ => Started d → related af av c d

def InternalReplay (related : Config → Config → Prop) (av : EntryInput) : Prop :=
  ∀ c d, related c d → ¬ CallHead c → (∃ t, step lexerS3 c = .next t) →
    ∃ t u, Nonempty (ReplayChunk av c d t u) ∧ related t u

def HelperReplay (related : Config → Config → Prop) (av : EntryInput) : Prop :=
  ∀ c d, related c d → CallHead c → (∃ t, step lexerS3 c = .next t) →
    ∃ t u, Nonempty (ReplayChunk av c d t u) ∧ related t u

/-- Endpoint data only. Actual return, protection and observation are closed by
replay_return_step and output_ready_of_replay. -/
def ReturnAlignment (related : Config → Config → Prop) (af : EntryInput) : Prop :=
  ∀ c d t values, related c d → step lexerS3 c = .halt (.returned values) t →
    ∃ expressions rest,
      d.todo = .stmt (.ret expressions) :: rest ∧
      evalList d.frame d.state expressions = .ok values ∧
      values.length = d.frame.results.length ∧
      (d.frame.results.zip values).all (fun (ty,v) => ty.accepts v) = true ∧
      d.callers = [] ∧ PublicInitialized af t d

/-- A concrete relation still has to be selected and proved for shapeRoot.
These hypotheses mention local prefixes, not a completed variant root run. -/
structure LocalRows (related : EntryInput → EntryInput → Config → Config → Prop) : Prop where
  initial : InitialAlignment related
  internal : EmitRefines → ScanRefines → ∀ af av, InternalReplay (related af av) av
  helpers : EmitRefines → ScanRefines → ∀ af av, HelperReplay (related af av) av
  returnData : EmitRefines → ScanRefines → ∀ af av, ReturnAlignment (related af av) af

theorem return_replay_of_alignment (related : Config → Config → Prop) (af av : EntryInput)
    (aligned : ReturnAlignment related af) : ReturnReplay related af av := by
  intro c d t values pair first
  obtain ⟨expressions,rest,todo,evaluated,arity,typed,callers,initialized⟩ :=
    aligned c d t values pair first
  exact replay_return_step af av d t expressions values rest todo evaluated arity typed callers initialized

theorem chunk_rows_of_local_rows
    (related : EntryInput → EntryInput → Config → Config → Prop)
    (rows : LocalRows related) : ChunkRows related where
  initial := rows.initial
  next := by
    intro emit scan af av c d pair first
    by_cases call : CallHead c
    · exact rows.helpers emit scan af av c d pair call first
    · exact rows.internal emit scan af av c d pair call first
  returned := fun emit scan af av =>
    return_replay_of_alignment (related af av) af av (rows.returnData emit scan af av)

theorem replay_rows_of_local_rows
    (related : EntryInput → EntryInput → Config → Config → Prop)
    (rows : LocalRows related) : Rows :=
  replay_rows_of_chunk_rows related (chunk_rows_of_local_rows related rows)

theorem root_progress_of_local_rows
    (related : EntryInput → EntryInput → Config → Config → Prop)
    (rows : LocalRows related) : EmitRefines → ScanRefines → RootCompletes :=
  root_progress_of_chunk_rows related (chunk_rows_of_local_rows related rows)

#print axioms return_replay_of_alignment
#print axioms replay_rows_of_local_rows
#print axioms root_progress_of_local_rows
end S4Shape.V2.RootProgress
