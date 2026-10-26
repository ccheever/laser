import S4Shape.V2.RootJoint.ProgressPieces

-- @ref LLP 0002.003#118-s4-the-route — project the strengthened joint stages to legacy progress states and name the sole obsolete recovery read.
namespace S4Shape.V2.RootJoint.LegacyStates
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootMemory RootSplit
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def names : Stages.Stage → List Name
  | .header _ | .eof => RootProgress.Literal.headerNames
  | .lineTail _ => RootProgress.Literal.lineNames
  | .afterSnapshot _ => RootProgress.Literal.snapshotNames
  | .recovery _ => RootProgress.Literal.scannedNames
  | .returned => RootProgress.Literal.outputNames

def extras : Stages.Stage → List Name
  | .afterSnapshot _ => ["refusal@6753"]
  | .recovery _ => ["indent@6095"]
  | _ => []

theorem names_subset (stage : Stages.Stage) : names stage ⊆ Stages.readNames stage++extras stage := by
  cases stage <;> dsimp only [names,Stages.readNames,extras] <;> decide +kernel

/-- The old progress relation compares indentation even after scan, when it is
no longer read. This explicit extra is not needed by the canonical replay. -/
def RecoveryIndent (stage : Stages.Stage) (c d : Config) : Prop :=
  match stage with
  | .recovery _ => c.frame.read c.state "indent@6095" = d.frame.read d.state "indent@6095"
  | _ => True

theorem state (aligned : JointStages.Aligned a stage c d) (indent : RecoveryIndent stage c d) :
    RootProgress.Literal.StatePair a (names stage) c d := by
  let pair := aligned.1.2.1
  refine ⟨pair.live,pair.callers,?_,?_,pair.memory⟩
  · intro name member; exact pair.buffers name member
  · intro name member
    rcases List.mem_append.mp (names_subset stage member) with tracked|extra
    · exact pair.reads name tracked
    · cases stage with
      | header previous => cases extra
      | lineTail base => cases extra
      | eof => cases extra
      | returned => cases extra
      | afterSnapshot base =>
        have selected : name="refusal@6753" := List.mem_singleton.mp extra
        subst name
        obtain ⟨l,s,depth,baseEq,ready⟩ := aligned.1.1
        obtain ⟨facts,current,nref,line,base,depthEq,depthBound,stack,ledger,snapshot,reads,todo⟩ := ready
        have source := reads ("refusal@6753",u32 0) (by simp)
        exact source.trans aligned.2.symm
      | recovery base =>
        have selected : name="indent@6095" := List.mem_singleton.mp extra
        subst name
        exact indent

theorem header (aligned : JointStages.Aligned a (.header previous) c d) :
    ∃ h, HeaderInv a h ∧ h.c=c ∧ RootProgress.Literal.HeaderPair a h d := by
  obtain ⟨h,hc,hprevious,inv⟩ := aligned.1.1
  refine ⟨h,inv,hc,?_,?_⟩
  · simpa only [hc,names] using state aligned trivial
  · have same : Stages.variantTasks a (.header previous) = RootProgress.Literal.headTasks previous := rfl
    simpa only [hprevious] using aligned.1.2.2.trans same

theorem line (aligned : JointStages.Aligned a (.lineTail base) c d) :
    ∃ l, LineReady a c l ∧ RootProgress.Literal.LinePair a c l d := by
  obtain ⟨l,baseEq,ready⟩ := aligned.1.1
  have same : Stages.variantTasks a (.lineTail base) =
      .stmt RootProgress.Literal.lineTail :: RootProgress.Literal.marker base a.n := rfl
  exact ⟨l,ready,state aligned trivial,by simpa only [baseEq] using aligned.1.2.2.trans same⟩

theorem snapshot (aligned : JointStages.Aligned a (.afterSnapshot base) c d) :
    ∃ l s depth, SnapshotReady a c l s depth ∧ RootProgress.Literal.SnapshotPair a c l d := by
  obtain ⟨l,s,depth,baseEq,ready⟩ := aligned.1.1
  have same : Stages.variantTasks a (.afterSnapshot base) =
      .stmt RootProgress.Literal.afterSnapshot :: RootProgress.Literal.marker base a.n := rfl
  exact ⟨l,s,depth,ready,state aligned trivial,by simpa only [baseEq] using aligned.1.2.2.trans same⟩

theorem scanned (aligned : JointStages.Aligned a (.recovery base) c d)
    (indent : RecoveryIndent (.recovery base) c d) :
    ∃ l s count depth refusal badCol, ScannedReady a c l s count depth refusal badCol ∧ RootProgress.Literal.ScannedPair a c l d := by
  obtain ⟨l,s,count,depth,refusal,badCol,baseEq,ready⟩ := aligned.1.1
  have same : Stages.variantTasks a (.recovery base) = RootProgress.Literal.recoveryTasks base a.n := rfl
  exact ⟨l,s,count,depth,refusal,badCol,ready,state aligned indent,by simpa only [baseEq] using aligned.1.2.2.trans same⟩

theorem eof (aligned : JointStages.Aligned a .eof c d) :
    Exited a c ∧ RootProgress.Literal.ExitedPair a c d :=
  ⟨aligned.1.1,state aligned trivial,aligned.1.2.2⟩

theorem initialization (o : Origin) :
    ∃ h u, HeaderInv o.af h ∧ RootProgress.Literal.HeaderPair o.af h u ∧
      Nonempty (Prefix o o.frozen o.variant h.c u) := by
  obtain ⟨t,u,walked,after⟩ := RootJoint.initialization o
  obtain ⟨h,inv,hc,paired⟩ := header (show JointStages.Aligned o.af (.header none) t u from ⟨after.aligned,trivial⟩)
  exact ⟨h,u,inv,paired,by simpa only [hc] using walked⟩

theorem terminal (aligned : JointStages.Aligned a .returned c d) :
    Nonempty (RootProgress.Literal.ReturnPair a c d) := by
  obtain ⟨s,consumed,live,callers,inputs,todo,bound⟩ := aligned.1.1
  let pair := aligned.1.2.1
  have targetInputs : Inputs d (Observation.env s consumed) := by
    intro nv member
    have named : nv.1 ∈ Stages.readNames .returned := by
      simp only [Observation.env,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl|rfl|rfl <;> simp [Stages.readNames]
    rw [←pair.reads nv.1 named]
    exact inputs nv member
  have same : Stages.variantTasks a .returned = [.stmt RootProgress.Literal.returnSetup] := rfl
  exact ⟨⟨s,consumed,bound,live,pair.live,todo,aligned.1.2.2.trans same,callers,pair.callers,
    inputs,targetInputs,RootProgress.public_initialized_of_equal pair.memory⟩⟩

#print axioms initialization
#print axioms terminal

#print axioms state
#print axioms header
#print axioms snapshot
#print axioms scanned
#print axioms eof
end S4Shape.V2.RootJoint.LegacyStates
