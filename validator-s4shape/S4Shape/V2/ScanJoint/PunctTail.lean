import S4Shape.V2.ScanJoint.PunctTailCode

-- @ref LLP 0002.003#118-s4-the-route — join actual punctuation cursor/depth updates to the one emit and loop continuation.
namespace S4Shape.V2.ScanJoint.Identifier
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open ScanProgress (Sync BodyPoint LoadedPoint Header)
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

def PunctCallPoint.code (cp : PunctCallPoint o b r p q) : Nat :=
  punctCode (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor)).toNat cp.right.toNat

theorem punct_tail (emit : EmitRefines) (calls : EmitCalls)
    (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b) (p : RoutedPoint o b r)
    (q : PunctPoint o b r p) (cp : PunctCallPoint o b r p q)
    (sync : Sync o f v b.current b.cursor)
    (carryF : Inputs f (carry (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor))
      b.cursor o.finish (b.cursor-b.current.base+1)))
    (carryV : Inputs v (carry (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor))
      b.cursor o.finish (b.cursor-b.current.base+1)))
    (kindF : Inputs f [("kind@1773",u32 cp.code)]) (kindV : Inputs v [("kind@1773",u32 cp.code)])
    (nonzero : cp.code ≠ 0) (kb : cp.code ≤ 41)
    (two : 0 < cp.code → cp.code ≤ 22 → cp.right ≠ 0)
    (todoF : f.todo = .stmt .skip :: .stmt (punctLast false) :: commitRest false o b)
    (todoV : v.todo = .stmt .skip :: .stmt (punctLast true) :: commitRest true o b) :
    ∃ h : Header o, PairedPath o f v h.frozen h.variant ∧ b.cursor < h.cursor := by
  let f1 := {f with todo := .stmt (punctLast false) :: commitRest false o b}
  let v1 := {v with todo := .stmt (punctLast true) :: commitRest true o b}
  have first : PairedPath o f v f1 v1 := todo_pair o f v
    (by
      have step := step_skip lexerS3 {f with todo := .stmt (punctLast false) :: commitRest false o b}
      rwa [Split.restore_todo todoF] at step)
    (by
      have step := step_skip shapeProgram {v with todo := .stmt (punctLast true) :: commitRest true o b}
      rwa [Split.restore_todo todoV] at step)
  let byte := b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor)
  have inputF : Inputs f1 (punctTailInput byte b.cursor cp.code b.current.depth) := by
    intro nv member
    simp only [punctTailInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl | rfl
    · exact carryF _ (by simp [carry,byte])
    · exact frozen_state_inputs sync _ (by simp)
    · exact kindF _ (by simp)
    · exact frozen_state_inputs sync _ (by simp [LexState.values])
  have inputV : Inputs v1 (punctTailInput byte b.cursor cp.code b.current.depth) := by
    intro nv member
    simp only [punctTailInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl | rfl
    · exact carryV _ (by simp [carry,byte])
    · exact sync.cursorRead _ (by simp)
    · exact kindV _ (by simp)
    · exact variant_state_inputs sync _ (by simp [LexState.values])
  have cb : b.cursor ≤ 16777214 := by
    have := b.inside; have := sync.finish_bound; have : o.af.n ≤ 16777214 := sync.frozenInv.1.1.1.1
    omega
  have db : b.current.depth+1 ≤ 16777214 := by
    have charge := sync.frozenInv.2.2.2.2.2.2.2.2.2.2.2.1
    have initial : o.initial.depth ≤ o.start := o.ready.2.2.2.2.2.2.2.2.1
    have ordered := sync.frozenInv.2.2.2.2.1
    have inside := b.inside
    have upper := sync.finish_bound
    have : o.af.n ≤ 16777214 := sync.frozenInv.1.1.1.1
    omega
  obtain ⟨outF,execF,readsF⟩ := punct_tail_certificate false byte b.cursor cp.code b.current.depth cb kb db
  obtain ⟨outV,execV,readsV⟩ := punct_tail_certificate true byte b.cursor cp.code b.current.depth cb kb db
  obtain ⟨t,pathF,_,frameF,localF,agreeF,todoT⟩ := control_path
    (p := lexerS3) (a := o.af) (Split.live_todo sync.frozenLive f1.todo) (Simple.agrees_of_inputs inputF) rfl execF
  obtain ⟨u,pathV,_,frameV,localV,agreeV,todoU⟩ := control_path
    (p := shapeProgram) (a := o.av) (Split.live_todo sync.variantLive v1.todo) (Simple.agrees_of_inputs inputV) rfl execV
  obtain ⟨advance,bound,_⟩ := Scan.punctuation_cursor_progress o.af b.frozen.state.mem b.cursor o.finish byte cp.right
    b.inside sync.finish_bound (sync.frozenInv.1.1.1.1) cp.look nonzero two
  obtain ⟨candidate,paired⟩ := candidate_of_local o b r (sync.with_todo f1.todo v1.todo) carryF carryV pathF pathV
    (localF.restrict (fun _ h => List.mem_append_left _ h))
    (localV.restrict (fun _ h => List.mem_append_left _ h))
    (inputs_of_agrees agreeF readsF) (inputs_of_agrees agreeV readsV)
    advance bound kb (ScanSplit.IdentPunct.depth_bounds byte b.current.depth).2 todoT todoU
  obtain ⟨h,committed,larger⟩ := commit_pair emit calls o b r candidate
  exact ⟨h,first.trans (paired.trans committed),larger⟩

#print axioms punct_tail
end S4Shape.V2.ScanJoint.Identifier
