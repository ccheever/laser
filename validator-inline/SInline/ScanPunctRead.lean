import SInline.ScanPunctEntry
import SInline.ScanRead
import S4Shape.V2.ScanJoint.PunctRead

-- @ref LLP 0002.003#118-s4-the-route — execute the actual punctuation lookahead and argument snapshots before the cloned call, preserving initialized reads.
namespace SInline.ScanPunctRead
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.Symbolic
open S4Shape.V2.ScanProgress
open S4Shape.V2.ScanJoint.Identifier
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

def targetRest (o : S4Shape.V2.ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry) :=
  .stmt (ScanCode.rewrite (punctResult true)) :: .stmt (ScanCode.rewrite (punctCheckPair true)) ::
    .stmt (ScanCode.rewrite (punctLast true)) :: ScanNondash.commitRest o entry b

set_option maxRecDepth 1000000 in
theorem arguments_unchanged : ScanCode.rewrite (punctArgs true) = punctArgs true := by rfl

structure Point (o : S4Shape.V2.ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry)
    (p : ScanNondash.Point o entry b) (q : ScanPunctEntry.Point o entry b p) where
  frozen : Config
  actual : Config
  right : BitVec 8
  path : ScanRelation.PairedPath o q.frozen q.actual frozen actual
  sync : Sync o frozen (PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state actual) b.logical.current b.logical.cursor
  live : LiveFrame inlineScan actual
  effect : Effect inlineScan entry actual (scanWrites o.af o.initial o.start o.finish) scanMutable
  frozenReads : Inputs frozen (carry (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor))
    b.logical.cursor o.finish (b.logical.cursor-b.logical.current.base+1))
  actualReads : Inputs actual (carry (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor))
    b.logical.cursor o.finish (b.logical.cursor-b.logical.current.base+1))
  frozenArgs : Inputs frozen (punctArguments false (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor)) right)
  actualArgs : Inputs actual (punctArguments true (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor)) right)
  look : right = if b.logical.cursor+1 < o.finish then b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 (b.logical.cursor+1)) else 0
  frozenTodo : frozen.todo = .stmt (punctCall false) :: punctCallRest false o b.logical
  actualTodo : actual.todo = .stmt (ScanCode.rewrite (punctCall true)) :: targetRest o entry b

