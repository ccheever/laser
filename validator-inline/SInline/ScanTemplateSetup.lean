import SInline.ScanQuotedFacts
import SInline.ScanControl
import SInline.CorePureControl
import SInline.ScanTaskPair
import S4Shape.V2.ScanJoint.SitesTemplateCoordinates

-- @ref LLP 0002.003#118-s4-the-route — execute the unchanged template snapshots in the inline frame and retain source coordinates for the helper call.
namespace SInline.ScanTemplateSetup
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape.V2 ScanJoint ScanJoint.Quoted ScanJoint.Quoted.Template
open ScanProgress (Sync)
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
structure Point {o : ScanProgress.Origin} {entry : Config} {b : ScanBody.Point o entry}
    (q : ScanQuotedEntry.Point o entry b startF startV .template (arm false .template) (arm true .template)) where
  frozen : Config
  actual : Config
  path : ScanRelation.PairedPath o q.frozen q.actual frozen actual
  sync : Sync o frozen (PrivateProjection.config shapeScan.locals.length entry.state actual) b.logical.current b.logical.cursor
  live : LiveFrame inlineScan actual
  effect : Effect inlineScan entry actual (scanWrites o.af o.initial o.start o.finish) scanMutable
  frozenKnown : Inputs frozen (Color.coordinates b.logical.cursor b.logical.cursor o.finish o.initial.base)
  actualKnown : Inputs actual (Color.coordinates b.logical.cursor b.logical.cursor o.finish o.initial.base)
  frozenArguments : Inputs frozen [("$callArgument258",u64 b.logical.cursor),("$callArgument259",u64 o.finish),("$callArgument260",u64 b.logical.current.ntok)]
  frozenScratch : frozen.frame.read frozen.state "scratch_start@3421" = .ok (u64 b.logical.current.ntok)
  actualScratch : actual.frame.read actual.state "scratch_start@3421" = .ok (u64 b.logical.current.ntok)
  frozenTodo : frozen.todo = .stmt (call false) :: .stmt (copies false) :: .stmt (post false) :: Identifier.commitRest false o b.logical
  actualTodo : actual.todo = .stmt (call true) :: .stmt (copies true) :: .stmt (post true) :: ScanNondash.commitRest o entry b

 theorem arm_unchanged : ScanCode.rewrite (arm true .template) = arm true .template := by rfl

 theorem setup (o : ScanProgress.Origin) (entry : Config) (originFrame : o.variant = Projection.config shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (b : ScanBody.Point o entry)
    (q : ScanQuotedEntry.Point o entry b startF startV .template (arm false .template) (arm true .template)) : Nonempty (Point q) := by
  have base : b.logical.current.base = o.initial.base := by
    obtain ⟨_,_,_,_,_,_,_,_,_,base,_⟩ := q.sync.frozenInv
    exact base
  let tailF := .stmt (post false) :: Identifier.commitRest false o b.logical
  let tailV := .stmt (post true) :: ScanNondash.commitRest o entry b
  let innerF := Stmt.seq (.seq (argument false) (call false)) (copies false)
  let innerV := Stmt.seq (.seq (argument true) (call true)) (copies true)
  let f0 := {q.frozen with todo := .stmt (.seq (before false) innerF) :: tailF}
  let v0 := {q.actual with todo := .stmt (.seq (before true) innerV) :: tailV}
  have p0 : ScanRelation.PairedPath o q.frozen q.actual f0 v0 := ScanTaskPair.seq o q.frozen q.actual
    (q.frozenTodo.trans (congrArg (fun s => Task.stmt s :: Identifier.commitRest false o b.logical) (arm_shape false)))
    ((q.actualTodo.trans (congrArg (fun s => Task.stmt s :: ScanNondash.commitRest o entry b) arm_unchanged)).trans (congrArg (fun s => Task.stmt s :: ScanNondash.commitRest o entry b) (arm_shape true)))
  let f1 := {q.frozen with todo := .stmt (before false) :: .stmt innerF :: tailF}
  let v1 := {q.actual with todo := .stmt (before true) :: .stmt innerV :: tailV}
  have p1 : ScanRelation.PairedPath o f0 v0 f1 v1 := ScanTaskPair.seq o f0 v0 rfl rfl
  have inputF : Inputs f1 (ScanSplit.Quoted.templateInput b.logical.current.ntok b.logical.cursor o.finish) := by
    intro nv member
    simp only [ScanSplit.Quoted.templateInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact Identifier.frozen_state_inputs q.sync _ (by simp [LexState.values])
    · exact Identifier.frozen_state_inputs q.sync _ (by simp)
    · exact q.sync.endRead _ (by simp)
  have inputV : Inputs v1 (ScanSplit.Quoted.templateInput b.logical.current.ntok b.logical.cursor o.finish) := by
    intro nv member
    simp only [ScanSplit.Quoted.templateInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact ProjectionObservations.reads _ _ _ _ q.live.distinct _ _ (Identifier.variant_state_inputs q.sync _ (by simp [LexState.values]))
    · exact ProjectionObservations.reads _ _ _ _ q.live.distinct _ _ (q.sync.header_inputs _ (by simp))
    · exact ProjectionObservations.reads _ _ _ _ q.live.distinct _ _ (q.sync.header_inputs _ (by simp))
  have protects (name : Name) (member : name ∈ Scan.scanKeep) : name ∈ keep := List.mem_append_left _ member
  obtain ⟨f,v,beforePath,beforeSync,beforeLive,beforeEffect,agreeF,agreeV,todoF,todoV,keptF,keptV⟩ := ScanControl.pair (codeV := before true) o entry f1 v1 originFrame entryLive (Split.live_todo q.live _) (q.sync.with_todo f1.todo v1.todo) q.effect protects (Simple.agrees_of_inputs inputF) (Simple.agrees_of_inputs inputV)
    rfl rfl (CorePureControl.execute _ _ _ _ _ none (before_certificate false _ _ _)) (CorePureControl.execute _ _ _ _ _ none (before_certificate true _ _ _))
  let f2 := {f with todo := .stmt (.seq (argument false) (call false)) :: .stmt (copies false) :: tailF}
  let v2 := {v with todo := .stmt (.seq (argument true) (call true)) :: .stmt (copies true) :: tailV}
  have p2 : ScanRelation.PairedPath o f v f2 v2 := ScanTaskPair.seq o f v todoF todoV
  let f3 := {f with todo := .stmt (argument false) :: .stmt (call false) :: .stmt (copies false) :: tailF}
  let v3 := {v with todo := .stmt (argument true) :: .stmt (call true) :: .stmt (copies true) :: tailV}
  have p3 : ScanRelation.PairedPath o f2 v2 f3 v3 := ScanTaskPair.seq o f2 v2 rfl rfl
  obtain ⟨t,u,argPath,argSync,argLive,argEffect,afterF,afterV,todoT,todoU,argKeptF,argKeptV⟩ := ScanControl.pair (codeV := argument true) o entry f3 v3 originFrame entryLive (Split.live_todo beforeLive _) (beforeSync.with_todo f3.todo v3.todo) beforeEffect protects agreeF agreeV rfl rfl
    (CorePureControl.execute _ _ _ _ _ none (argument_certificate false _ _ _)) (CorePureControl.execute _ _ _ _ _ none (argument_certificate true _ _ _))
  refine ⟨⟨t,u,p0.trans (p1.trans (beforePath.trans (p2.trans (p3.trans argPath)))),argSync,argLive,argEffect,?_,?_,?_,
    afterF _ _ (scratch_read false _ _ _),afterV _ _ (scratch_read true _ _ _),todoT,todoU⟩⟩
  · have held := Identifier.carry_preserved (Identifier.carry_preserved q.frozenReads keptF) argKeptF
    intro nv member
    simp only [Color.coordinates,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl
    · exact Identifier.frozen_state_inputs argSync _ (by simp)
    all_goals exact held _ (by simp [Identifier.carry,base])
  · have held := Identifier.carry_preserved (Identifier.carry_preserved q.actualReads keptV) argKeptV
    intro nv member
    simp only [Color.coordinates,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl
    · exact ProjectionObservations.reads _ _ _ _ argLive.distinct _ _ (argSync.cursorRead _ (by simp))
    all_goals exact held _ (by simp [Identifier.carry,base])
  · intro nv member
    simp only [List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl <;> exact afterF _ _ rfl

#print axioms setup
end SInline.ScanTemplateSetup
