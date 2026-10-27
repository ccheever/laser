import SInline.ScanPunctInvoke
import SInline.ScanCandidateLocal
import SInline.ControlPureRewrite
import S4Shape.V2.ScanJoint.PunctTailCode

-- @ref LLP 0002.003#118-s4-the-route — execute punctuation cursor/depth updates in the actual inline frame and reach the shared proved emit/backedge boundary.
namespace SInline.ScanPunctTail
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open S4Shape.V2.ScanProgress
open S4Shape.V2.ScanJoint.Identifier
open S4Shape.V2.ScanJoint (control_path)
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

theorem tail (o : S4Shape.V2.ScanProgress.Origin) (entry : Config)
    (b : ScanBody.Point o entry) (r : ScanLoaded.Point o entry b)
    (p : ScanNondash.Point o entry b) (q : ScanPunctEntry.Point o entry b p)
    (cp : ScanPunctRead.Point o entry b p q)
    (live : LiveFrame inlineScan v)
    (cumulative : Effect inlineScan entry v (scanWrites o.af o.initial o.start o.finish) scanMutable)
    (sync : Sync o f (PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state v) b.logical.current b.logical.cursor)
    (carryF : Inputs f (carry (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor))
      b.logical.cursor o.finish (b.logical.cursor-b.logical.current.base+1)))
    (carryV : Inputs v (carry (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor))
      b.logical.cursor o.finish (b.logical.cursor-b.logical.current.base+1)))
    (kindF : Inputs f [("kind@1773",u32 (ScanPunctInvoke.code cp))]) (kindV : Inputs v [("kind@1773",u32 (ScanPunctInvoke.code cp))])
    (nonzero : ScanPunctInvoke.code cp ≠ 0) (kb : ScanPunctInvoke.code cp ≤ 41)
    (two : 0 < ScanPunctInvoke.code cp → ScanPunctInvoke.code cp ≤ 22 → cp.right ≠ 0)
    (todoF : f.todo = .stmt .skip :: .stmt (punctLast false) :: S4Shape.V2.ScanJoint.Identifier.commitRest false o b.logical)
    (todoV : v.todo = .stmt .skip :: .stmt (ScanCode.rewrite (punctLast true)) :: ScanNondash.commitRest o entry b) :
    ∃ c : ScanCandidate.Point o entry b r, ScanRelation.PairedPath o f v c.logical.frozen c.actual := by
  let f1 := {f with todo := .stmt (punctLast false) :: S4Shape.V2.ScanJoint.Identifier.commitRest false o b.logical}
  let v1 := {v with todo := .stmt (ScanCode.rewrite (punctLast true)) :: ScanNondash.commitRest o entry b}
  have first : ScanRelation.PairedPath o f v f1 v1 := ⟨Path.todoStep lexerS3 o.af f
    (by
      have step := step_skip lexerS3 {f with todo := .stmt (punctLast false) :: S4Shape.V2.ScanJoint.Identifier.commitRest false o b.logical}
      rwa [Split.restore_todo todoF] at step),Path.todoStep inlineProgram o.av v
    (by
      have step := step_skip inlineProgram {v with todo := .stmt (ScanCode.rewrite (punctLast true)) :: ScanNondash.commitRest o entry b}
      rwa [Split.restore_todo todoV] at step),Hoare.ByteEffect.refl _ _⟩
  let byte := b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor)
  have inputF : Inputs f1 (punctTailInput byte b.logical.cursor (ScanPunctInvoke.code cp) b.logical.current.depth) := by
    intro nv member
    simp only [punctTailInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl | rfl
    · exact carryF _ (by simp [carry,byte])
    · exact frozen_state_inputs sync _ (by simp)
    · exact kindF _ (by simp)
    · exact frozen_state_inputs sync _ (by simp [LexState.values])
  have inputV : Inputs v1 (punctTailInput byte b.logical.cursor (ScanPunctInvoke.code cp) b.logical.current.depth) := by
    intro nv member
    simp only [punctTailInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl | rfl
    · exact carryV _ (by simp [carry,byte])
    · exact ProjectionObservations.reads _ _ _ _ live.distinct _ _ (sync.cursorRead _ (by simp))
    · exact kindV _ (by simp)
    · exact ProjectionObservations.reads _ _ _ _ live.distinct _ _ (variant_state_inputs sync _ (by simp [LexState.values]))
  have cb : b.logical.cursor ≤ 16777214 := by
    have := b.logical.inside; have := sync.finish_bound; have : o.af.n ≤ 16777214 := sync.frozenInv.1.1.1.1
    omega
  have db : b.logical.current.depth+1 ≤ 16777214 := by
    have charge := sync.frozenInv.2.2.2.2.2.2.2.2.2.2.2.1
    have initial : o.initial.depth ≤ o.start := o.ready.2.2.2.2.2.2.2.2.1
    have ordered := sync.frozenInv.2.2.2.2.1
    have inside := b.logical.inside
    have upper := sync.finish_bound
    have : o.af.n ≤ 16777214 := sync.frozenInv.1.1.1.1
    omega
  obtain ⟨outF,execF,readsF⟩ := punct_tail_certificate false byte b.logical.cursor (ScanPunctInvoke.code cp) b.logical.current.depth cb kb db
  obtain ⟨outV,execV,readsV⟩ := punct_tail_certificate true byte b.logical.cursor (ScanPunctInvoke.code cp) b.logical.current.depth cb kb db
  obtain ⟨t,pathF,_,frameF,localF,agreeF,todoT⟩ := control_path
    (p := lexerS3) (a := o.af) (Split.live_todo sync.frozenLive f1.todo) (Simple.agrees_of_inputs inputF) rfl execF
  obtain ⟨u,pathV,_,frameV,localV,agreeV,todoU⟩ := control_path
    (p := inlineProgram) (a := o.av) (Split.live_todo live v1.todo) (Simple.agrees_of_inputs inputV) rfl (ControlPureRewrite.extend ScanCode.rewrite (CodeContext.inline_homomorphic S4Shape.V2.shapeProgram.functions)
      S4Shape.V2.shapeScan.locals inlineScan.locals CallerDeclarations.scan punctTailKeep (punctLast true) _ _ _ execV)
  obtain ⟨advance,bound,_⟩ := Scan.punctuation_cursor_progress o.af b.logical.frozen.state.mem b.logical.cursor o.finish byte cp.right
    b.logical.inside sync.finish_bound (sync.frozenInv.1.1.1.1) cp.look nonzero two
  obtain ⟨candidate,paired⟩ := ScanCandidateLocal.of_local o entry b r f1 v1 t u
    (Split.live_todo live _) cumulative (sync.with_todo f1.todo v1.todo) carryF carryV pathF pathV
    (localF.restrict (fun _ h => List.mem_append_left _ h))
    (localV.restrict (fun _ h => List.mem_append_left _ h))
    (inputs_of_agrees agreeF readsF) (inputs_of_agrees agreeV readsV)
    advance bound kb (ScanSplit.IdentPunct.depth_bounds byte b.logical.current.depth).2 todoT todoU
  exact ⟨candidate,first.trans paired⟩

#print axioms tail
end SInline.ScanPunctTail