theorem read (o : S4Shape.V2.ScanProgress.Origin) (entry : Config)
    (originFrame : o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (b : ScanBody.Point o entry) (p : ScanNondash.Point o entry b)
    (q : ScanPunctEntry.Point o entry b p) : Nonempty (Point o entry b p q) := by
  let restF := .stmt (punctLast false) :: S4Shape.V2.ScanJoint.Identifier.commitRest false o b.logical
  let restV := .stmt (ScanCode.rewrite (punctLast true)) :: ScanNondash.commitRest o entry b
  let f1 := {q.frozen with todo := .stmt (punctFirst false) :: restF}
  let v1 := {q.actual with todo := .stmt (ScanCode.rewrite (punctFirst true)) :: restV}
  have p1 : ScanRelation.PairedPath o q.frozen q.actual f1 v1 := ScanTasks.seq_pair o q.frozen q.actual
    (by change q.frozen.todo = .stmt (punctBody false) :: _; exact q.frozenTodo)
    (by change q.actual.todo = .stmt (ScanCode.rewrite (punctBody true)) :: _; exact q.actualTodo)
  let f2 := {q.frozen with todo := .stmt (punctArgs false) :: .stmt (punctCallCheck false) :: restF}
  let v2 := {q.actual with todo := .stmt (ScanCode.rewrite (punctArgs true)) :: .stmt (ScanCode.rewrite (punctCallCheck true)) :: restV}
  have p2 : ScanRelation.PairedPath o f1 v1 f2 v2 := ScanTasks.seq_pair o f1 v1 rfl rfl
  let byte := b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor)
  have inputF : Inputs f2 (punctInput byte b.logical.cursor o.finish) := by
    intro nv member
    simp only [punctInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact q.frozenReads _ (by simp [carry,byte])
    · exact frozen_state_inputs q.sync _ (by simp)
    · exact q.sync.endRead _ (by simp)
  have inputV : Inputs v2 (punctInput byte b.logical.cursor o.finish) := by
    intro nv member
    simp only [punctInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact q.actualReads _ (by simp [carry,byte])
    · exact ProjectionObservations.reads _ _ _ _ q.live.distinct _ _ (q.sync.cursorRead _ (by simp))
    · exact ProjectionObservations.reads _ _ _ _ q.live.distinct _ _ (q.sync.header_inputs _ (by simp))
  have hn : o.af.n ≤ 16777214 := q.sync.frozenInv.1.1.1.1
  obtain ⟨outF,execF,readsF⟩ := punct_arguments_certificate false o.af q.frozen.state.mem b.logical.cursor o.finish byte
    b.logical.inside q.sync.finish_bound hn
  obtain ⟨outV,execV,readsV⟩ := punct_arguments_certificate true o.av q.actual.state.mem b.logical.cursor o.finish byte
    b.logical.inside (by simpa only [o.same.2.2.2.2.1] using q.sync.finish_bound)
    (by simpa only [o.same.2.2.2.2.1] using hn)
  obtain ⟨f,v,p3,s3,live3,effect3,agreeF,agreeV,todoF,todoV,keepF,keepV⟩ := ScanRead.pair
    (codeF := punctArgs false) (codeV := punctArgs true) (readonly := routeKeep)
    (envF := punctInput byte b.logical.cursor o.finish) (envV := punctInput byte b.logical.cursor o.finish)
    (outF := outF) (outV := outV) o entry f2 v2
    originFrame entryLive (Split.live_todo q.live _) (q.sync.with_todo f2.todo v2.todo) q.effect (fun _ h => List.mem_append_left _ h)
    (Simple.agrees_of_inputs inputF) (Simple.agrees_of_inputs inputV) rfl rfl arguments_unchanged execF execV
  let right := if b.logical.cursor+1 < o.finish then q.frozen.state.mem (o.af.source+BitVec.ofNat 64 (b.logical.cursor+1)) else 0
  have rightEq : (if b.logical.cursor+1 < o.finish then q.actual.state.mem (o.av.source+BitVec.ofNat 64 (b.logical.cursor+1)) else 0) = right := by
    dsimp [right]
    split
    · exact (q.sync.source_bytes (b.logical.cursor+1) (by have := q.sync.finish_bound; omega)).1.symm
    · rfl
  have argsF : Inputs f (punctArguments false byte right) := inputs_of_agrees agreeF readsF
  have argsV : Inputs v (punctArguments true byte right) := by
    rw [← rightEq]
    exact inputs_of_agrees agreeV readsV
  let f4 := {f with todo := .stmt (punctCallPair false) :: .stmt (punctCheckPair false) :: restF}
  let v4 := {v with todo := .stmt (ScanCode.rewrite (punctCallPair true)) :: .stmt (ScanCode.rewrite (punctCheckPair true)) :: restV}
  have p4 : ScanRelation.PairedPath o f v f4 v4 := ScanTasks.seq_pair o f v todoF todoV
  let cf := {f with todo := .stmt (punctCall false) :: punctCallRest false o b.logical}
  let cv := {v with todo := .stmt (ScanCode.rewrite (punctCall true)) :: targetRest o entry b}
  have p5 : ScanRelation.PairedPath o f4 v4 cf cv := ScanTasks.seq_pair o f4 v4 rfl rfl
  have look : right = if b.logical.cursor+1 < o.finish then b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 (b.logical.cursor+1)) else 0 := by
    dsimp [right]
    split
    · have bound : b.logical.cursor+1 < o.af.n+64 := by have := b.logical.inside; have := q.sync.finish_bound; omega
      exact (checkpoint_source q.sync (b.logical.cursor+1) bound).trans (checkpoint_source b.logical.sync (b.logical.cursor+1) bound).symm
    · rfl
  exact ⟨⟨cf,cv,right,p1.trans (p2.trans (p3.trans (p4.trans p5))),s3.with_todo cf.todo cv.todo,Split.live_todo live3 _,effect3,
    carry_preserved q.frozenReads keepF,carry_preserved q.actualReads keepV,argsF,argsV,look,rfl,rfl⟩⟩

#print axioms read
end SInline.ScanPunctRead
